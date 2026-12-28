# Blueprint workspace review

These Chromium screenshots use a synthetic library with 96 files, seven
workflow stages and example album artwork. Reduced motion was enabled.
The session notice in the example collection belongs to the in-memory
fixture. On desktop, the release index and track order come from SQLite.

## Studio

One point represents one file identity, even if it has several locations.
Color and proximity show the production stage. Only shared active albums
create links. Dragging a point or group changes the layout in memory.

![Studio overview with the project map at 1400 px](studio-map.png)

## Board

At 1400 px the fixture rendered cards at 259 by 303 CSS pixels. The stage
range, average progress and visible columns move together. At 390 px the
stage selector shows one column at a time. The document fits the viewport
at both widths.

![Album filter and five visible stages at 1400 px](board-wide.png)

![One visible stage and controls at 390 px](board-narrow.png)

## Releases

The fixture includes multiple releases sharing a song. Removing a track
leaves the project in the library. The desktop artwork cache belongs to
the local WebView profile and is outside database backup and restore.
Keep the original artwork when moving to another device.

![Album collection at 1240 px](albums.png)

![Ordered tracklist with version, stage, audio and readiness at 1240 px](tracks.png)

## Plugins

![Compact plugin cards and matching entry controls at 1240 px](plugins.png)
