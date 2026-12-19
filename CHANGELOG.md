# Changelog

## 2.2.2

- Moving a folder no longer leaves an empty copy of it behind in the old place.
- The folder on screen now refreshes by itself when a copy, move or download into it finishes, even very quick ones.

## 2.2.1

- Search: wildcards work as in Windows (*.pdf, report?.docx), and "Documents" now includes PDFs, spreadsheets and presentations.
- Search shows a spinner and a moving bar while it runs.
- Google Drive and OneDrive now show the account email in the sidebar.
- Home and every mounted drive show a free-space bar in the sidebar, like the cloud drives.

## 2.2.0

- New Search window (Search button or Ctrl+Shift+F): type part of a name, pick where to look (this folder, Home or a cloud drive), and narrow it down by kind of file, date changed and size. Results appear as they are found; double-click to open, or "Open folder" to go to where the file is.
- Cloud drives in the sidebar now show the signed-in email and a bar with the free space left (amber when nearly full, red when full).
- Files you cut (Ctrl+X) are dimmed until you paste them; Esc cancels the cut.
- Ctrl+C, Ctrl+X, Ctrl+V and Ctrl+A now work with any keyboard layout, and no longer act while you are typing in the terminal.

## 2.1.1

- Snap: "Start at login" now uses the snap's own autostart, so it needs no extra permission.
- Snap: if Move to Trash or mounting drives isn't connected yet, Stingray shows the one-line `snap connect` command to turn it on, with a Copy button.

## 2.1.0

- Opens straight to your files: the opening animation is off by default (it can be switched back
  on in Settings → Appearance).
- A new minimalist app icon: one white ray on a single blue-violet tile.
- Larger icons throughout: files, list rows, compact view, sidebar and toolbar.
- A lighter look: solid accent buttons, softer shadows.
- Faster: the terminal loads only when opened, drives are checked less often, and less is
  pre-loaded from cloud drives at start-up.

## 2.0.3

- Dialogs size themselves to their content, so nothing is cut off at the right edge (Compress,
  Copy to / Move to and others).

## 2.0.2

- Copyable path: click the path bar's empty space (or Ctrl+L) to type, paste or copy a path,
  including cloud paths like "OneDrive:/Documents"; a Copy path button beside it.
- Empty Trash: a button in the Trash, and on the Trash in the sidebar (right-click).
- Install .deb and .rpm packages from the right-click menu, through App Center or the system installer.
- Permissions: tick boxes in Properties (read, change, run for owner, group and others), and
  Make Executable in the right-click menu.
- Compress to .zip or .7z, optionally protected with a password (AES-256 encryption).
- Selecting a picture shows a preview at the bottom of the sidebar.

## 2.0.0 (unreleased)

- New look: a new logo and app icon, a blue-violet accent, and a new opening scene drawn in vector
  graphics (sharp at any size) with the name and slogan.
- Terminal panel (F4): a real terminal that follows the folder you are in; `cd` in it moves the view.
- Information panel (F11): large previews, video and audio that play in the panel, and details.
- Folders panel (F7): a tree of every place, cloud drive, server and device.
- Move to / Copy to now use Stingray's own picker, so cloud drives, servers and devices are
  destinations too, with recently used places and New Folder.
- Compact view, and a Type column in the list view.
- A progress window for copies, moves, uploads and downloads: progress, speed, time left and
  cancel for each item; opens by itself and reopens from the toolbar's progress ring.
- The tray menu no longer comes up empty on Ubuntu.

## 1.9.1 (unreleased)

- Cloud and network folders open instantly: Stingray remembers each folder's listing, shows it at
  once and refreshes it in the background ("Updating…" in the status bar).
- At start-up the top folders of each cloud drive are loaded quietly in the background.
- When a cloud service is slow or offline, the remembered files stay on screen with a note
  instead of an empty folder.

## 1.9.0 (unreleased)

- Tabs: Ctrl+T new tab, Ctrl+W close, Ctrl+Shift+T reopen a closed tab, Ctrl+Tab / Alt+1–9 to
  switch, middle-click to close; "Open in New Tab" on folders.
- Split view (F3): a second folder side by side, with drag and drop between the two.
- Undo / Redo (Ctrl+Z, Ctrl+Shift+Z) for renames, new folders, moves, copies, extracting and
  Move to Trash (restored to where it was).
- Archives: open .zip, .tar, .tar.gz like folders; Extract Here; open a single file from inside.
- Batch rename (F2 on several items): find and replace, add text, or name and number, with preview.
- Bookmarks: "Add to Places" on any folder.

## 1.8.0 (unreleased)

- Devices in the sidebar: every drive and partition (Windows disks too), mounted on click, with eject.
- Full right-click menu: Open With, Move to, Copy to, Paste Into Folder, Compress, Email, Star,
  Properties.
- Arrange by name, size, type or modified, ascending or descending, folders first; click a list
  column to sort.
- Recent and Starred; a status bar showing what is selected and its size.
- Keeps running in the tray when closed (Show / Exit), optional start at login.
- The splash plays once per boot. Opens folders handed over by other apps, and can become the
  default file manager.
- All 18 icon packs.

## 1.6.0 (unreleased)

- Icon theme picker in Settings → Appearance: a list of names with a large preview (light and
  dark side by side for packs that have both) and an Apply button.
- Seven bundled icon packs: Candy, Kora, Newaita Reborn, Papirus, WhiteSur, Nordzy and Gruvbox Plus
  (GPL-3.0, with credits). Packs with light and dark variants follow the light/dark mode.
- Icon themes installed on this computer (Linux) are listed and can be used too.
- Splash shortened to 4 seconds. In the snap, Home now shows your real home folder.

## 1.4.0 (unreleased)

- New splash: a short clip of the stingray swimming, with the name fading in over it. Plays for six
  seconds on first launch and after updates, about three seconds otherwise; click or press any key
  to skip. Reduced motion, or a system that can't play the clip, shows the logo instead.

## 1.3.0 (unreleased)

- About page in Settings, with the version, QuietByte's website and the project links.
- The splash stingray swims: its wings rise and dip as it glides in.
- Folders that take a while to open show a clear loading indicator, and after a few seconds explain
  why (with a Google Drive tip about using your own client ID).

## 1.2.0 (unreleased)

- OneDrive: setup now opens your own OneDrive ("My files") instead of the first library Microsoft
  lists; Settings → Accounts can switch to any other library on the account.
- "Sign in again" really signs in again through the browser, for Google Drive, OneDrive and Dropbox.
- A slow service shows an amber light ("Connected, but slow to respond") instead of red, and checks
  wait longer. The misleading "lost contact with its storage engine" message on slow replies is gone.
- Google Drive: a tip and an Edit settings button for using your own Google client ID.
- Sidebar places use the chosen icon theme; bigger Stingray logo.

## 1.1.0 (unreleased)

- Settings window (gear next to the logo, or Ctrl+,) with Accounts and Appearance.
- Accounts: several accounts per cloud service; add, sign in again, remove. Each shows its email,
  drive type (personal, work or school, SharePoint library) and storage used, with your own label
  and badge colour.
- Sidebar shows every account with the service's official logo; accounts of the same service get a
  coloured initial badge.
- Four icon themes: Stingray, Fluent, Cupertino and Outline. Home folders get their own pictures.
- Icon size slider (32 to 128 px), also Ctrl + and Ctrl −; switch for picture thumbnails.
- Bigger Stingray logo in the sidebar.

## 1.0.0 (2026-10-28)

First release of Stingray File Manager.

- Sidebar with Home, Desktop, Documents, Downloads, Music, Pictures, Videos, Trash and mounted volumes.
- Google Drive, OneDrive and Dropbox in the sidebar, set up with a guided wizard and browser sign-in.
- Connection lights: green when connected, red when set up but not reachable, grey when not set up.
- Network drives: SMB and SFTP through the wizard, NFS through the system's NFS client.
- Drag and drop between any two places: folders on this computer, cloud drives and network drives.
  Same drive moves, different drive copies; hold Ctrl or Alt to copy. Files dragged in from other apps are copied in.
- Copy, cut and paste; rename in place; new folder; move to Trash; search the current folder; icon and list views.
- Transfer panel with progress, speed, time left and cancel.
- Splash screen and macOS-style look in light and dark mode.
- Builds for Linux (AppImage, .deb) and Windows (.msi).
