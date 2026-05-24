use percent_encoding::percent_decode_str;
use serde::Serialize;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tiny_http::{Header, Request, Response, Server, StatusCode};

#[derive(Debug, Clone, Serialize)]
pub struct OpenTourData {
    pub url: String,
}

#[derive(Default)]
pub struct ServerState {
    active: Mutex<Option<ActiveServer>>,
}

struct ActiveServer {
    root: PathBuf,
    port: u16,
    shutdown: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl ServerState {
    pub fn open_or_start(&self, root: PathBuf) -> Result<OpenTourData, String> {
        let root = fs::canonicalize(root)
            .map_err(|err| format!("Could not start local server: {err}"))?;

        let mut active = self
            .active
            .lock()
            .map_err(|_| "Could not start local server.".to_string())?;

        if let Some(server) = active.as_ref() {
            if server.root == root {
                return Ok(OpenTourData {
                    url: format!("http://127.0.0.1:{}/", server.port),
                });
            }
        }

        if let Some(server) = active.as_mut() {
            server.shutdown();
        }
        *active = None;

        let port = portpicker::pick_unused_port()
            .ok_or_else(|| "Could not start local server: no available port.".to_string())?;
        let address = format!("127.0.0.1:{port}");
        let server = Server::http(&address)
            .map_err(|err| format!("Could not start local server: {err}"))?;
        let shutdown = Arc::new(AtomicBool::new(false));
        let thread_shutdown = Arc::clone(&shutdown);
        let thread_root = root.clone();
        let handle = thread::spawn(move || serve_loop(server, thread_root, thread_shutdown));

        *active = Some(ActiveServer {
            root,
            port,
            shutdown,
            handle: Some(handle),
        });

        Ok(OpenTourData {
            url: format!("http://127.0.0.1:{port}/"),
        })
    }

    pub fn stop(&self) {
        if let Ok(mut active) = self.active.lock() {
            if let Some(mut server) = active.take() {
                server.shutdown();
            }
        }
    }
}

impl ActiveServer {
    fn shutdown(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        let _ = std::net::TcpStream::connect(("127.0.0.1", self.port));

        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn serve_loop(server: Server, root: PathBuf, shutdown: Arc<AtomicBool>) {
    while !shutdown.load(Ordering::SeqCst) {
        match server.recv_timeout(Duration::from_millis(200)) {
            Ok(Some(request)) => {
                respond(request, &root);
            }
            Ok(None) => {}
            Err(_) => break,
        }
    }
}

fn respond(request: Request, root: &Path) {
    let result = response_for_request(request.url(), root);
    let response = match result {
        Ok((path, mime)) => {
            let mut file = match fs::File::open(&path) {
                Ok(file) => file,
                Err(_) => {
                    let response = Response::from_string("Not found")
                        .with_status_code(StatusCode(404));
                    let _ = request.respond(response);
                    return;
                }
            };
            let mut bytes = Vec::new();
            if file.read_to_end(&mut bytes).is_err() {
                let response = Response::from_string("Could not read file")
                    .with_status_code(StatusCode(500));
                let _ = request.respond(response);
                return;
            }

            let mut response = Response::from_data(bytes);
            if let Ok(header) = Header::from_bytes("Content-Type", mime.as_bytes()) {
                response.add_header(header);
            }
            response
        }
        Err(status) => Response::from_string(status.1).with_status_code(StatusCode(status.0)),
    };

    let _ = request.respond(response);
}

fn response_for_request(url: &str, root: &Path) -> Result<(PathBuf, String), (u16, &'static str)> {
    let path_part = url.split('?').next().unwrap_or("/");
    let decoded = percent_decode_str(path_part)
        .decode_utf8()
        .map_err(|_| (400, "Bad request"))?;
    let relative = safe_relative_path(&decoded)?;
    let candidate = if relative.as_os_str().is_empty() {
        root.join("index.html")
    } else {
        root.join(relative)
    };

    let canonical = candidate.canonicalize().map_err(|_| (404, "Not found"))?;
    let canonical_root = root.canonicalize().map_err(|_| (500, "Server root missing"))?;

    if !canonical.starts_with(canonical_root) || !canonical.is_file() {
        return Err((403, "Forbidden"));
    }

    let mime = mime_guess::from_path(&canonical)
        .first_or_octet_stream()
        .essence_str()
        .to_string();

    Ok((canonical, mime))
}

fn safe_relative_path(url_path: &str) -> Result<PathBuf, (u16, &'static str)> {
    let trimmed = url_path.trim_start_matches('/');
    let path = Path::new(trimmed);
    let mut safe = PathBuf::new();

    for component in path.components() {
        match component {
            Component::Normal(part) => safe.push(part),
            Component::CurDir => {}
            _ => return Err((403, "Forbidden")),
        }
    }

    Ok(safe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::write;

    #[test]
    fn serves_index_for_root() {
        let temp = tempfile::tempdir().unwrap();
        write(temp.path().join("index.html"), "<html></html>").unwrap();

        let (path, mime) = response_for_request("/", temp.path()).unwrap();

        assert_eq!(path.file_name().unwrap(), "index.html");
        assert_eq!(mime, "text/html");
    }

    #[test]
    fn rejects_path_traversal() {
        assert!(safe_relative_path("/../secret.txt").is_err());
        assert!(safe_relative_path("/images/scene.jpg").is_ok());
    }
}
