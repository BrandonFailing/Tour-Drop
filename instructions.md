# TourDrop Instructions

TourDrop is an offline 360 tour launcher. It lets you import a zipped or unzipped static tour export, then opens the tour in your normal browser through a local `127.0.0.1` address.

## What You Need

- A CloudPano-style tour export as either a `.zip` file or an unzipped folder.
- The tour should contain an `index.html` file.
- For best automatic detection, CloudPano exports should also include `js/tourData.js`.
- No internet connection is required after the app is installed and the tour files are available locally.

## Open the App

1. Launch TourDrop.
2. The main window shows a drop area, import buttons, status, and tour details.

## Import a ZIP Tour

1. Click **Choose ZIP**.
2. Select your tour `.zip` export.
3. TourDrop extracts the ZIP into app storage.
4. TourDrop scans the extracted files and finds the best folder containing `index.html`.
5. When the status says **Tour ready**, click **Open Tour**.

ZIP imports are copied into TourDrop's app data folder so the app can serve them later.

## Import an Unzipped Folder

1. Click **Choose Folder**.
2. Select the folder that contains your tour export, or a parent folder above it.
3. TourDrop scans the folder and finds the best tour root.
4. When the status says **Tour ready**, click **Open Tour**.

Folder imports are served directly from their current location. Do not move or delete the folder if you want to reopen it later.

## Drag and Drop

You can also drag a tour ZIP or folder onto the drop area. If drag and drop is unavailable on your system, use **Choose ZIP** or **Choose Folder** instead.

## Open the Tour

Click **Open Tour** after a tour is loaded.

TourDrop starts a local server on `127.0.0.1` using a random available port, then opens a URL like:

```txt
http://127.0.0.1:43817/
```

This avoids browser restrictions that often happen when opening `index.html` directly with `file://`.

## Clear the Current Tour

Click **Clear** to stop the active local server, clear the remembered last tour, and return the app to its empty state.

## Last Tour Memory

TourDrop remembers only the last loaded tour. When you reopen the app, it tries to restore that tour.

For folder imports, the original folder must still exist.

For ZIP imports, the extracted copy remains in TourDrop's app data folder.

## Common Errors

- **Invalid ZIP**: The selected file is not a readable `.zip` archive.
- **No index.html found**: TourDrop could not find a static tour entry file.
- **Folder cannot be read**: The folder may have been moved, deleted, or blocked by permissions.
- **Could not start local server**: Another process or system policy may have blocked localhost serving.
- **Could not open browser**: Your operating system could not open the default browser.

## Safety Notes

- TourDrop serves files only from the detected tour root.
- The local server binds only to `127.0.0.1`, not the public network.
- ZIP extraction rejects unsafe paths that try to write outside the app storage folder.
- TourDrop is a launcher, not a tour editor. It does not rewrite or recompress your tour files.

## Troubleshooting

If a tour does not open correctly:

1. Confirm the export contains `index.html`.
2. Try importing the unzipped folder instead of the ZIP.
3. Keep the app open while viewing the tour.
4. Check that browser extensions are not blocking localhost content.
5. Re-export the tour if required assets are missing from the ZIP.
