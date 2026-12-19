# Changelog

All notable changes to Vertex. Newest version first.

## [0.3.0] – 2026-12-19

### Performance tracking
- **Every session now records its performance:** average FPS, 1% low FPS, average CPU load and memory (average and peak). It shows up under each session in Activity and as averages in the game info window.
- **FPS needs a Windows permission.** Windows only lets administrators and members of the "Performance Log Users" group watch the frames a game draws (the same way PresentMon works). Without it, CPU and memory are still recorded and Settings explains how to enable FPS. It covers DirectX 9/10/11/12 games; Vulkan and OpenGL games show no FPS.
- New option **Track performance** in Settings > General (needs playtime tracking). Data stays on your PC, next to the playtime data.

### Display for games
- New option **Open games on** in Settings > General: after "Play", Vertex moves the game's window to the chosen display. Works for windowed and borderless games (also for games that take a while to start). Games in exclusive fullscreen choose their display themselves.

### Fixed
- Chips (segmented buttons) no longer wrap their text when space is tight.

## [0.2.1] – 2026-12-10

### Changed
- **The app is now fully in English.** All remaining German texts are translated: hints and empty states, settings descriptions, the Steam API key help, the Epic Games detection report, stop button tooltips, file dialog titles and all error messages.
- The daily average in the Activity chart is labeled "avg".

## [0.2.0] – 2026-12-10

Controller support: use Vertex from the couch with a gamepad.

### Controller
- **Works with Xbox, PlayStation, Nintendo Switch Pro and other controllers** over USB or Bluetooth, no extra software needed. Input is read natively (not through the browser engine), so it works in the desktop app right away.
- **Navigation:** D-pad or left stick moves the selection to the nearest element in that direction; holding repeats.
- **Buttons:**

  | Button | Action |
  |---|---|
  | A | Select (opens the info window on a game) |
  | B | Back: closes windows, otherwise returns to Home |
  | X | Play the selected game |
  | Y | Favorite on/off |
  | LB / RB | Switch between Home, Library, Activity and Settings |

- Down on Home leads into the library, like scrolling.
- **Clear selection ring** that stays visible on bright game art, and **button hints** at the bottom right while the controller is in use (with PlayStation symbols on Sony controllers). Moving the mouse hides both again.
- **Several input devices connected** (e.g. a wheel next to a gamepad): Vertex follows the controller you pressed last.
- **Safe while playing:** Vertex only reacts while its window is in front, so a running game never steers the launcher. The selection never lands on a Stop button by itself.
- Text input (search, names) still needs a keyboard.

## [0.1.0] – 2026-12-10

First working release: a library built from Steam, Epic and your own games, playtime tracking and a completely new design.

### Library
- **Steam:** installed games are detected automatically. Games that are not installed come from local Steam files or, with your own API key, in full from the Steam Web API.
- **Epic Games:** detected from the launcher manifests, with the launcher's install list as a fallback. The data folder is read from the registry and `%ProgramData%`.
- **Your own games:** add any `.exe` with "Add game" (e.g. Minecraft), with your own name and cover image.
- **Artwork:** covers, wide images, backgrounds, logos and icons for Steam and Epic games, including newer Steam games.
- **Filters and sorting:** favorites, Steam, Epic, "Other", installed or not; sort by name, last played, playtime and size.
- **Favorites:** their own filter, their own row at the top of the library and a star on the cover.
- **Rows** ("Last Played", "Most Played", "Favorites") scroll sideways: arrows at the edges, drag with the mouse, trackpad or Shift + mouse wheel.

### Launching and stopping games
- **Play** launches through Steam, Epic or the `.exe` directly; Steam games that are not installed open the install dialog.
- **Stop:** while a game is running, Play turns into "Stop". Vertex first closes the game normally (so it can save); if it does not respond, "Force quit" appears.
- **Info window** when you click a game: description, genres, developer, release date and Metacritic score (from the Steam store), playtime, size, install folder, store page, plus edit and remove for your own games.
- Option: minimize Vertex when a game starts.

### Playtime and Activity
- **Local playtime tracking:** Vertex recognizes running games by their processes and saves every session on your PC. Sessions cut off by a crash, or by closing Vertex mid-game, are filled in on the next start.
- **Activity page:**
  - "Playing now" with a stop button
  - Stats: today, 7 and 30 days, days played, current and longest streak
  - Calendar of the last 12 months
  - Playtime per day
  - Top games
  - Session log grouped by day
- "Last played" for games whose store provides none (e.g. Epic) comes from Vertex's own sessions.

### Design
- Monochrome black design with a custom title bar, floating navigation and consistent animations.
- **Home** is a full-screen hero with the selected game's artwork; scrolling down glides into the library, scrolling up at the very top goes back.
- Vertex logo in the title bar, favicon and app icon.
- Search with `Ctrl` + `K`.
- Option to reduce animations; otherwise follows the Windows setting.

### Settings
- Tabs **General**, **Steam**, **Hardware**, **Stats** and **About**.
- **General:** start page, minimize when a game starts, animations, playtime tracking on/off.
- **Steam:** account and optional API key (stays on your PC).
- **Hardware:** CPU, GPU, memory and drives with live usage.
- **Stats:** key figures and a table of all games.
- **About:** version, playtime data folder, privacy, keyboard shortcuts and a copyable report of the Epic game detection.

### Fixed
- Animations barely played in the built app (durations were read as milliseconds instead of seconds).
- Game icons did not load (wrong Steam CDN server).
- New app icons only made it into the program after a full rebuild.
- Window buttons were hard to see on bright game backgrounds.
- Programs that run all the time from the Steam library (e.g. Wallpaper Engine) were counted as playtime.

### Privacy
Playtime, favorites and settings stay on your PC. The only network requests are images from Steam and Epic, store info (only the app ID is sent) and, with an API key, fetching your own Steam library.
