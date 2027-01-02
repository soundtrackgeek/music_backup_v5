# Changelog

## [0.239.2] - 2027-01-02

### Fixed

- **Aurora tag edits no longer get stuck on variable-bitrate MP3s without a Xing/VBRI header**: such files do not state their length, and the catalog could hold a different estimate than Symphonia's guess from the first 16 frames (204 against 187 seconds for a track on Paul Gilreath - No Retreat, No Surrender). The sync took that for another recording and refused the whole album with "requires reviewed reconciliation". It now also accepts the length at the first frame's bitrate and the length from counting every frame. A file whose audio fits none of them is still refused, and the catalog keeps its length.

### Changed

- When an Aurora sync needs a reviewed import, the error now gives the reason when it is known: a new track or disc number, a missing Album or Album Artist, a different length, or tracks that disagree on Album, Album Artist, Year or Publisher.

## [0.239.1] - 2027-01-01

### Fixed

- The live filters above a chart now search the whole ranking instead of only the rows loaded by **Limit**, so an album at #130 is found in a top 50 chart and shown as #130.

## [0.239.0] - 2027-01-01

### Added

- **Charts** has live **Album**, **Artist**, **Year** and **Genre** filters above the album and track rankings (plus **Track** for tracks). They narrow the shown rows as you type, and each row keeps its place in the full chart.

## [0.238.2] - 2026-12-27

### Added

- Search, Albums, Artists, Genres and Charts show a **Retry** button when their list fails to load, so the app no longer has to be restarted.

### Fixed

- **Starting Music Library no longer shows "Catalog connections are busy" as easily**: every search first checked the search index by reading its copy of every track's text, which took over 8 seconds from a cold disk on a catalog with 1.1 million tracks. It now counts a small table that holds one row per track.
- Catalog reads now wait up to 60 seconds for a free connection instead of failing after 15.
- Startup no longer loads Statistics twice at the same time.

## [0.238.1] - 2026-12-25

### Fixed

- Folder-sync replacement matching now compares normalized calendar years (for example `2026-06-24`, `2026-06`, `2026-06-24T12:30:00`, or `2026.0` against `2026`) instead of raw `TDRC` text, so ID3v2.4 Inbox releases with full dates can replace existing catalog releases from the same year while keeping the raw `year_value` intact and still rejecting mismatched or invalid years.

## [0.238.0] - 2026-12-25

### Added

- **Unresolved artists → Auto-resolve** has a **Retry failed** button that runs only the failed artists again and keeps the other results.

### Fixed

- Auto-resolve no longer fails a whole batch when MusicBrainz is busy or unreachable. It shows a countdown, waits about 20 seconds and retries the same artist, up to three times. If that doesn't help, it stops and leaves the remaining artists untried. **Stop** ends the wait at once.
- Failed auto-resolve results now show the underlying reason, such as HTTP 503, and failures are counted separately from artists that need review.

## [0.237.8] - 2026-12-25

### Added

- Added a "Current version" line to the top of the README. `npm run check:version` now fails when that line or the latest CHANGELOG entry does not match the app version.

## [0.237.7] - 2026-12-25

### Fixed

- Restoring a backup now runs SQLite's `quick_check` on the finished copy before it replaces the catalog. A damaged backup whose header is still readable used to pass the schema and file-size checks; it is now rejected and the current catalog stays in place.

## [0.237.6] - 2026-12-24

### Added

- `npm run check` now runs the Tidal helper's tests (`npm run test:tidal`). They skip where `tidalapi` isn't installed; the CI workflow installs it.

### Fixed

- A stalled Tidal request can no longer block every later download until the app is restarted. Requests to Tidal now time out, and the app stops a helper that goes silent. Long downloads on a slow connection are not cut off, because only silence counts.
- One interrupted track no longer discards the whole album straight away. After a network error, a busy or failing Tidal server, or damaged audio, the track is tried up to three times with a new stream address. Failures that can't change, such as an encrypted or unavailable track, still stop the album at once.
- Staging folders left in the download folder by a crash are removed at the next Tidal download, once nothing has touched them for 24 hours.
- The Wish List's artist search stops asking Tidal after two timeouts in a row and still lists the remaining albums.

## [0.237.5] - 2026-12-24

### Changed

- Updated MapLibre GL, which draws the Music Map, from 6.0.0 to 6.23.1. This closes a critical cross-site scripting advisory (GHSA-jrc7-96c5-q579) in versions 6.0.0 to 6.4.0. The app's content security policy already blocked inline scripts.

### Fixed

- When replacing an album through Aurora intake fails at the point where the new copy takes the old one's place, the original folder is put back visible. It was put back still hidden, or, if hiding it had failed, not put back until the next recovery run. If the original can't be put back, the error now says where it is.
- A malformed release date from MusicBrainz or TMDB can no longer crash the lookup. The album or score simply has no year.
- Usenet downloads no longer flash console windows while UnRAR, PAR2 or the search for them runs.
- Tidal download messages and the Wish List show ordinary folder paths instead of ones starting with `\\?\`.

## [0.237.4] - 2026-12-24

### Fixed

- Catalog backups made before imports, Aurora intake, restores, Music Tools fixes and undo, and artist splits could miss the newest changes, without any warning, when another app such as Aurora was reading the catalog. SQLite reports an unfinished checkpoint in its result, which these paths ignored before copying only the main database file. They now use the same method as **Remove Album** (0.233.2–0.233.4): retry the checkpoint for up to 30 seconds, then copy through SQLite, which includes every committed change. The catalog is locked against writes while it is copied, and a backup gets its final name only once it is complete.
- Restoring a backup no longer writes over the live catalog in place, where a crash or full disk partway through could leave it damaged. The backup is copied beside the catalog first and then swapped in. If another app is using the catalog, the restore stops with a message to close Aurora and changes nothing. A restore now needs free space for one more catalog on that drive while it runs.

## [0.237.3] - 2026-12-24

### Fixed

- A damaged JPEG, PNG, GIF or BMP front cover embedded in an MP3 no longer wins over a readable picture in the same file. Cover import and Aurora intake now decode embedded pictures before using them, and also notice JPEGs that are cut off partway, which the decoder accepts. A cut-off JPEG is used only when the file has no intact picture. The image type now comes from the picture itself instead of the tag.

## [0.237.2] - 2026-12-24

### Changed

- Automated GitHub Releases now run only the Windows verify and build jobs and publish Windows-only release assets and `latest.json`; macOS release jobs are skipped.

## [0.237.1] - 2026-12-23

### Fixed

- Albums whose embedded front cover is a WebP image now get a cover. Cover import and Aurora intake skipped WebP without a message, even when the file also held a JPEG. WebP art is now saved to `AlbumCovers` as JPEG, so Aurora and Aurora NG can show it too, and an unreadable front cover falls back to the file's other pictures. The music files are not changed. For albums already in the library, run the cover import under **Imports** once with **Extract missing embedded MP3 covers into AlbumCovers** on.

## [0.237.0] - 2026-12-22

### Added

- Each new Tidal album includes `tidal-receipt.json` with the original FLAC or AAC source and output quality for each saved track.

## [0.236.0] - 2026-12-21

### Added

- Tidal can use high-quality AAC for individual MP3 tracks when lossless audio is unavailable. The existing fallback preference controls this. FLAC stays lossless.

## [0.235.0] - 2026-12-21

### Changed

- Replaced Deezer downloads with Tidal browser sign-in, album matching and tagged FLAC or MP3 output. Each app stores its own session. Existing folders and receipts are preserved. Requires the Tidal helper and FFmpeg.

## [0.234.0] - 2026-12-21

### Changed

- Deemix panels now fail gracefully once Deezer closes its public API. Deezer has said it will close developers.deezer.com and unauthenticated access to `api.deezer.com` in January 2027. Deemix depends on that API for Wish List album searches, artist discography matching, Library Completion's **Check Deemix**, and the album details each download starts from. Music Library now recognises a closed API: a 401, 403, 404, 410 or 451 status, a body that is not JSON, or a Deezer OAuth or quota error. It then shows one clear message in place of a raw network error, and it remembers the closure for an hour before trying Deezer again.
  - **Wish List**:
    - shows an amber notice when Deemix can't be used;
    - disables **Search with Deemix**, **Download all with Deemix** and each Deemix **Download** button, with the reason on hover.
  - **Wish List artist searches**:
    - still list the official MusicBrainz albums, with their **Search Soulseek** and **Search Usenet** actions, when Deemix can't search. This also covers a missing or rejected ARL; until now that failed the whole artist search.
    - Rows say **Deezer search unavailable**, and the header says **Deezer not searched**.
  - **Library Completion**: disables **Check Deemix**, points to the Wish List's Soulseek and Usenet searches instead, and shows Deemix as **Unavailable** in the provider strip.
  - **Settings → Providers**: shows the same notice in the Deemix panel. The stored ARL and the download preferences are kept.
  - A Deemix search or download that finds the API closed updates every open panel at once. The new `get_deemix_public_api_status` command checks Deezer with one small album search and caches the answer for ten minutes. Soulseek and Usenet are unchanged.

## [0.233.7] - 2026-12-21

### Fixed

- Automatic and manual analysis backups no longer leave large `.tmp…` files in the app data folder when Music Library quits or restarts partway through one (for example to install an update). The automatic backup starts within seconds of launch when one is due, so an update right after starting regularly cut it off. Each interrupted run left a partial or complete snapshot of `music-analysis.sqlite3` (up to 1.5 GB, sometimes with a `-journal` file), and retention's check of older archives left ~600 MB copies; one computer had built up 12.2 GB of them in six weeks. Backups, archive checks and merges now build their temporary copies in a `sonic-backup-staging` folder inside the app data folder, and Music Library empties that folder at startup, before jobs, the backup schedule or any command can start a backup. Leftover `.tmp…` files from earlier versions are not touched; once Music Library is closed, they can be deleted by hand.

## [0.233.6] - 2026-12-20

### Fixed

- Fixed the macOS release gate: `backup_checkpoint_falls_back_to_sqlite_copy_when_old_reader_outlasts_budget` expected at least one "Waiting for another app" retry message before the SQLite fallback, but on a slow runner the first checkpoint attempt can use the whole 300 ms test budget, so the fallback came straight away. The test now checks that the fallback message comes last and that any earlier messages are retry messages. `backup_checkpoint_retries_until_old_reader_finishes` still covers the retry path. The app itself is unchanged.

## [0.233.5] - 2026-12-20

### Changed

- Added database migration **v77**, which indexes the singles chart tables (`official_uk_single_chart_entries`, `vg_lista_single_chart_entries`, `ti_i_skuddet_chart_entries`, `norsktoppen_chart_entries`, and `billboard_single_chart_entries`) on `(artist_key, title_key, rank)`. Aurora looks up a track's best chart position by printed artist and title; without an index each lookup read the whole table (about 300,000 rows for the Official UK chart), and Aurora's slow-query log caught one holding the catalog for 22 seconds while Music Library waited to back up for **Move to Inbox**. A lookup now takes microseconds (34.5 ms to 0.002 ms on the Official UK table in memory), and the index builds in well under a second. A database restored without the indexes gets them back on the next start.

## [0.233.4] - 2026-12-20

### Fixed

- The SQLite fallback for album removal and Move to Inbox backups (added in 0.233.3) was extremely slow when backups go to **OneDrive\_musicbackup**: SQLite wrote the 6.4 GB copy page by page into the synced folder at about 0.6 MB/s, so the move would have taken hours and been stopped by Aurora's one-hour limit. The copy is now built next to the catalog on local storage (about 25 seconds), then copied into the backup folder with one platform file copy, the same fast path ordinary backups use, and the local staging file is removed. Backups still go to OneDrive. This needs about one catalog's size of free space on the catalog's drive while the backup runs.

## [0.233.3] - 2026-12-20

### Fixed

- **Remove Album** and **Move to Inbox** no longer fail with "Music Library database is locked by another operation" when another app keeps reading an older catalog snapshot through the whole backup step (seen with Aurora for more than 90 seconds at a time, so 0.233.2's retries alone were not enough). After 30 seconds of checkpoint retries, the recovery backup is copied through SQLite's online backup API instead of a raw file copy. That copy includes every committed WAL change, cannot be blocked by old readers, and stays consistent because Music Library holds the catalog's write lock while it runs (about 25 seconds for a 6.4 GB catalog). The progress line says *"Another app is still reading the catalog; copying the recovery backup through SQLite instead."*

## [0.233.2] - 2026-12-20

### Fixed

- **Remove Album** no longer fails with "Music Library database is locked by another operation" when Aurora happens to be reading the catalog at the wrong moment. The WAL checkpoint taken before the recovery backup now retries in 5-second attempts for up to 90 seconds instead of giving up after a single 15-second wait. It releases the writer lock between attempts and reports each retry as backup progress (*Waiting for another app to finish reading the catalog…*). The backup still requires a complete checkpoint and an unchanged catalog before copying.

## [0.233.1] - 2026-12-20

### Fixed

- Kept well-known bands and matched MusicBrainz **Group** artists intact when **Separate artists** is enabled in **Charts → Artists** (for example **Earth, Wind & Fire**, **Blood, Sweat & Tears**, **Emerson, Lake & Palmer**, **Crosby, Stills, Nash & Young**, **Simon & Garfunkel**, **Hall & Oates**, **Kool & The Gang**, **Florence + The Machine**, and **Tom Petty and the Heartbreakers**). Also preserves protected bands inside semicolon-separated credits such as `Earth, Wind & Fire; Brian Tyler`.

## [0.233.0] - 2026-12-19

### Added

- Added a **Separate artists** toggle under **Charts → Artists → Advanced chart controls**. When enabled, collaborating artist credits separated by `&`, `and`, `,`, `;`, or spaced `/` and `+` (such as `Brian Tyler & Breton Vivian`, `Harold Faltermeyer, Hans Zimmer & Lorne Balfe`, `Felix Erskine And Lukas Burton`, or `Leopold Ross; Nick Chuba`) are split so each individual artist receives the credit's albums, tracks, 5-star and loved tracks, charted counts, rated albums, listening stats, and album score average.

## [0.232.0] - 2026-12-10

### Changed

- Updated the **Album Score** formula to use damped square-root loved density (`sqrt(loved_tracks / total_tracks) * ln(1 + loved_tracks) * 15` instead of `(loved_tracks / total_tracks) * ln(1 + loved_tracks) * 30`), balancing tighter short-tracklist releases against expanded film scores and multi-disc albums across Scores, Non-Scores, and Soundtracks.
- Added database migration **v76** to automatically recalculate saved `album_score` values (and update the latest `rating_snapshots.average_album_score`) with the new formula on startup.

## [0.231.1] - 2026-12-04

### Fixed

- Fixed a hover-preview timer leak in `AlbumCoverPreviewProvider` where child `AlbumCover` unmount cleanups could schedule a hide timeout after the provider had already unmounted, causing occasional post-teardown state updates (and intermittent `ReferenceError: window is not defined` failures in CI test runs).

## [0.231.0] - 2026-12-04

### Added

- Added an **Avg score from 100% rated albums only** toggle under **Charts → Artists → Advanced chart controls** (tracking the configured **Rated album threshold (%)**, default 100%). When enabled, each artist's **Avg score** only averages albums meeting that track-rating completeness threshold—excluding explicit album ratings on partially rated or unrated albums—and updates the column heading (for example **Avg score (100%)**).

## [0.230.1] - 2026-12-04

### Fixed

- Fixed deduplicated score sorting in **Charts → Score Credits → Matched Scores** and person drilldowns when **One credit per movie/TV show** is enabled: the highest-scoring representative album is now chosen per movie/TV title before sorting by the selected sort order (such as **Loved tracks**, **Rating**, **Year**, or **Album score**) and applying the result limit, so a replaced season no longer inherits another season's rank.

## [0.230.0] - 2026-12-03

### Added

- Added multi-person and multi-composer comparison search to **Charts → Score Credits**: entering comma- or semicolon-separated names (for example `Arnold Schwarzenegger, Sylvester Stallone, Bruce Willis`) now matches all listed people side-by-side in **People Charts** and **Matched Scores**, with removable comparison chips for quickly refining the list.

### Fixed

- Fixed the **Matched Scores** tab counter in **Charts → Score Credits** to show the filtered score count when viewing Matched Scores and ensured person searches in Matched Scores respect the selected role filter.

## [0.229.1] - 2026-12-03

### Fixed

- Fixed database backup retention (`enforce_backup_retention`) so it counts and prunes only `music-library-*.sqlite3` backup files instead of every `.sqlite3` file in `OneDrive\_musicbackup`, preventing shared sync databases (`aurora-state.sqlite3`, `aurora-history-*.sqlite3`, `musicbrainz-overlay-sync.sqlite3`) from consuming retention slots or being deleted.
- Fixed backup pruning to also remove `-wal` and `-shm` sidecar files alongside pruned backups and sweep any already-orphaned `music-library-*.sqlite3-wal`/`-shm` sidecars.
- Fixed database backup listing and restore validation to use only the active backup directory (`OneDrive\_musicbackup` when OneDrive is present) and ignore non-backup `.sqlite3` files.

## [0.229.0] - 2026-12-02

### Added

- Added **Top genres** next to **Top artists** in **Statistics → Listening**, ranking catalog genres by plays across matched tracks with period filtering (`All time`, `Last 30 days`, `Last 90 days`, `Last 12 months`).

### Changed

- Moved the **Listening sources** panel (Last.fm, ListenBrainz, and Aurora source configuration, sync, and play removal) from **Statistics → Listening** to **Settings → Providers**.

## [0.228.0] - 2026-12-02

### Added

- Added an optional **One credit per movie/TV show** checkbox (unchecked by default) in **Charts → Score Credits**. When enabled, multiple seasons, episode albums, or expanded editions matched to the same TMDB movie or TV series collapse into a single credit (represented by the highest-scoring album) across People Charts, Matched Scores, and person drilldowns.

## [0.227.2] - 2026-12-01

### Fixed

- Fixed TMDB movie/TV score matching and filtering to always use the album's **Year** (`albums.year`) instead of **Release Year** (`albums.release_year`, which is often a reissue or expanded edition year).
- Added database migration **v75** to automatically reset non-manual TMDB matches for albums whose `release_year` differs from `year` so they re-match cleanly on the next sync while preserving all other matches.

## [0.227.1] - 2026-12-01

### Fixed

- Fixed the **Charts** toolbar row layout so the 4-tab switcher (`Albums` | `Tracks` | `Artists` | `Score Credits`) never overlaps or gets hidden behind the `Table` | `List` | `Grid` view selector, and wraps cleanly on narrower windows.

## [0.227.0] - 2026-12-01

### Added

- Added sorting controls (**Album score**, **Rating**, **Year**, **Loved tracks**, **Title**, plus **Asc / Desc**) and loved-track counts (`♥`) to the person drilldown list in **Charts → Score Credits**.

## [0.226.0] - 2026-12-01

### Added

- Added **Genres**, **Exclude genres**, **Completeness** range slider, and **Reset filters** controls (alongside **Year from** / **Year to**) to **Charts → Score Credits**, applying consistently across People Charts, Matched Scores, and person drilldown lists.

## [0.225.0] - 2026-12-01

### Changed

- Excluded the `soundtrack` genre from automatic TMDB score matching so only the 12 movie/TV score genres (`action`, `animation`, `comedy`, `documentary`, `drama`, `fantasy`, `horror`, `sci-fi`, `thriller`, `tv`, `western`, `anime`) are matched automatically.
- Added database migration **v74** to automatically remove any non-manual TMDB matches previously saved for `soundtrack` albums while preserving all score matches.

## [0.224.0] - 2026-12-01

### Changed

- Upgraded **TMDB Score Credits** syncing (**Settings → Providers → Score credits · TMDB** and **Charts → Score Credits**) to start immediately in the background with a live progress bar, percentage, estimated time remaining (ETA), per-score match status updates, auto-refreshing coverage counts, and inline **Pause**, **Continue**, and **Cancel** buttons.
- Removed the 10,000-album cap on **Sync all pending** so large score libraries (20,000+ albums) can sync in a single resumable run.

### Fixed

- Fixed the **Charts** segmented tab bar (`Albums` | `Tracks` | `Artists` | `Score Credits`) so all four tabs stay cleanly on one row without wrapping `Score Credits` below the bar.

## [0.223.0] - 2026-12-01

### Added

- Added **TMDB Movie & TV Score Credits** integration (**Settings → Providers → Score credits · TMDB**) with secure Windows Credential Manager storage (and `.env` fallback for `TMDB_API_READACCESSTOKEN` / `TMDB_API_KEY` in development builds) plus Activity Center background syncing for non-game score albums.
- Added database migration **v73** (`tmdb_score_matches` and `tmdb_score_credits`) to permanently cache matched TMDB movies and TV shows locally, including **Directors**, **Creators** (TV), **Writers** (with **Screenplay** and **Novel / Book** jobs preserved), **Composers**, **Top Billed Actors**, and a `based_on_book` flag for book/novel adaptations.
- Added **Charts → Score Credits** with **People Charts** (rank Actors, Directors, Creators, Writers, Screenplay, and Novel/Book authors by score count, average album score, average rating, loved tracks, 5★ tracks, or book adaptations) and **Matched Scores** browsing, including a **Based on a book** filter and instant person drilldown (for example, listing every score featuring Sylvester Stallone).
- Added a **Film & TV Credits** panel on score album detail views showing matched movie/TV metadata, book-adaptation and composer-verified badges, clickable credit chips that open that person in **Charts → Score Credits**, and a manual TMDB search/rematch picker.

## [0.222.0] - 2026-11-30

### Changed

- Updated the **Album Score** formula to weight loved tracks by **density × log volume**: `((effective_album_rating * 0.5) + (ae_ratio * 100) + (tmoe_minutes * 0.3)) / 10 + (loved_tracks / total_tracks) * ln(1 + loved_tracks) * 30`. This keeps loved tracks central while preventing long tracklists from outranking tighter albums with a higher share of loved tracks.
- Added database migration **v72** to automatically recalculate saved `album_score` values (and the latest import run's `average_album_score`) with the new formula on startup.

## [0.221.1] - 2026-11-27

### Fixed

- When an album folder is rejected for holding more than one album or album artist (for example, when Aurora removes or moves an album), the error now names the first MP3 and an MP3 that differs, shows each file's **Album** and **Album Artist** tags, and counts how many MP3s differ, so you can find the mismatched tag.

## [0.221.0] - 2026-11-25

### Added

- **Search**, **Charts**, and **Smart Playlists** can filter by total plays, last-played dates, or days without a play using matched local listening history. Search and Charts can display and sort by **Plays** and **Last played**, and Charts can rank artists by either metric.
- **Discovery → Rediscover** surfaces tracks rated 4 stars or higher that you’ve played before and haven’t played in the past year, with links to the full Search results and playback in Aurora.

## [0.220.1] - 2026-11-24

### Fixed

- **Search → By sound** applies year and rating filters without the SQLite `no such function: unicode_lower` error. Its read-only catalog connection now loads the same Unicode support as regular Search.

## [0.220.0] - 2026-11-24

### Added

- Added **Play in Aurora** and **Queue in Aurora** to album headers, track rows, saved playlists, and sound and Discovery results. Aurora 0.80.0 or later resolves the selection in the shared catalog.
- Music Library opens album links from Aurora, including on a cold launch.

## [0.219.0] - 2026-11-24

### Added

- **Search → By sound** finds tracks from a sound description and filters by year, minimum track rating, or unrated status before ranking. Results show artwork, year, rating, and similarity, with links to the album and artist. Save the displayed matches as a playlist or open Sonic Atlas from the same workspace.
- **Describe a sound** is available as a Smart Playlist rule. Combine a description with catalog filters and refresh the playlist to rank the latest eligible tracks.

### Changed

- Sound discovery moved from Tools to Search. Use **Tools → Audio analysis** to manage the analysis that powers it.

## [0.218.5] - 2026-11-22

### Changed
- **Release runs finish faster**: the Release workflow ran the full verification gate (`npm run check`) and only then started building installers, so a release took about 44 minutes. The gate now runs in its own Windows and macOS jobs beside the installer builds, and publishing waits for both, so a failing check still blocks the release.
- **Rust build caches survive between releases**: the CI workflow saved a new 2.8 GB Cargo cache on every push, because its cache key hashed `src-tauri/Cargo.lock`, which changes with every version bump. Together with the release caches this went past GitHub's 10 GB cache limit, so the previous release's cache was evicted and every release compiled all Rust dependencies from scratch. CI now uses the same Rust cache as the Release workflow's Windows checks, with a key that ignores the app's own version. The audio analyzer, sound search worker and sonic-core build folders are now cached as well.

## [0.218.4] - 2026-11-22

### Fixed
- **Removing several albums from Aurora no longer stops with "database is locked"**: after each album removal or import, a background helper re-matches charts, refreshes smart playlists and optimizes the catalog. Only the chart re-match told Aurora's requests to wait; the smart playlist refresh and the final optimize/checkpoint wrote to the catalog while Aurora's next album preview or removal ran. On a large catalog that takes longer than the 15-second busy wait, so the request failed with "database is locked" or "Music Library database is locked by another operation". The helper now does all of its work while holding the maintenance and workflow locks. Aurora's requests wait up to four minutes for it, as they already did for the chart re-match, and the helper still lets Aurora's requests go first.

## [0.218.3] - 2026-11-17

### Fixed
- **Starting Music Library no longer shows "Catalog connections are busy"**: the Statistics query that counts albums by artist country rescanned every library artist for each imported MusicBrainz origin. On a large catalog it took 15 to 40 seconds and held one of the four catalog readers while the other startup requests waited, so some of them gave up. The query now goes through the artist counts once and finds origins by index. It returns the same counts in about a tenth of a second.

## [0.218.2] - 2026-11-14

### Fixed
- An Aurora tag edit that changed a disc tag from blank or `0/0` to `1/1` left the catalog without a disc number. The quick folder sync treats a blank disc, disc 0 and disc 1 as the same disc and kept the catalog's old value, so Aurora renamed the tracks `1-01 - Artist - Title` but its naming check, which reads the catalog, expected `01`. The sync now stores a real disc number from the file. A blank or `0` disc tag still keeps a blank or `0` catalog disc, and clears a disc 1 that the tag no longer has. Albums synced before this fix get their disc number the next time one of their tags is edited.

## [0.218.1] - 2026-11-14

### Fixed
- The 0.218.0 release build failed on macOS: the test for the folder that `relocateAlbum` gives a renamed album read Windows catalog paths with the platform's own path rules, which do not treat `\` as a separator on macOS. The folder is now worked out by splitting catalog paths on both separators, so it is the same on every platform, and network paths such as `\\NAS\Music` keep their prefix. This release ships the 0.217.0 and 0.218.0 changes.

## [0.218.0] - 2026-11-14

### Added
- Aurora's `syncExistingFolders` request accepts `reviewedAlbum: true` for one album the user reviewed in Aurora's library auto-tagger. That sync may renumber tracks, change disc numbers, remove tracks and change the album's tags in one album-sized update, so the album keeps its id, its remaining tracks keep their ids and ratings, and no reviewed import is needed. The album must keep its catalog id and Album Unique Id, and each remaining MP3 must keep its path and audio length; otherwise the sync stops with an explanation and the files keep their tags. The bridge reports `reviewedAlbumSync` in its capabilities. Aurora 0.58.0 uses it.

## [0.217.0] - 2026-11-14

### Added
- New Aurora bridge operation `relocateAlbum` renames an album folder and its MP3s in place and rewrites every path in the catalog, so the album keeps its ids, ratings, added date, play history, saved playlist entries, sonic analysis, hidden-favorites and rating-mission state. Aurora 0.58.0 uses it to rename a library album after its Album Artist, Album or Year tags change. The bridge reports `relocateAlbumFolders` in its capabilities.
- The rename is journaled under `aurora-bridge/relocations`. Files are staged under temporary names first, so swapped track names work, and a failure rolls every file and the folder back. If Music Library stops mid-rename, the next `relocateAlbum` or `syncExistingFolders` request finishes the job when the catalog was already updated, or restores the old names when it was not.
- The new folder name must be a valid Windows file name and must not already exist in the library root; a case-only rename is allowed. Track files keep the `.mp3` extension and may not overwrite files outside the album.

## [0.216.0] - 2026-11-13

### Added
- **Describe a sound** in Tools → Audio analysis: type a description such as “rainy Sunday jazz” and get the tracks that fit, with a match score, then save them as a playlist. It uses LAION CLAP `larger_clap_music_and_speech` (Apache-2.0) through a pinned ONNX export. At most three tracks per artist are listed and banned tracks are left out.
- Audio analysis jobs have a second step that embeds each checked track for sound search: up to three ten-second windows from the loud parts of its timeline. Continue analysis resumes it after a pause, a crash or a restart, and picks up tracks added to the library since, which get both steps. Progress is saved every eight tracks, and the idle and hours schedule applies.
- The model runs in a new sidecar, `music-clap-worker`. On Windows it uses the GPU through DirectML (`DirectML.dll` ships beside it) and falls back to the CPU. It reads only the windows it needs and decodes the next tracks while the model runs, about 13 tracks per second from a USB hard drive. If it crashes, the job restarts it and retries the affected tracks one at a time to find the file that caused it.
- The first run downloads the model (about 475 MB on Windows) from Hugging Face, resumes an interrupted download, and checks each file's SHA-256. Embeddings are stored by audio hash in `music-clap.sqlite3`, about 1.3 GB per million tracks.
- The Audio analysis panel shows a progress bar for each step (Bliss features, timelines, sound search), which step a running job is on, its time left, the model status and whether the last run used the GPU or the CPU.

## [0.215.8] - 2026-11-12

### Fixed
- MP3s whose frames carry a CRC checksum now get their correct length when they have no TLEN tag. Symphonia ignores the Xing/Info header in a CRC-protected first frame and estimates the length from the first 16 frames, which read Huey Lewis & The News - Jacob's Ladder as 1159 seconds instead of 214. Music Library now reads the frame count from the Xing/Info or VBRI header itself and uses it when the estimate differs by more than a second. The wrong length made Aurora background syncs fall back to "requires reviewed reconciliation", which blocked an Album Artist rename on five Huey Lewis & The News albums and an edit on The Fresh Prince of Bel-Air. Lengths that Symphonia already reads correctly are unchanged.

## [0.215.7] - 2026-11-11

### Fixed
- Tracks whose MusicBee rating frame holds a 5-step Windows-scale byte (51, 102, 153 or 204) now scan when a Default rating frame holds the same byte; Music Library reads the rating on the 5-step scale (153 = 3 stars, 204 = 4 stars). Before, the scan failed with "unsupported MusicBee rating byte 153", which blocked Move to Inbox, imports and Aurora background syncs for albums such as Andrew Powell - Ladyhawke (1985), whose second disc has 30 such tracks. A MusicBee byte without a matching Default frame is still rejected.

## [0.215.6] - 2026-11-11

### Fixed
- The 0.215.5 macOS build failed: the new drive-letter sync test builds its album in a temp folder, which has no drive letter on macOS. That test now runs on Windows only, and a new test checks the drive-letter helpers on every platform. This release ships the 0.215.5 fix.

## [0.215.5] - 2026-11-11

### Fixed
- Aurora tag edits for albums whose catalog folder starts with a lowercase drive letter (`d:\MUSIC\...`) now sync. One import stored seven albums that way, and Music Library compared paths exactly, so it reported their MP3s as "not represented in the active Music Library catalog" and the edits waited forever. Album and single-file syncs now use the catalog's spelling when a folder differs only in drive-letter case, as Windows does. The catalog folder is left as it is.

## [0.215.4] - 2026-11-11

### Changed
- **Move to Inbox and Remove album finish 25-40 seconds sooner**: when the removed album or its songs were on a chart, the removal re-matched every chart against the whole catalog (over a million tracks) before Aurora could continue. Deleting the album already clears its chart links in the same atomic commit, so the removal now leaves a durable `pending-chart-rematch.json` marker and the detached helper that refreshes smart playlists runs the complete re-match afterwards (before the playlist refresh, since playlists can filter by chart rank). Entries then relink to another owned copy as before. The helper holds the bridge workflow lock while it writes; an Aurora request that arrives meanwhile waits for it (up to four minutes) instead of reporting that another intake is running. If the helper stops early, the next successful Aurora operation starts it again.

## [0.215.3] - 2026-11-11

### Fixed
- **Aurora previews no longer spend minutes on old plans**: before each preview, Music Library resumes unfinished post-import work (quality cache, cover archive) from earlier Aurora plans. Plans that could never complete were retried every time: an album with no cover in its files or the cover archive, or an album whose files changed after the import (which also re-hashed every MP3 on each attempt). On a large library this added about two minutes to every Move to Inbox, Remove album and add preview. Each plan now records when its work is done: missing covers become a one-time warning ("Add one with Music Library's cover tools"), a changed album is marked abandoned and no longer retried, and finished plans are skipped without reading the catalog. The first preview after updating clears the existing backlog once; later Move to Inbox previews take about a second.

## [0.215.2] - 2026-11-10

### Fixed
- **Move to Inbox from Aurora is fast again**: the preview wrote the whole catalog to a snapshot and compared every row just to remove one album. On a large library that took over two minutes and then hit Aurora's five-minute limit ("Music Library took too long to complete previewMoveToInbox"). Move to Inbox now uses the same album-sized plan as **Remove album**: it records only the selected album's catalog rows, rechecks them under the write lock when you apply, and deletes just that album. Other albums can change in between without invalidating the move. Tracks already deleted from disk are still verified and removed with the album, and the recovery backup, file verification and atomic commit are unchanged.

## [0.215.1] - 2026-11-10

### Fixed
- **Move to Inbox** (and **Remove album**) from Aurora now works for an album whose catalog still lists a track that was deleted from disk. Before, the move stopped with "does not have the exact MP3 identity set". Music Library now checks each missing track (its folder is readable, the MP3 is gone, the catalog row is consistent) and removes it from the catalog together with the rest of the album. A track in a folder that cannot be read is still treated as unknown, so the move stays refused.

## [0.215.0] - 2026-11-10

### Added
- **Filter by several artists at once**: the **Album artist** field in **Search**, **Charts** and **Albums** (and **Track artist** / **Display artist** for track views) now takes several names separated by commas, the same way the genre fields do. `Genesis, Phil Collins` gives one combined list or chart with both artists' albums. Each name uses the chosen comparison (**Contains**, **Equals**, **Starts with**); with **Does not contain**, every listed name is left out. Names that contain a comma still work: the whole text is also matched as one name, so `Earth, Wind & Fire` finds the band, and double quotes keep a name together (`"Earth, Wind & Fire", Chicago`).

### Fixed
- The 0.214.1 release build failed because one importer test still expected the old "needs a reviewed import" outcome when an album's files change during a deletion sync. The test now expects the retryable "interrupted" outcome that 0.214.1 introduced, so this release also ships the 0.214.1 Aurora retry fix.

## [0.214.1] - 2026-11-10

### Fixed
- **An Aurora sync interrupted by a change no longer looks like an edit that needs review**: when an album's MP3s or the catalog changed while Music Library synced Aurora's tag edits (for example because the next rating was saved), the sync was refused with the same "requires reviewed reconciliation" message as a change it cannot apply. Aurora treated it as permanent and stopped retrying the folder, which left 108 folders and 277 edits waiting. Music Library now reports "background sync was interrupted", which Aurora 0.56.4 retries automatically; edits that need a reviewed import still report the old message.

## [0.214.0] - 2026-11-09

### Added
- **Artist charts can use the years to pick artists and still count their whole career**: in **Charts > Artists**, **Year from/to** and **Exclude years** limit which albums and tracks are counted, so with 1980–1989 Johnny Cash showed 11 albums and no fully rated ones, because his rated albums are from earlier decades. The new **Use years to pick artists, count their whole career** checkbox under the year fields uses the years only to choose artists (those with an album or track in the range). Albums, tracks, rated albums, average score and the other columns then cover every album and track, so 1980–1989 with **Maximum rated albums** 0 now lists artists active in the 1980s who have no fully rated album at all. The option is off by default, is saved with the chart, and has no effect when no years are set.

## [0.213.1] - 2026-11-06

### Fixed
- **A corrected year or publisher no longer blocks Aurora's rating import**: when you changed an album's Year or Publisher tag (for example to match RYM) and then rated its tracks, Music Library refused the automatic sync with "requires reviewed reconciliation". Aurora kept showing **Pending tag import** and retrying, so the ratings never reached the library and the album stayed out of the Charts "100% rated" count (Bootstraps showed 2 of 3 albums). The tags in the files are now the source of truth: a Year or Publisher edit is written to the album, its tracks and the raw rows, the search indexes are refreshed, and the change appears in the library update history in the same sync as the ratings.
- A Year or Publisher change is applied only when every track in the album carries the new value; an album edited on just some of its files still waits for a reviewed import instead of letting the first track decide. A single-file sync whose Year or Publisher differs from the catalog now reads the whole album folder first. Albums that were stored without an Album Unique Id (their id contains the year) and track or disc renumbering still use the reviewed import.
- Albums already stuck as **Pending tag import** stay paused: Aurora stops its automatic retries after three refused attempts. After updating Music Library, make any new tag edit on one of the album's tracks in Aurora (for example change a rating and change it back) and the folder is queued again and syncs.

## [0.213.0] - 2026-11-06

### Changed
- **Database backups now go to OneDrive**: the safety copies made before an import, an album removal or replacement, a restore and the artist-split and Music Tools fixes used to sit in `%APPDATA%\com.local.musiclibrary\backups`, beside the database they protect, so one disk failure took both. They are now written to `OneDrive\_musicbackup` (the folder is created on first use) and OneDrive syncs them off this computer. Backups you already have in the old folder still appear under **Settings > Data & Backups** and can still be restored; new backups are only written to OneDrive, and retention only prunes that folder. If no OneDrive folder is found, the app keeps using the old folder instead of failing the operation.

## [0.212.2] - 2026-11-04

### Fixed
- **Aurora could not replace an album whose folder name spells a colon differently**: the Aurora bridge treated an incoming album as a replacement only when a library folder had exactly the same name (ignoring case). Aurora's Inbox writes `An American Tail_ Fievel Goes West` while older library folders say `An American Tail  Fievel Goes West`, so the album was previewed as an addition and then refused with "The selected albums are already represented in the catalog". Folder names that differ only by Windows-illegal characters (`: " / \ | ? * < >`), underscores, repeated spaces or case are now the same release and are previewed as a replacement of the existing folder. An exact name still wins, and two different library folders that both match stop the preview with a clear message instead of guessing.

## [0.212.1] - 2026-11-03

### Fixed
- **Album singles used the reissue year**: an album's age was taken from its Release Year, so a 1983 album with a 1999 reissue looked like a 1999 album. Its 1983 singles then fell outside the window around the album and were saved as "possible", which are never shown (for example "Break My Stride" and "The Kid's American" on Matthew Wilder's *I Don't Speak the Language*). Matching now uses only the album's **Year**, never Release Year; an album with no Year cannot confirm a title match (a MusicBrainz `single from` link still can). About one album in seven in the library has two different years, so this affected many artists.
- Schema version 71 marks the artists whose albums have a missing Year or a different Release Year for a recheck, so the next **Find singles for all artists** or **Continue** corrects them without a full recheck.

## [0.212.0] - 2026-11-02

### Added
- **UK music-paper and sales charts in Published Charts**: the chart books now ship with the app next to the US ones, so the Published Charts view, the Artists chart's **Lesser charts** list and Aurora can use them. They are the NME Singles Chart (1960-88), Melody Maker Singles Chart (1956-88), Disc Singles Chart (1958-67), Record Mirror Singles and British Singles Charts (1955-62), Pop Weekly and Top Pop Singles (1962-71), the Record Retailer EP and Breakers charts, the Melody Maker EP chart, the NME breakers and Top 12 British Artists charts, BMRB Next 25, Disc Breakers and Bubbling Under, and the Official Digital Download and Audio Streaming charts (2004-2023), plus the books' Official UK Singles Chart as a weekly archive. That is 72 yearly books and about 793,000 chart entries (the three one-off test or tiny series and an albums chart that sits in a singles book are left out). The chart picker groups charts by country.
- **Library tracks are checked against the UK charts** the same way as the US ones: printed version tags such as "(Radio Edit)", "(Airplay Mix)" or "(7\" Remix)" are ignored when the library title is plain, using the existing singles naming rules. Tracks you add from Aurora's Inbox are matched as soon as they are in the catalog, so no relinking step is needed.
- `scripts/rebuild_official_uk_singles.py` regenerates `CSV_SINGLES_UK` from the Official UK chart in the books (`--apply` saves a verified copy first); `npm run test:uk-singles` tests it.

### Changed
- **The Official UK singles chart now comes from the books for 1952-2022**: more complete than the earlier scrape, with full printed titles and credits, and with the top 200 for 1994-2017 where the earlier data stopped at 100. 2023 and later keep the earlier data. All 3,847 weeks keep their existing dates and ISO week keys; only the rows differ. Run **Imports → Official UK singles** once to load the new files (the previous ones are saved under `chart-ranking-backups`).
- Published Charts reads US and UK books of the same year side by side (the import record is now kept per book, `published_chart_import_books`). Existing installs do not re-import their US books.
- Aurora 0.54.1 labels the UK published charts as UK in its chart history and track chart peaks.

## [0.211.0] - 2026-11-02

### Added
- **Album singles now covers artists matched by name**: until now only the 814 artists you had linked to MusicBrainz could be checked. The shared MusicBrainz artist cache (`MusicBrainz\musicbrainz_cache.db`) already knows a MusicBrainz id for almost every artist in the library, but nobody had confirmed those name matches, so they are checked **after** the artists you linked and held to a stricter standard. Their singles are shown only when one of your albums is in that MusicBrainz artist's discography (same title, year within one), a MusicBrainz `single from` link ties a single to one of your albums, or at least two of your tracks match singles. Otherwise the result is stored as **possible** and never displayed, so a different band with the same name cannot put a 💿 on your tracks. The panel shows how many artists are matched by name only.
- Artists you linked, unlinked or ignored always keep your decision (a name match never replaces a link or revives an unlinked artist), placeholders such as "Various Artists" and MusicBrainz's special "Various Artists" and "[unknown]" entries are skipped, and name variants that share one MusicBrainz id are fetched once. Confirming a name match later by linking the artist checks that artist again.
- Schema version 70: the cache's name matches are copied into the catalog (refreshed whenever the cache file changes) and each check records whether it was made on a verified link or a name match.

### Changed
- The panel counts "artists checked" over every artist that can be checked, not only linked ones. A first full pass over the name-matched artists is one request per distinct MusicBrainz id (about 14,000 for a library like yours), so it takes hours; it can be paused and continued as before.

## [0.210.3] - 2026-11-02

### Added
- **Album singles notices new music and corrected links**: an artist is now checked again when you add or remove albums for them, or when you link them to a different MusicBrainz artist, instead of waiting out the 90 days. Artists you link to MusicBrainz for the first time are picked up the next time you start or continue a run. The check record now remembers how many albums the artist had (schema version 69); checks made by earlier versions are credited with today's album counts, so upgrading does not trigger a recheck of everyone.
- **Recheck every artist**: a third button under **Settings → Providers → Album singles** checks every linked artist once more, even those that are up to date. It can be paused and continued like the other runs, and a continued run only covers the artists it had not reached yet.

### Changed
- The "artists checked" figure now means artists whose result is up to date, so it drops when new albums or link changes make some artists due again.

## [0.210.2] - 2026-11-02

### Changed
- **Album singles shows what is happening**: the panel under **Settings → Providers → Album singles** now works like Audio analysis. It always shows how many linked artists are checked (for example "1,234 of 3,000"), how many singles are confirmed, how many artists are still to check and when the last check ran, and these numbers are still there after a restart. While a run is active it shows a progress bar, the artist being checked and a time estimate, with **Pause**, **Continue** and **Cancel**. Starting a run no longer ties up the button until it finishes, so you can leave the page. A run that stops (for example when MusicBrainz stops answering after ten artists in a row fail) keeps its reason on screen and offers **Continue**, and the last finished run's summary stays visible. Pausing takes effect after the current artist and everything finished is already saved.

## [0.210.1] - 2026-11-02

### Added
- **Find singles for all artists**: a second button under **Settings → Providers → Album singles** checks every artist that is due in one background job, instead of 25 per click. Progress shows under Jobs, and you can cancel and resume later because each artist is saved as soon as it finishes. Requests stay under MusicBrainz's limit of one per second, so a large library can take hours.

### Changed
- **Album singles no longer hold the catalog during the run**: the job now opens the catalog only for a quick read and a small write per artist, and never while it waits for MusicBrainz, so imports, edits and other background work are not held up by a long run.

## [0.210.0] - 2026-11-02

### Added
- **Album singles**: Music Library can now work out which album tracks were officially released as singles, so Aurora and Tonehavn can mark them with a 💿. Use **Settings → Providers → Album singles → Find singles for 25 artists** (repeat it to work through the library; each batch skips artists checked in the last 90 days). For every artist linked to MusicBrainz it reads the artist's Single release groups, and for albums whose MusicBrainz release group is already cached it also reads MusicBrainz's own `single from` links. A link is trusted outright. A title match counts as **confirmed** only when the single was first released from one year before to three years after the album, so a later greatest-hits single does not mark the original album; other title matches are saved as **possible** and are never shown. Live, remix, demo, DJ-mix and compilation groups are ignored, and version tags such as "(Single Version)" or "- 2011 Remaster" do not stop a match. Results go to the new `track_singles` catalog table (schema version 68), keyed by `lower(trim(album_artist_display))` and `lower(trim(title))` like the Last.fm popularity cache. Discogs is not used yet. The Music Library album page does not show the 💿 yet.

## [0.209.2] - 2026-10-31

### Added
- **Loved tracks on album pages**: the album track list has a new **Loved** column that shows a red heart next to each loved track, like the artist album view. The caption under each track title now always shows its genre; before, a loved track showed "Loved" there instead of its genre.

## [0.209.1] - 2026-10-31

### Changed
- **Luna now runs on GPT-6 Luna**: every Luna feature (Ask Luna in Search and Charts, current-view and Music Map questions, Library analyst, Playlist Builder, outside-library Discovery, and Music Research) now calls OpenAI's `gpt-6-luna` model instead of `gpt-5.6-luna`. Requests keep the same settings (strict Structured Outputs, `store: false`, low reasoning effort, bounded output), and AI settings show the new model name. Snapshots saved with the old model still reopen and keep their recorded model name.

## [0.209.0] - 2026-10-31

### Added
- **Sound timeline on album pages**: the first feature that reads the per-second timelines. Open an album and the **Sound timeline** panel lists its tracks with their timeline state (ready, not saved yet, not analyzed, failed) and opens the first ready track. It draws level, brightness, stereo width, left/right correlation and a pitch-class strip along the track; pointing at a moment, or focusing the chart and using the arrow keys, reads out the values at that second. Mono files hide the stereo lanes, files edited after analysis ask for a new analysis, and tracks over ten minutes are averaged to at most 600 points (level averaged as power). The panel opens the catalog and analysis files read-only and never decodes audio.

## [0.208.3] - 2026-10-30

### Fixed
- **Saved charts reopen on the right tab**: a chart saved from the Artists tab stored the Albums settings instead and always opened as an album chart. Saving from Artists now keeps the artist ranking, sort and filters, and clicking a saved chart in the Chart Library switches to the tab it was saved from (Albums, Tracks or Artists). Each saved chart now shows its tab, for example "Artists · Highest average album score". Artist charts saved before this version only have Albums settings, so save them again from the Artists tab.

## [0.208.2] - 2026-10-29

### Fixed
- **Chart Library exports work again**: exporting from the Albums, Tracks or Artists chart wrote the file but then stopped with "Export failed: Could not record export", because the export log was written through a read-only database connection. The log entry now goes through a writable connection, so the export finishes and reports its file.

## [0.208.1] - 2026-10-29

### Fixed
- **Already analyzed tracks now get per-second timelines**: a saved analysis queue, including a finished one with failed tracks, skipped every entry it had already checked, so **Continue analysis** and **Analyze library** never added timelines to the 1.1 million tracks analyzed before 0.208.0. A saved queue now reopens its checked entries once per timeline format; entries that already have a timeline finish without decoding, and saved sound features do not change. The queue's progress restarts from zero when this happens.

## [0.208.0] - 2026-10-29

### Added
- **Per-second timelines**: audio analysis now saves one row of 29 measurements per second of each track (pitch-class energy, brightness, level, stereo width, left/right correlation and 13 timbre coefficients) in a separate `music-timelines.sqlite3`, about 12.6 GB for a 1.1-million-track library. Already analyzed tracks get a timeline on the next analysis run, without changing their saved sound features. **Tools → Audio analysis** shows timeline coverage and size. No feature reads timelines yet.

### Changed
- The analyzer reads stereo for timelines in a second decode, so Bliss features stay identical. Analyzer results may now be up to 1 MiB; diagnostics stay limited to 64 KiB. A timeline that cannot be decoded is recorded with the timeline and never fails the track.

## [0.207.1] - 2026-10-29

### Added
- **Export progress and errors in the Chart Library**: pressing an export button now shows "Exporting XLSX…" and disables the buttons until it finishes, and a failed export shows its error message instead of failing silently. This applies to the Albums, Tracks and Artists exports.

## [0.207.0] - 2026-10-29

### Fixed
- **Exporting from the Artists tab now exports the artist ranking**: the Chart Library export buttons always ran the Albums export, so on the Artists tab they spent a long time writing every album in the library instead of the artists on screen.

### Added
- **Artists chart export** in CSV, TSV, XLSX, JSON and TXT. It runs the current Artists ranking, sort and filters (up to 100,000 artists, not just the 100 shown) and writes Rank, Artist, Albums, Tracks, 5 Star Tracks, Loved Tracks, Charted Albums, Charted Tracks, Rated Albums, Rated Threshold % and Avg Album Score. Albums and Tracks exports are unchanged.

## [0.206.0] - 2026-10-29

### Added
- **Maximum albums and maximum rated albums on the Artists chart**: under Advanced chart controls, **Maximum albums** and **Maximum rated albums** hide artists with more albums, or more albums at or above the rated threshold, than the number entered. Together with the existing minimums they select a range, for example artists with 1 to 3 albums, or artists with no fully rated album yet (maximum 0).

## [0.205.0] - 2026-10-29

### Added
- **Lesser charts count toward charted tracks on the Artists chart**: under Advanced chart controls, a new **Lesser charts (Published Charts)** list shows every Billboard series in the Published Charts collection, such as Mainstream Rock Tracks, Modern Rock Tracks, Adult Contemporary and Bubbling Under. Tick any of them, or press **Include all lesser charts**, and tracks that reached those charts count as charted tracks alongside the Billboard, UK, VG Lista, Ti i Skuddet and Norsktoppen sources. None are ticked by default, so existing counts do not change.
- Library tracks are matched to the published chart rows with the same song matcher Artists → Chart Busters uses, once, and the result is kept in memory until the library or the published charts change, so later toggles are quick. The first ranking that uses lesser charts takes longer while that match runs.

## [0.204.2] - 2026-10-29

### Fixed
- **The Artists chart's ranked column is readable in the dark theme**: the highlighted column (Albums by default) used a near-black text colour on the dark background, so its numbers were invisible.
- **Toggling chart sources no longer shows "Catalog connections are busy"**: every tick of a source started another artist ranking query that could not be cancelled, so a few quick clicks used up all catalog readers. The Artists chart now runs one query at a time and skips superseded ones, and it counts results in the same pass as the page instead of aggregating twice.
- **The Artists button now sits inside the Albums / Tracks / Artists switch** instead of wrapping below it.

### Changed
- **Flexible rated-album threshold and minimum**: under Advanced chart controls, **Rated album threshold (%)** sets how much of an album must be rated to count (default 100, so 85 counts albums that are at least 85% rated) and **Minimum rated albums** hides artists with fewer such albums. The ranking column is labelled with the chosen percentage, for example "85% rated".
- **Artist chart columns are sortable**: click any column header (Albums, Tracks, 5★ tracks, Loved, Charted albums, Charted tracks, 100% rated, Avg score) to rank by it, and click the active header again to flip the direction. An arrow marks the sorted column. The Ranking and Direction selects still work and stay in sync.

## [0.204.1] - 2026-10-29

### Fixed
- **The 0.204.0 release build no longer fails on a timing-sensitive test**: the Listening history test that saves a ListenBrainz account clicked Save before a slow runner had settled the card, so nothing was saved and the Windows verification gate failed. The test now types the user name until Save is enabled. No app behaviour changed, and 0.204.0 never published.

## [0.204.0] - 2026-10-29

### Added
- **Artist charts**: the Charts page now has an **Artists** option beside Albums and Tracks. It ranks artists by most albums, most tracks, most 5 star tracks, most loved tracks, most charted albums, most charted tracks, most albums with a 100% rating completeness, or highest average album score, in either direction. Albums are credited to their Album Artist; tracks (track counts, 5 star, loved and charted tracks) are credited to the track's own Artist, so singles on compilations count for the performer. The table shows every measure for each artist, with the ranked column highlighted, and an artist's name opens the Artists page.
- The artist chart filters on genres and excluded genres, a year range and an excluded year range, origin countries and excluded origin countries, artist type, gender, and born, died, founded and dissolved year ranges. Artist name search, a minimum album count (useful for average album score) and an optional Various Artists row are also available.
- **Chart sources are selectable for charted counts**: charted albums count Billboard, UK and VG Lista by default, and charted tracks count Billboard, UK, VG Lista, Ti i Skuddet and Norsktoppen by default. Tick or untick any source under Advanced chart controls.
- A `get_artist_chart` command that groups albums and tracks per artist, reusing the album and track chart filters, with backend tests for every ranking, the chart-source selection, the include and exclude filters and paging, and tests for the Artists panel.

## [0.203.3] - 2026-10-28

### Fixed
- **Albums credited with "+" now get their Billboard and Official UK chart ranks**: MusicBrainz credits "Mike + The Mechanics" while the chart archives print "MIKE & THE MECHANICS" or "MIKE AND THE MECHANICS". The matching key folds "&" to "and" but drops "+", so the library key (`mike the mechanics`) never met the chart key (`mike and the mechanics`) and none of the band's albums were linked to any chart. Album chart matching, and the check that decides whether newly added albums touch the album charts, now also try the spelling with "+" read as "&". The stored key contract is unchanged, so no keys need rebuilding; the next chart reconciliation links the albums.

### Added
- A test that a "Mike + The Mechanics" album matches Billboard and Official UK rows printed with "AND", including the leading "THE" in "THE LIVING YEARS".

## [0.203.2] - 2026-10-27

### Fixed
- **Analyze library now picks up music added since the last analysis**: a saved analysis keeps a snapshot of the library from when it was first prepared. Starting Analyze library (or Continue analysis) after a failed or stopped run resumed that snapshot and only retried its failed files, so tracks added later were never queued. Every run of an all-library, favorites or album analysis now adds the tracks missing from its saved queue, leaving finished and failed items as they were.

### Added
- A test that resuming a prepared queue adds tracks that joined the library afterwards.

## [0.203.1] - 2026-10-25

### Fixed
- **Smart playlists now refresh after an Aurora import even when the desktop app is closed**: since 0.202.0 the import only left a marker for the desktop app to act on, so a library that is only ever updated through Aurora never refreshed its smart playlists. After a successful import the bridge now starts a small detached helper (music-library.exe --aurora-maintenance) that refreshes them and exits, without holding up Aurora and without taking the intake lock, so the next preview is never blocked. A refresh lock keeps the helper and the desktop app from evaluating every playlist at once, and a marker rewritten by a newer import is refreshed again. If the helper cannot start, the marker stays and the desktop app refreshes the playlists as before.

### Added
- Tests for the refresh lock (a holder keeps the marker, a release lets the refresh run), and for the helper refreshing the playlists and clearing the marker after a second batch.

## [0.203.0] - 2026-10-25

### Changed
- **Aurora previews of pure additions no longer copy the whole library**: previewing albums that are only being added used to write every catalog row (about 1.1 million) to a snapshot file, read it back and stage it into the database just to confirm that nothing existing changed, which took 40 to 124 seconds. The preview now writes and stages only the new albums' rows. The catalog is still read in full for the fingerprint that the apply step verifies, so a catalog edited after the review is refused and nothing is changed. Replacements and move-backs still stage the complete library.
- Applying such a preview inserts the new albums as before, takes the import history and rating snapshot totals from the catalog itself, and refuses any other combination of an additions-only preview, so a partial stage can never be read as the whole library.

### Added
- Tests that a second batch stages and writes only its own rows, with an unchanged delta of one added album and nothing removed, and that a catalog edit after an additions-only preview is refused without changing the catalog or the source.

## [0.202.2] - 2026-10-25

### Changed
- **Faster singles chart relinking**: reconciling singles charts built the same song-matching index over every library track once for each of the five chart sources. It is built once and shared, which removes four of the five builds (about a million tracks each) without changing any match. The Aurora import progress now reports album and singles chart relinking as separate steps so slow steps can be told apart.

## [0.202.1] - 2026-10-25

### Changed
- **Chart relinking writes only what changed**: reconciling singles charts (after an Aurora import that adds a charting track, a chart import or an album removal) used to clear every chart column on all ~1.1 million tracks and every matched chart entry, then rewrite the matches. It now stages the desired links and updates only the rows whose stored values differ, clears only links that no longer match, and leaves unchanged rows untouched. The resulting data is identical; a chart relink that took about a minute in an Aurora import writes a small fraction of the pages.

### Added
- Test that unchanged chart links are not rewritten, changed ones are, and links that no longer match are cleared.

## [0.202.0] - 2026-10-25

### Changed
- **Much faster Aurora Add to Library**: an Aurora import that only adds whole new albums now inserts just those albums, tracks and search entries instead of deleting and re-inserting the entire catalog (about 1.1 million tracks), rebuilding the complete search index and relinking every chart. Existing track and album rows keep their ids. Chart links are rechecked only when a new album or track could match a chart entry; otherwise the existing links are provably unchanged. Any delta the checks cannot prove (replacements, edits, removals, doubtful matches) still uses the full snapshot replacement.
- Smart playlists are no longer refreshed while Aurora waits. An Aurora import records a durable marker (`aurora-bridge/pending-smart-playlist-refresh.json`) and the desktop app refreshes them in the background within seconds of being open; if the app is closed the refresh waits for the next launch.
- The bridge now reports named catalog steps (`backingUp`, `catalogRows`, `searchIndex`, `charts`, `committing`, `maintenance`) so Aurora can show what the catalog stage is doing.

### Added
- Tests for the incremental addition (existing track ids, search rows, chart state and import history are preserved, with a second batch added to a populated catalog) and for the deferred smart-playlist refresh marker.

## [0.201.0] - 2026-10-23

### Added
- **Playable sonic atlas**: Music Library computes and persists versioned sound neighborhoods, representative tracks, stable brightness/level maps, and owned/rated/loved/available-history counts. Open Tools → Audio analysis → Open sonic atlas; search a track, explore regions, open albums and save reviewed region playlists.
- Explicit rebuilds, revision checks, recording freshness validation and unavailable states preserve reviewed regions. Two readable axes describe the map; full-profile sound distance selects neighbors and regions. Counts cover the bounded neighborhood, and absent history never implies unheard music.

## [0.200.2] - 2026-10-23

### Changed
- Document delivered **Blind tasting** in Aurora 0.46.0 and Tonehavn 0.53.0 / iOS build 70, including explicit saves, normalized listening, one downloadable iPhone round, sonic publication ownership and verification limits. Update both October opportunity reports with the implementation status.

## [0.200.1] - 2026-10-23

### Fixed
- Manual artist Origin Country saves now reserve database write access and retry temporary SQLite contention up to three times. Country reference and artist rows commit together, so a failed save leaves the previous values intact.
- Artist info now reports the underlying origin-country save error and gives retry guidance when the library remains busy, instead of showing only a generic reference-row error.

## [0.200.0] - 2026-10-23

### Added
- Shared **Same sound, different world** boundary policy for Aurora 0.45.0: stay within, ignore, or cross album-year decades, album-artist credits and catalog genres. Unknown metadata never proves a boundary; distances remain whole-track acoustic evidence.
- Document the three-track listening/reveal workflow, existing Music Library playlist saving, bounded selection and deferred country/history/Tonehavn features. Incorporate the companion report's correction that sonic neighbors already cross metadata borders frequently.

## [0.199.0] - 2026-10-23

### Added
- **A journey that fits your time** in Sonic journey: 1-720 minute budgets, optional audio storage limits, ordered beginning/middle/ending tracks and an indivisible complete album at an interior stop. Preview actual duration, unused time, file bytes and track start times; save the exact reviewed sequence.
- Shared bounded sonic planner with exact whole-second packing within its shortlist, identical-audio exclusion and current-file/duration validation. Aurora uses the same planner and the `timedSonicJourneysV1` save capability; Tonehavn Trip Tape can carry the complete published playlist without reselection.

## [0.198.1] - 2026-10-23

### Fixed
- Smart playlist creation, editing and refresh failing with `database is locked` when a background catalog writer committed after rule reads. Reserve catalog write access before reading rules, keep the analysis store read-only, and retry only SQLite BUSY/LOCKED failures from a fully rolled-back attempt. The desktop, automatic refresh and Aurora bridge paths share the same transaction ownership.
- Preserve the draft and existing saved playlist after persistent contention, report actionable busy guidance with the SQLite cause, and explain the disabled Save button when the playlist name is empty.

## [0.198.0] - 2026-10-22

### Added
- **Sonic Smart playlists**: save 1–8 positive sound examples alongside native metadata rules, a maximum acoustic distance, song limit, per-track-artist cap and manual/library refresh policy. Persist version, analysis profile and seed audio identities; publish deterministic nearest-example order.
- Exact indexed selection with adaptive expansion and a streamed fallback, current file/analysis checks, banned-track exclusion, seed failure reporting that retains the saved result, and explicit insufficient-match descriptions. Aurora 0.43.0 authors the same recipes through the new `sonicSmartPlaylistsV1` capability. Saved membership refreshes independently of playback queues.

### Changed
- Analyzed-song example search filters catalog text before joining audio features, avoiding a full analysis-first join while retaining literal search and existing freshness checks.

## [0.197.0] - 2026-10-22

### Added
- Shared **An album’s many sides** calculation and read-only native query: one to three real representative tracks, supporting groups and a contrasting track, derived from existing complete audio analysis.
- Track-to-album strand discovery with matching-cue evidence, complete coverage and file-freshness guards, pending Aurora bans, identical-seed-audio exclusion and explicit bounded shortlists. Aurora 0.42.0 provides the listening panel; no reanalysis or metadata changes are needed.

## [0.196.0] - 2026-10-22

### Added
- **Discovery → What should I rate next?**: time-bounded album and mixed audition missions with likely-fit, close-to-completion and deliberate-stretch choices. Reuse saved sonic analysis and the artist-held-out taste prior; preserve disc/track order for remaining album tracks and favor different sound anchors/artists in mixes.
- Shared active missions, actual-rating progress, completion/artist/anchor evidence, reviewed mission-to-playlist saving and capability-gated Aurora integration. Validate revisions, unrated order, bans, membership and exact recording identities; preserve unchanged audio after retagging. Selection and mission feedback never assign ratings.

## [0.195.0] - 2026-10-22

### Added
- **Discovery → Hidden favorites**, a shared five-track shelf with recognizable favorite anchors, rated rediscoveries, artist/album diversity, a broader discovery slot, and explicit available-history coverage. Exclude recent matched plays and identical-audio copies, banned/low-rated tracks, stale analysis and missing files.
- A bounded local five-star versus one-to-three-star ranking model, evaluated on held-out album artists. Show experimental fit bands and evaluation evidence when useful; fall back to favorite neighborhoods otherwise. Reuse saved analysis without decoding audio again.
- Shared **Keep for later**, **Not today**, reload and reviewed shortlist-to-playlist actions, backed by a durable store and the capability-gated Aurora bridge. Feedback never changes ratings; stale shelf actions and changed track identities are rejected.

## [0.194.0] - 2026-10-21

### Added
- **Statistics → Rated albums**, a cover-led history of fully rated albums with album artist, title, album year, genre, origin country, track count, duration, Album Rating, Album Score, and recorded completion date. Aurora completions appear automatically after a successful catalog sync.
- Search and combined genre, country, album-year, date-range, and date-evidence filters; sorting by completion date, score, rating, artist, title, and year; paginated results and album navigation with preserved filters.
- First recorded completion remains stable through reimports and subsequent rating changes. Previously completed imports are explicitly marked “First seen fully rated”; undated legacy albums remain undated, and removed albums retain available historical details.

## [0.193.0] - 2026-10-18

### Added
- **Statistics → In Review** with calendar Year, Month, Monday–Sunday Week, and Rolling 12 months reports, previous-period comparisons, local calendar navigation, and explicit in-progress and history-coverage states.
- Collection growth, recorded album-rating changes, newly rated tracks, completion gained, listening rankings, first-heard album discovery, top added genres, and biggest net album-rating changes. Listening highlights retain reviewed same-name artist identities and distinguish total from matched plays.
- A reconstructed yearly **taste drift** chart for 4★+ album ratings with exact genre shares, complete Markdown exports, and a shareable PNG summary card. Reports explain initial-import baselines, current genre labels, missing history, and snapshot limitations.

## [0.192.1] - 2026-10-17

### Fixed
- Prevent Audio analysis from stopping with Windows `Access is denied` when a random temporary output filename collides with an existing directory, including a case-insensitive name match. Capture analyzer results and diagnostics through concurrently drained, bounded pipes instead of creating and reopening two Temp files per track.
- Preserve pause/cancel, per-track timeouts, and the distinction between individual file failures and fatal analyzer errors. Stop excessive output without unbounded memory or disk usage, reap the analyzer on failure, and retain saved results and queue checkpoints for **Continue analysis** after updating.

## [0.192.0] - 2026-10-16

### Added
- **Unresolved artists → Auto-resolve & update** searches MusicBrainz for artists missing an MBID, saves a unique exact-name match as unverified, and automatically refreshes artist info, origin country, and album/EP discography. Choose how many artists to try (10 by default; editable from 1 to 1,000) using the current search, missing-info, Year, and sort filters across all pages.
- Batch progress, Stop after the current artist, individual outcomes, and direct MusicBrainz links for matched artists and review candidates. Results remain available while moving between workspaces; failed lookups do not block later artists.

### Fixed
- Auto-resolve saves the MBID and refreshed metadata in one transaction, preserves manual origin countries, and rechecks eligibility before saving. Existing MBIDs, explicit unlinks/ignores, and split artist identities are preserved; ambiguous or truncated search results require manual review.

## [0.191.0] - 2026-10-16

### Added
- **Artists → Unresolved artists** lists profiles missing core Artist info, with individual missing-field filters and an **Only this field missing** option. Results open directly in the existing Artist info editor for manual MBID/origin corrections and MusicBrainz updates, and refresh after saving.
- Sort unresolved artists A–Z, Z–A, or recently added; combine name search with an inclusive album **Year** range. Filtering and counts cover the full catalog before pagination and preserve separate same-name profiles. Recently added uses the profile's first recorded creation date, which survives subsequent imports and metadata updates.

### Fixed
- Settle Artist info loading together with its fetched data so a completed cache lookup cannot leave MBID, country, and Update controls disabled. Keep Artist info open while working through unresolved results and move back to the last available page when corrections shrink the result set.


## [0.190.2] - 2026-10-14

### Fixed
- Put **Continue analysis**, saved queue progress, current errors and **Pause analysis** directly in Tools → Audio analysis. Saved jobs stay discoverable beyond the recent Activity history window. Continuation loads independently of slower coverage queries; Activity Center changes update the panel without overlapping coverage scans.
- Reuse the existing unfinished job and batch when **Analyze library**, favorites, album analysis or reuse verification is started again. Serialize job selection/enqueueing, retain completed checkpoints, and reject overlapping different scopes.
- Reclaim superseded historical queues before analysis continues, retaining all live/paused queues and the newest queue per scope/album. Historical job Retry rebuilds a reclaimed snapshot and reuses saved audio features. Chunked cleanup is restartable; large free space is compacted and subsequent reclamation uses incremental vacuum. Completed analysis, source files, scheduling and unresolved failure records are preserved.

## [0.190.1] - 2026-10-14

### Fixed
- Separate listening-history Top artists and navigation by reviewed artist profile, with visible descriptions for same-name artists. Rebuild older play links after splits without requiring another catalog or history import; preserve compilation Track Artist credits.
- Keep ambiguous same-name plays in **Unmatched plays** with an **Unresolved artist** label instead of assigning a tied song to an arbitrary group. Distinguish unmatched albums and paths.
- Preserve distinct same-source plays sharing a timestamp and song title when album or file evidence differs. Cross-source deduplication rejects conflicting evidence and requires a shared path, recording ID or uniquely identifying album for ambiguous artists. Schema 67 preserves existing play IDs and source records.

## [0.190.0] - 2026-10-13

### Added
- **Artists → Split artist** creates separate profiles for artists sharing a name, with distinguishing descriptions and independent MusicBrainz IDs. Review all albums, select the ones to move, or assign them to an existing same-name profile.
- Durable catalog assignments survive full and folder reimports while preserving Track Artist, Album Artist, music tags, and source files. Ambiguous new albums appear under **Unassigned albums** for review.
- Schema 66 publishes artist identities, album assignments, and a monotonic revision for Aurora and Tonehavn. Artist browsing, metadata, artwork, discography, filters, and discovery use the assigned identity.

## [0.189.2] - 2026-10-13

### Fixed
- Prevent unrelated writes from another SQLite connection during the recovery backup from falsely rejecting a reviewed Aurora intake. A changed database data version now triggers a catalog-content, authoritative-album-rating and completed-import-revision check inside the immediate apply transaction. Real catalog edits and source/destination file changes still stop the import.
- Report a genuine catalog conflict after verified destination rollback as `stalePlan`, allowing Aurora's existing bounded re-preview to compare the reviewed albums again. Retained, changed, or unverifiable destinations and ambiguous commit outcomes remain non-retryable recovery errors.

## [0.189.1] - 2026-10-13

### Fixed
- Show saved playlists immediately from their stored snapshots instead of waiting for every Smart playlist to scan the catalog. Automatic Smart rules refresh separately in the background, preserving manual refresh policies and the current draft.
- Show **Loading playlists…** during the initial read, distinguish load failures from an empty library, and allow retry. Keep existing playlists visible during refresh and prevent late responses from undoing a save or deletion.

## [0.189.0] - 2026-10-13

### Added
- **Better artist imagery** (October app review, new feature 10): Artist Overview and selected Career Peaks cards load real portraits from MBID-keyed fanart.tv, with Wikidata P18 / Wikimedia Commons as the portrait fallback. HD logos and backgrounds appear with source links; Commons photos show their author, individual license, license link, and file source.
- **Settings → Providers → Artist imagery · fanart.tv** validates and securely stores a project API key and optional personal key, tests the connection, removes stored keys, and syncs the next 50 artists as a cancellable Activity Center job. Development builds accept the ignored `FANART_TV` / `FANART_TV_API_KEY` `.env` key for testing; installed builds use the credential store. Commons needs no key.
- Schema 65 stores artwork attribution, identity, expiry, and local asset paths. Portraits share the existing thumbnail protocol across Artists, Artist Index, Timelines, Discovery, and similar-artist views; logos and backgrounds use the same bounded ID-only protocol. Temporary provider failures keep previous images with a warning, artist relinks invalidate the cache, and unavailable results expire for later retry.

## [0.188.0] - 2026-10-10

### Added
- **Discovery → New Releases** checks all catalog album artists and Wish List artists against ListenBrainz's sitewide fresh-release feed. Browse announcements through one calendar month ahead, releases from the last 30 days, or a weekly digest of the next seven days; search artists/titles, filter release types, hide owned releases, and add missing releases directly to Wish List.
- **Artists → New Releases** scopes the same radar to any selected artist. Discovery's **New & upcoming** shelf shares refresh and Wish List state with the complete view, and artist links open the existing Artists page.
- Schema 64 keeps the release feed and resolved artist identities in the catalog and its backups. The radar refreshes on opening when its daily cache expires, retains saved results during provider failures, and reports last-check time and artist identity coverage. It reuses the optional ListenBrainz token from the system keychain; unresolved exact single-artist feed candidates are checked in bounded MusicBrainz batches without guessing ambiguous names.

## [0.187.1] - 2026-10-10

### Fixed
- **Statistics → Listening → Top artists** now ranks plays by each matched track's Artist, falling back to the Album Artist only when the track has none, so compilation plays no longer pile up under "Various Artists". Already-imported plays are re-ranked automatically. Top albums still group by album.

## [0.187.0] - 2026-10-10

### Added
- **Statistics → Listening** imports listening history from Last.fm (`user.getRecentTracks`) and ListenBrainz (optional user token in the system keychain), and from Aurora through the new protocol-1 `recordPlays` bridge operation and `recordPlays` capability.
- Most played tracks, albums, and artists for all time or the last 30, 90, or 365 days; recent plays; plays per month; **Rediscover** (5★ tracks not played in three years); **Unplayed 5★**; **Least played 4★+** albums; and **Not in library** plays.
- Syncs run as cancellable Activity Center jobs. The first sync imports the whole account and later syncs read only newer plays. Plays from two sources within ten minutes count once, and each source's plays can be removed and imported again.
- Schema 63 stores plays with loose artist and title keys and links them to the current catalog tracks. Links are rebuilt automatically after imports, preferring an exact Aurora file path, then the album named by the play, then the song artist's own album.

## [0.186.3] - 2026-10-10

### Fixed
- Enable MPEG layer I/II decoding for audio stored under `.mp3` filenames. Add a bounded packet-to-EOF fallback for valid MP3s whose header duration is unavailable, matching the normal mono conversion and resampling without changing the saved analysis profile.
- Continue library analysis after individual file errors instead of stopping at ten failures in an album. Save every failure for later retry; stop immediately on analyzer launch/crash/protocol or database faults, preserving completed results and remaining checkpoints.
- Gate analyzer packaging on tagged MP3, MPEG layer II and missing-duration fixtures. Regression coverage verifies complete fallback features, recoverable error exits and queue continuation.

## [0.186.2] - 2026-10-09

### Fixed
- Accept reviewed album replacements that leave the catalog album summary unchanged. Compare staged replacement identities with the importer's normal album comparison instead of requiring every replaced folder to increment the changed-album count.
- Persist the verified expected count through apply, preview cleanup, and recovery, retaining compatibility with older plans and rejection of unrelated album changes.

### Added
- Intake preview reports whether every incoming MP3 matches the existing relative filename, size, and SHA-256 digest. Aurora 0.34.1 distinguishes identical copies from different files before replacement confirmation; sidecar differences do not claim that the music differs.

## [0.186.1] - 2026-10-09

### Added
- Protocol-1 `playlistAuthor` bridge operation and `playlistAuthoring` capability for Aurora 0.34.0: empty regular playlists, rename/delete, ordered append, move and remove, preserving duplicate songs and unavailable entries.

### Fixed
- Reject stale Music Library snapshot updates as well as Aurora edits using the opened playlist revision. Validate appended song identities transactionally, retain future JSON fields, and prevent manual song edits from changing Smart recipes or mixtape sides.

## [0.186.0] - 2026-10-09

### Added
- **Failed tracks** in Tools → Audio analysis: bounded pages with filename, folder, saved reason and latest failure time, complete CSV export through a Save dialog, and a **Retry failed tracks** action that queues only unresolved failures.
- **Analysis coverage check** reconciles every cataloged MP3 in Music Library's master database with saved current-profile audio features. It distinguishes recorded failures, absent analysis, older profiles and missing feature records, with paged results and a complete missing-analysis CSV export.

### Changed
- Preserve unresolved failures across jobs, retries and restarts, importing existing saved errors on upgrade and removing entries after successful analysis or reuse. Retry preparation retains reasons until a new result is recorded; Tools' failed count covers unresolved errors from all runs.
- Reports run away from the UI thread, use indexed pagination and stream CSV rows from consistent database snapshots. CSV publication is atomic, supports Unicode/quoted multiline errors, and neutralizes spreadsheet formulas.

## [0.185.1] - 2026-10-08

### Fixed
- Enable Symphonia's ID3/APE metadata readers in the standalone analyzer. Tagged MP3s and large embedded covers no longer fail as unsupported formats/codecs or expose artwork bytes to audio probing. Existing analysis profiles and saved results remain compatible.
- Audio analysis remaining time uses successful new work in the current run, excluding already analyzed tracks, failed attempts and idle waits. Estimates remain hidden until three samples, clear on failures/waits, and recalibrate after resume.

### Changed
- Stop an analysis batch after ten failures without successful new analysis, preserving checkpoints and showing the last error in Activity Center. Retrying rechecks failed items without discarding completed work.
- Run the finished native analyzer on a tagged MP3 fixture before bundling; decoder and invalid-profile failures block publication. Added CLI regression coverage for large ID3v2.3/v2.4 artwork and unchanged audio features.

## [0.185.0] - 2026-10-08

### Added
- Shared Smart playlist creation/editing in Playlist Builder and the Aurora bridge: native song/album rules, sorting, song limits, automatic/manual refresh and valid empty results.
- Atomic playlist creation from Aurora song/album selections, preserving order and validating current file identities. The companion advertises `smartPlaylistAuthoring` to prevent writes through incompatible builds.

### Changed
- Legacy Smart recipes retain their refresh behavior; new manual recipes skip import/list refresh. Album rules include complete matching albums before applying the song limit, and recipe edits retain advanced native filters.

## [0.184.1] - 2026-10-08

### Changed
- Mark the "Sounds like" similarity review item complete, documenting the shipped implementation and the scope of the real-catalog and synthetic full-scale benchmarks.

## [0.184.0] - 2026-10-08

### Added
- A persistent shared sonic tree index accelerates similarity without changing the analysis profile or sacrificing nearest-neighbor recall. Track and album matching, Aurora radios, journey waypoints, and Music Library Discovery shelves resolve shortlisted identities against current metadata and file observations.
- Reproducible native snapshot comparisons and a separate 1.1-million-vector release benchmark, including exact rank agreement and sparse-filter stress cases. See `docs/sonic-index-performance.md` for measured results and limits.

### Changed
- Catalog and analysis generations, filesystem incarnation guards, and bounded change journals keep recent edits and completed analysis usable alongside a saved tree. Rebuilds run in the background with a cross-process lock and atomic checksummed publication; missing, corrupt, incompatible, or excessively stale indexes use the streamed baseline.
- Exact coverage counts persist with the index and are reused after restart while source generations match; analysis-only checkpoints do not invalidate catalog MP3 totals. The index is a disposable local cache and is rebuilt after cross-PC analysis reuse; audio analysis backups continue exporting completed analysis only.

## [0.183.0] - 2026-10-08

### Added
- Discovery blends verified album sound similarity with Last.fm and genre evidence in **Because You Played / Loved**. Agreements receive priority, sound neighbors get regular places in the mixed shelf, and each result explains its anchor and MP3 analysis coverage.
- **Similar unrated albums** recommends sound neighbors of high-score or loved albums with no rated tracks. The See all explorer supports sonic connections, search, sorting and pagination; partial analysis is usable at 50% coverage with at least three analyzed tracks, or every track on smaller albums.

### Changed
- Discovery ranks up to eight anchors in one analyzed-path scan and verifies a bounded shortlist, excluding ineligible ratings, recent albums and anchor artists before ranking. Missing or incompatible analysis leaves existing recommendations usable with a visible explanation.
- Today's older Daily Edition snapshot upgrades once to include sound evidence. Saved editions keep their results until explicit refresh; archived editions remain immutable and compatible.

## [0.182.0] - 2026-10-08

### Added
- Configurable automatic audio analysis backups in Tools, with a six-hour interval and seven archives preselected. Saved deadlines survive sleep and restarts; the native scheduler runs while Music Library is open and retries failures after five minutes.
- A **Backups to keep** field and automatic retention after successful publication. Only validated automatic archives owned by this computer in the configured folder are pruned; manual, changed and other computers' backups are preserved. The panel shows last/next backup, progress and errors.

### Changed
- Manual and automatic exports share a backup lock to avoid overlapping snapshot work. Automatic backup settings and ownership receipts remain device-local and are excluded from portable analysis archives.

## [0.181.0] - 2026-10-08

### Added
- Audio analysis backup and cross-PC reuse in Tools, defaulting to OneDrive's `_musicbackup/sonic-analysis` folder. Unique versioned archives contain completed compatible features and weights, with a consistent SQLite snapshot, checksum and strict schema/profile validation.
- Reviewed, atomic cache merges preserve existing analysis, reject conflicting fingerprints or weights, and create a local feature safety backup. Foreign paths, catalog IDs, settings and jobs are never imported.
- A scheduled, resumable Verify reused analysis scan fingerprints current local MP3s without decoding unmatched files. Completed matches are immediately available to Aurora's search, similarity, radio and journeys. Normal analysis also reuses restored features.
- Verification has a separate Activity Center entry and shares a writer slot with extraction, so existing analysis can stay paused without blocking verification. Coverage follows the active batch after an older job resumes.

### Fixed
- Analysis writers reject a database from a future schema version instead of resetting its version marker. Fingerprinting can stop promptly when analysis is paused or cancelled.

## [0.180.1] - 2026-10-08

### Changed
- Sonic album matching counts complete MP3 coverage only for albums with analyzed paths, using the existing catalog indexes instead of revisiting unrelated albums.
- Track matching streams compact identity/features and loads display metadata only for final matches in one consistent read transaction. Journey candidate metadata is cloned only when shortlisted.
- Added an opt-in native snapshot benchmark and complete-response comparison tool for repeatable sonic performance checks.

## [0.180.0] - 2026-10-08

### Added
- Sonic journey playlists in Playlist Builder: 2–10 ordered stops, 1–10 connecting tracks per leg, analyzed-track search, reorder/remove controls, rating and genre filters, coverage guidance, and exact reviewed-order saving.
- Shared bounded journey selection uses existing compatible audio features, avoids repeated tracks across all legs, checks file freshness and Ban state, and supports Aurora journey playlist saves through the companion bridge.
- Saved journeys preserve their reviewed order and cannot enable Smart refresh; opening them identifies local sonic analysis.

## [0.179.0] - 2026-10-08

### Added
- Sounds like this album in album details: find local albums by the mean sound features of their analyzed tracks, choose 50%, 80%, or complete coverage, see partial-analysis counts, and open a matching album.
- Shared album aggregation and coverage rules preserve current catalog identities and exclude banned, changed, missing, and incompatible track results. Existing MP3 analysis is reused without decoding again.

## [0.178.2] - 2026-10-07

### Fixed
- Starting album, favorites, or library audio analysis now saves the idle/time-window settings shown on screen before queueing the job. A failed settings save prevents queueing; schedule controls stay locked while saving, and Save schedule still applies changes to an existing job.
- Activity Center changes from Waiting to Analyzing before processing the next file when the saved schedule permits work.

## [0.178.1] - 2026-10-07

### Fixed
- Universal macOS installer builds now prepare the Apple Silicon and Intel analyzer sidecars required by each Tauri Cargo build, alongside the combined universal analyzer. The verification gate covers all three artifacts and the Windows executable naming; macOS release validation checks both architectures in the packaged analyzer.

## [0.178.0] - 2026-10-07

### Added
- Local MP3 audio analysis with saved per-track results, resumable Activity Center jobs, Windows idle-only scheduling, optional overnight hours, and Sounds like playlists shared with Aurora.
- Packaged GPL-3.0 Bliss analyzer sidecar with pinned feature/decoder versions and license/source notices.


## [0.177.0] - 2026-10-07

### Added
- One name identity module, `src-tauri/src/identity/`, with named and documented levels: `display_key`, `artist_key` (and its SQL twin), `strict_key`, `loose_key`, `loose_artist_key`, `credit_keys`, and `edition_title_key`. Every matching feature now calls one of them instead of its own copy; 26 copied or wrapper normalizers are gone, and `chart_identity.rs` moved in as `identity/loose.rs`.
- A golden corpus (`identity/golden_corpus.csv`, 83 rows across 8 levels) of tricky names such as `Hall & Oates`, `KISS`, `Sigur Rós`, `AC/DC`, `P!nk`, `Røyksopp`, `feat.`/`ft.`/`with`, `[NO]` chart suffixes, and reissue titles, including known limitations. One Rust test file runs it, checks the SQL artist key against the Rust one, and runs property tests (idempotence; looser levels never split names that stricter levels join). The frontend Wish List check runs the same corpus.

### Changed
- The Wish List, Library and Artist Completion, outside-library Discovery, Discogs, Deemix, and album reviews now use the chart name rules, which also fold Nordic and ligature letters: `Røyksopp`, `Röyksopp`, and `Royksopp` are one artist everywhere, and `Ágætis byrjun` matches `Agaetis byrjun`. Schema 61 rebuilds the stored Wish List and Artist Completion keys once; an entry whose new key is already taken keeps its old key, so nothing is removed.
- Wish List "in library" and outside-library Discovery owned-album checks ignore reissue decorations, so `OK Computer (Remastered)` or `Rumours (Expanded Edition)` in the library owns the plain title. Live, demo, remix, and new-mix versions stay separate.
- Last.fm artist and album keys and biography lookups use one strict key, which also unifies typographic dashes and apostrophes; the Last.fm loose track fallback and album review matching also fold accents and `&`.

### Fixed
- The web Wish List check for similar artists and related albums used `toLocaleLowerCase` and stripped only basic combining accents; it now mirrors the backend loose key exactly.

## [0.176.0] - 2026-10-07

### Added
- Type the events the backend pushes to the UI. 21 events (import, Deemix, cover, MusicBrainz, Music Tool, Activity Center, catalog revision, verification, update, Published Charts, Usenet, and the Soulseek connection, transfer, share, upload, and search events) are declared once in `src-tauri/src/events.rs` with their payload type and their existing wire name, so nothing on the wire changes. tauri-specta exports the payloads and a generated `events.<name>.listen(...)` to `src/bindings.ts`; Rust emits through `Event::emit`, so a wrong payload no longer compiles. One macro generates both the event structs and the registry, so an event cannot be declared without being registered (which would panic when emitted), and a test checks the wire names are unique.
- Regenerate `src/bindings.ts` automatically when `tauri dev` starts (debug builds only). The file is rewritten only when its content changed, so the dev server does not reload for nothing.

### Changed
- All 21 frontend `listen("event-name", ...)` calls use the generated `events` object; the payload types for progress events, the Activity Center jobs, the update checks, and the Soulseek search event are now the generated ones instead of hand copies. `AiSnapshotKind`, `LibraryCompletionArtistChartSource`, and `ExternalDiscoveryPlan` derive from generated types, and update-install phases, job states, and MusicBrainz release decisions are generated enums.
- Split `webPreview.ts` (3,850 lines) into domain modules under `src/backend/preview/` (`discovery`, `statistics`, `musicBrainz`); the preview data is still type-checked against the generated contract, and the file is under the 1,500-line lint limit.

### Fixed
- Keep `use tauri::{AppHandle, Manager}` in `db.rs` available to the test build (a cleanup had left a stray `#[cfg(not(test))]` on it).

## [0.175.1] - 2026-10-07

### Fixed
- Skip the Windows database-sync tests on the main PC. `sync-library-from-main-pc.ps1` deliberately refuses to run on JornComputer (the source of truth), so on that machine all 20 tests failed and `npm run check` could not pass locally. The tests now skip there with an explanatory message and still run on CI and every other PC.

## [0.175.0] - 2026-10-07

### Changed
- Declare an explicit return type on all 208 exported functions in `backend.ts`, taken from the generated command contract. The web-preview branch of each function (the mock data the browser build returns) is now checked against the Rust types at compile time, so a mock can no longer drift from the real response. An ESLint rule (`explicit-module-boundary-types` on `src/backend.ts`) keeps new backend functions from skipping this.
- Replace the remaining 22 casts of command results with one documented `completed()` helper in `src/backend/complete.ts`. Backend calls no longer use `as` casts.

### Fixed
- Make the web-preview Soulseek bootstrap mock include the `diagnostics` and `searchNetwork` fields the real response always has.

## [0.174.0] - 2026-10-07

### Changed
- Replace the hand-written struct types in `src/types.ts` with the types generated from Rust. 271 of its 304 types are now re-exports or thin views of `src/bindings.ts` (the file shrank from about 3,500 to about 1,100 lines), so a Rust struct change reaches the UI without a matching hand edit. Request structs whose serde defaults make fields optional use a small `Complete<T>` helper, types that serialize differently from how they deserialize use their Serialize shape, and the Soulseek types alias the generated connection, search, transfer, share, and upload types.
- Remove 161 of the 177 `as Promise<T>` casts in `backend.ts` (and the ones in `publishedCharts.ts` and `updater.ts`). The 16 that remain convert a generated Serialize shape to its `Complete` view.
- Use the generated Mixtape and Jev types in `mixtape.ts`, with a generated `MixtapeRole` enum for slot roles.
- Handle nullable floats: specta exports Rust `f64` as `number | null` because non-finite floats serialize as `null`, so percentages, scores, and map coordinates now default to `0` (or skip the point) where the UI assumed a number.
- Make the web-preview mocks and tests match the real contract: browse rows, artist summaries, Music Tool issue rows, Soulseek bootstrap data, and AI playlists now include the nullable fields Rust always sends.

## [0.173.0] - 2026-10-07

### Changed
- Generate the string unions that cross the IPC boundary from Rust. 74 enums in `src-tauri/src/wire_enums.rs` describe the allowed values (browse views, Luna targets and lenses, credential sources, Library and Artist Completion statuses, confidence and verification states, Discovery modes and sources, Music Tool severities, settings choices, and more), and 113 `String` fields in the Rust structs point at them with `#[specta(type = ...)]`. The generated `src/bindings.ts` now types those fields as exact unions instead of `string`.
- Replace 31 hand-written unions in `src/types.ts` (for example `BrowseView`, `LibraryCompletionConfidence`, `WishListEntity`, and `DiscoverySourceHealthState`) with re-exports of the generated types, so each set of values is defined once, in Rust.
- Rust behavior is unchanged: the struct fields stay `String`, so request validation and string comparisons work as before. The enums only describe the wire values and are never constructed in Rust.

## [0.172.0] - 2026-10-07

### Changed
- Finish the tauri-specta migration: all 202 Tauri commands are now defined once in `src-tauri/src/bindings.rs`, dispatched by tauri-specta, and exported to `src/bindings.ts`. The legacy `generate_handler!` list and the name-based router are gone, and the untyped `invoke` wrapper is removed from the frontend, so every backend call is typed from the Rust signature.
- Type the eight job-backed commands (portrait sync, Wish List MusicBrainz search and verification, origin-country and artist-info imports, overlay sync, Music Doctor sync, and cover import). A new `JobOutput<T>` wrapper serializes the job's stored JSON exactly as before but exports as the real result type, which avoids exporting `serde_json::Value` (specta rc.25 overflows its stack on it).
- Migrate `acknowledge_catalog_revision`, the last hand-written command.
- Mark `year` on the Wish List MusicBrainz search request `#[serde(default)]`, so the generated type treats it as optional like the callers already do.

## [0.171.0] - 2026-10-07

### Changed
- Migrate the remaining 39 typed commands to generated TypeScript bindings: settings and library status, the performance probe, import runs and the catalog revision, database backups and restore, the TSV import preview, prepare, cancel, apply, and rollback commands, all eight chart importers, the MusicBrainz cache, origin-country, artist-info, discography, release-decision, artist-link, overlay-log, and export commands, saved-discovery delete, Activity Center jobs and controls, and app update install. `backend.ts`, `backend/activity.ts`, and `app/updater.ts` call `commands.*` for them.
- Only the eight job-backed commands that return raw `serde_json::Value` still use `generate_handler!` and hand-written `invoke` calls.
- Jobs types derive `specta::Type`.

## [0.170.0] - 2026-10-07

### Changed
- Migrate 17 browse, saved-view, and Music Tools commands to generated TypeScript bindings: library search, artist and genre lists, artist track highlights, saved searches and saved charts (list, save, delete), search and Music Tool issue exports, and Music Tools (summary, issue list, fix, fix history, undo). `backend.ts` calls `commands.*` for them.

## [0.169.0] - 2026-10-07

### Changed
- Migrate 25 analytics and discovery commands to generated TypeScript bindings: statistics, library updates and update artists, album and track debut timelines, genre and artist timelines, year and genre progress, genre suggestions, Music Map (view, location details, refresh), and Discovery (home, daily edition, source health, anniversaries, chart, deep-cut, completion and recommendation snapshots, mixer and mixer seed options, shelf explorer, chart-match rebuild). `backend.ts` calls `commands.*` for them.
- Mark the optional fields of the seven Discovery request structs `#[serde(default)]`, so the generated types treat them as optional like the callers already do (behavior is unchanged).

## [0.168.2] - 2026-10-07

### Removed
- Remove about 4,300 lines of Soulseek code that became unreachable when the 60 unregistered commands were deleted: the rooms, messages, people, radar, wanted-list, folder-inspection, and share-browsing request paths, their connection commands and match arms, the Patch Bay, source relay, release ordering, and restart-preparation helpers in downloads, the unused protocol frames, the shares cache, and 21 tests that only exercised those features. The 26 registered Soulseek commands, their events, and downloads, uploads, searches, and local shares behave as before.
- Drop the blanket `#![allow(dead_code)]` on the Soulseek module, so the compiler now reports unused Soulseek code again.

## [0.168.1] - 2026-10-06

### Removed
- Remove 60 unreachable Soulseek `#[tauri::command]` functions (rooms, messages, people, radar, wanted lists, folder and share browsing, extra transfer controls, and diagnostics). They were added with the first Soulseek release but never registered with Tauri, and nothing in the frontend, README, or SPEC uses them. The 26 registered commands are unchanged. The backing Soulseek modules keep their `allow(dead_code)`, and the code they orphaned can be removed separately.

## [0.168.0] - 2026-10-06

### Changed
- Migrate the Usenet (8) and Soulseek (26) commands to generated TypeScript bindings. Their commands live in `usenet.rs` and `soulseek/mod.rs`, so the generated command list now accepts `module::command` paths, and `backend.ts` calls `commands.*` for them.
- Only the 26 Soulseek commands that were already registered are exposed. `soulseek/mod.rs` also defines 60 other `#[tauri::command]` functions (rooms, messages, people, and similar) that were never registered with Tauri, so the frontend cannot call them; they stay unregistered rather than becoming new IPC endpoints.
- The Usenet search request marks `year` and `limit` as `#[serde(default)]`, so the generated type treats them as optional like the callers already do (behavior is unchanged).

### Fixed
- Exclude the generated `src/bindings.ts` from ESLint so its size no longer raises a `max-lines` warning.

## [0.167.0] - 2026-10-06

### Changed
- Migrate eight more commands to generated TypeScript bindings: app update status and check, artist biography, album review, Music Doctor status, Jev mixtape scoring, and saved outside-library discoveries (list and save). `app/updater.ts` and `backend.ts` call `commands.*` for them, and the updater test mocks the generated bindings.

## [0.166.0] - 2026-10-06

### Changed
- Migrate the Deemix (7) and Published Charts (7) commands to generated TypeScript bindings: credential status/save/delete/test, album search, download preflight and download, and the published chart catalog, week list, entries, artist and song rankings, song history, and import. `backend.ts` and `backend/publishedCharts.ts` call `commands.*` for them.
- The Deemix album search request marks `year` and `limit` as `#[serde(default)]`, so the generated type treats them as optional like the callers already do (behavior is unchanged).

### Fixed
- Make the frontend test suite pass on a busy machine. The default 5 s test timeout and 1 s `waitFor`/`findBy*` timeout left too little headroom for UI workflow tests that take about 1 s when idle, so different tests failed intermittently while a Rust build or another test run was using the CPU. Tests now allow 20 s, and async queries wait up to 5 s.

## [0.165.1] - 2026-10-06

### Fixed
- Stop the Luna panel tests (natural-language query, music research, current-view question, library analyst) from timing out when the machine is busy. They typed prompts one keystroke at a time, which took 2-3 seconds per test while idle and passed the 5 second limit under CPU load, so the full suite failed intermittently. They now paste the prompt in one step through a shared `enterText` helper.

## [0.165.0] - 2026-10-06

### Changed
- Migrate the Discogs (4), Last.fm (9), and Wish List (5) commands to generated TypeScript bindings: credential status/save/delete/test, artist and album popularity, similarity, constellation branches, related albums, and Wish List list/add/remove/discover/refresh. `backend.ts` calls `commands.*` for them.
- Commands that return an untyped `serde_json::Value` (the job-backed `refresh_lastfm_artist_images`, `search_wish_list_musicbrainz`, and `add_wish_list_musicbrainz_candidate`) stay on `generate_handler!`, because specta rc.25 recurses forever on `Value` while exporting. They can migrate once they return typed results.

## [0.164.0] - 2026-10-06

### Changed
- Migrate the Library Completion and Artist Completion commands (14: album and artist workbenches, verification queue status/start/state/retry, decisions, artist match confirmation, and cover enrichment) to generated TypeScript bindings. `backend.ts` now calls `commands.*` from `src/bindings.ts` for them, and they are dispatched by tauri-specta.
- Public serializable types in the Wish List, Deemix, Discogs, Last.fm, Music Doctor, updater, Published Charts, biography, review, Music Map, and MusicBrainz modules now derive `specta::Type`, ready for their own commands to migrate.
- Library and artist completion request structs use `#[serde(default)]`, so the generated types mark their filter fields optional like the hand-written ones (behavior is unchanged).

## [0.163.0] - 2026-10-06

### Added
- Generate TypeScript bindings from Rust with `specta` and `tauri-specta` (pinned `2.0.0-rc.25`). The Luna/AI, Jev, saved-playlist, and outside-library discovery commands (24 of them) are now annotated with `#[specta::specta]` and exported to `src/bindings.ts`, so their argument and result types come from the Rust structs instead of hand-written mirrors.
- `npm run bindings` regenerates `src/bindings.ts`, and `npm run check:bindings` (part of `npm run check`) fails when the committed file differs from the Rust commands.

### Changed
- Migrated commands are dispatched by tauri-specta while all other commands keep using `tauri::generate_handler!`; a name-based router in `src-tauri/src/bindings.rs` lets the remaining domains migrate one at a time.
- `models.rs`, `ai.rs`, `jev.rs`, and `external_discovery.rs` derive `specta::Type` on their public serializable types.

## [0.162.0] - 2026-10-06

### Changed
- Split the 32,000-line `db.rs` into feature modules under `src-tauri/src/db/` (charts, statistics, discovery, search, Music Tools, playlists, exports, provider caches, and more). Existing `db::` paths are re-exported, so command call sites are unchanged, and the database tests now live beside the code they cover.
- Replace the branching schema upgrade code with one ordered migration list. Each step runs once in its own transaction, the runner owns `PRAGMA user_version`, and a database whose recorded version is not backed by its tables replays only the missing steps.

### Fixed
- Upgrading a schema 43 database no longer skips the schema 45-57 steps, which the old branching code could do when it jumped straight to schema 59.

## [0.161.1] - 2026-10-06

### Fixed
- Keep the large-playlist test within CI time limits now that playlists render in full, so the release build can publish.

## [0.161.0] - 2026-10-06

### Changed
- Show every row without an inner vertical scroll area in Search results, Chart results, the selected Playlist, and both Updates lists, including 200-row pages. Artist tables keep their scrolling.

### Fixed
- Make the Completion candidate list fill its panel to the bottom instead of stopping at a fixed height; it still scrolls internally.

## [0.160.0] - 2026-10-06

### Added
- Add recoverable error boundaries for every workspace, its details, and Luna. Reload a failed view without losing workspace state or stopping background jobs; copy versioned error and component-stack details, with selectable fallback and bounded session diagnostics.
- Add typed reducer/context stores for workspace state, stable functional-update setters, and an ESLint file-size warning included in the check workflow.

### Changed
- Replace the oversized `App.tsx` with a small entry point, app shell, workspace routing, domain workflow hooks, and co-located views, inspectors, and panels. Keep catalog refresh, settings write ordering, navigation launches, import review/apply, and request cancellation coordinated.
- Separate Settings into focused panels and move catalog criteria, tables, charts, statistics, discovery plots, and MusicBrainz panels into their owning modules.
- Replace the monolithic stylesheet with a manifest, co-located feature styles, shared primitives, and reusable palette, spacing, radius, and recovery-theme tokens while retaining existing responsive and theme rules.

## [0.159.0] - 2026-10-06

### Removed
- Remove Plex settings, token commands, connection tests, playlist sync controls and badges, startup scheduling, and the Plex client. Music Library no longer connects to Plex.

### Changed
- Keep local Smart playlists with saved filters, manual and import-triggered refresh, matching counts, refresh timestamps, and rule evaluation errors. Schema 60 preserves saved playlist contents and Smart rules while retiring Plex mappings, cache, and schedules. Existing Plex server data, playlists, profiles, and stored credentials are untouched.

## [0.158.1] - 2026-10-06

### Fixed
- Reserve toolbar space for the Activity Center alongside Luna and the details toggle, preventing overlap with workspace buttons when the sidebar is hidden. Align controls at desktop and narrow widths, wrap crowded toolbars, and keep the narrow Timelines tabs below the Activity button.
- Follow the saved light/dark appearance in the Activity Center, including drawer and card surfaces, text, filters, progress, and error messages.

## [0.158.0] - 2026-10-06

### Added
- Add a global Activity Center beside Luna with active-job badge, progress/ETA, needs-attention and finished filters, error details, and capability-aware pause/resume/retry/cancel controls. Keep job status visible across workspace navigation with keyboard focus restoration.
- Add a persistent app-owned `jobs.sqlite3` registry and two-worker Rust pool with registered handlers, one active job per kind, private saved requests/results, streamed snapshots, and restart recovery. Cover Library/Artist Completion verification, Wish List MusicBrainz work, metadata and cover imports, Last.fm portraits, Music Doctor and overlay sync; Plex remains on its existing path.

### Changed
- Run manual and scheduled Doctor/overlay work through the same job pool. Reuse verification item checkpoints, recover interrupted checks, retain paused/cancelled state across restart, and require explicit review/retry for interrupted work without checkpoints.
- Deliver Activity controls back to the original verification workspace and preserve successful checks on retry. Cancel supported imports at item boundaries; allow queued cancellation for every kind while transactional operations finish safely.

### Fixed
- Show partial import failures as needs-attention jobs, prevent stale command snapshots from replacing newer progress events, and stop workers from claiming a later verification batch.
- Guard catalog restore/rollback against active jobs and invalidate waiting requests after replacement so old work cannot mutate a restored catalog.

## [0.157.8] - 2026-10-06

### Changed
- Virtualize Library Completion album and artist queues, Playlist Builder track reviews, Updates activity/artist lists, and all shared resizable tables with TanStack React Virtual 3.14.13. Lists above 40 items mount the viewport and a small overscan buffer; dynamically measured heights support wrapped text and column resizing.
- Render shared table rows on demand, keep sticky headers and saved widths, and replace playlist review's 500-track reveal batches with continuous scrolling over the complete draft. Selection, verification, exports, playlist saves, and track edits still use all loaded items.
- Memoize Workbench candidate rows and preserve unchanged candidate objects when verification progress arrives, avoiding repeated updates to unrelated rows.

### Fixed
- Keep focused rows mounted and make Tab/Shift+Tab traverse virtual boundaries. Reveal verified selections by their data identity even when the row has never mounted, reset filtered views to a reachable row, and retain the artist queue position during verification refreshes.
- Schedule virtual-list resize measurements after the current observer delivery so wrapped rows can reflow without recursive ResizeObserver notifications.

## [0.157.7] - 2026-10-04

### Changed
- Initialize SQLite migrations once per catalog lifecycle in the desktop app and Aurora bridge. Reuse up to four read-only connections and one cached writer with 32 MiB page caches and 256 MiB memory-mapped reads; allow temporary writer handles for overlapping mixed workflows so network/file work does not monopolize the writer.
- Drain catalog connections before restore/rollback, reset failed transactions, temporary tables and attached provider databases between commands, and run bounded SQLite optimization before the exit WAL checkpoint.

### Fixed
- Move the UK-to-GB origin-country repair into schema 59, eliminating repeated migration transactions and country-table scans on current catalogs.
- Release MusicBrainz writer leases before overlay sync and retain separate readers for browsing, revision checks, statistics, and provider caches during writes.

## [0.157.6] - 2026-10-04

### Changed
- Deliver album covers, Last.fm portraits, and Library Completion artwork through an asynchronous local cover protocol instead of full-size base64 IPC payloads. Reuse a read-only catalog connection without per-image migrations.
- Cache aspect-preserving WebP thumbnails at 96, 300, and 600 pixels, prewarm them after committed imports/downloads, and load images lazily with asynchronous decoding. Source-versioned URLs support immutable browser caching; obsolete thumbnail revisions are removed.

### Fixed
- Refresh mounted and previously failed artwork after imports, external catalog refreshes, database restores, portrait sync, and cover enrichment. Keep the 300-pixel hover preview and existing missing-art fallbacks, including Mac archive-root resolution.
- Coordinate thumbnail snapshots with archive/cache writes and close source files before decoding, allowing immediate cover replacements while background prewarming runs on Windows.

## [0.157.5] - 2026-10-04

### Fixed
- Keep MusicBrainz overlay auto-sync on its saved schedule when switching artists or editing an unsaved path. Automatic sync uses only the saved database path and cannot overlap a manual sync.
- Retain catalog refresh notifications until the visible UI successfully acknowledges them, including a follow-up refresh for transient query failures and catch-up after returning to the window.

### Changed
- Run Music Doctor checks, MusicBrainz overlay auto-sync, startup/recurring update checks, and catalog revision detection in Rust while the desktop process is open. Saved scheduling changes apply without restarting unrelated jobs; minimized or hidden webviews no longer control the timers.
- Push completion and progress events to the UI for background sync, updates, and Library/Artist Completion verification queues, replacing the frontend's recurring polling. Manual update checks and installation share the update discovered by the Rust scheduler.

## [0.157.4] - 2026-10-04

### Fixed
- Route every MusicBrainz lookup through one shared HTTP client and rate gate, preventing simultaneous artist refreshes, Wish List, Discovery, biography, and album-review requests from exceeding the app's request budget.
- Retry provider reads on HTTP 429/503 with bounded exponential backoff and jitter, honor `Retry-After`, and share host cooldowns and a circuit breaker so outages do not stall each queued lookup.

### Changed
- Reuse one provider connection pool and a release-versioned User-Agent with the project contact URL. Centralize host pacing, including Discogs quota headers, while retaining private Deezer session/download agents and avoiding automatic replay of paid or state-changing requests.

## [0.157.3] - 2026-09-30

### Fixed
- Prevent read-to-write snapshot lock failures during Aurora intake quality caching and use the file-path index instead of repeated full-catalog scans.
- Retry post-import quality and cover writes up to four times only for typed SQLite busy/locked errors, retain durable work across failures/restarts, and resume it during later previews or committed replay without another transfer/import/backup.
- Repair already committed batches through repairBatch, verify destinations are unchanged, import covers for replacement albums too, prefer current embedded artwork over stale archive files, and atomically publish extracted images.
- Report missing covers and unfinished post-import work honestly. Pin the existing Music Library Rust toolchain to 1.98.1 in local and CI/release verification.

## [0.157.2] - 2026-09-30

### Fixed
- Published Charts no longer requests a song ranking before the chart's years are selected. The placeholder request could fail and replaced the ranking rows moments later, so a song selected during that window lost its history panel; this also made the song history test flaky on release runners.

## [0.157.1] - 2026-09-30

### Fixed
- Match chart songs to library tracks credited to a collaboration: when no full-credit, title-alias, or parenthetical match exists, a song matches when the chart's lead artist is one of the library track's main performers. For example, Official UK Singles' `JOHN LENNON – WOMAN` now matches a library track by `John Lennon & Yoko Ono`, and `DAVE STEWART WITH BARBARA GASKIN` matches `Dave Stewart & Barbara Gaskin`.
- Main performers are joined by "&", "and", "/", "+", or commas. Guests after "feat."/"featuring"/"ft.", "with", "vs", "x", or in parentheses are ignored, because remakes often feature the original artist (`N-Trance feat. Rod Stewart`). A library artist who is only a co-credit on the chart does not match (`Kygo & Tina Turner` is not Tina Turner's original), and performer matches to different titles stay unresolved.
- Apply this to singles reconciliation for every chart source and to Chart Busters' published histories.

## [0.157.0] - 2026-09-29

### Changed
- Group Published Charts song rankings, artist rankings, and song histories by a shared artist/title identity that ignores capitalization, punctuation, accents, "&" versus "and" (and "/" or "+" joins), and a leading "The". The most printed spelling is shown, with the other printed spellings listed under the song and in its history.
- Store the identity keys with the weekly archive. Existing archives are keyed automatically the next time Published Charts or Chart Busters prepares the bundled data; printed artist and title text is unchanged.
- Move the chart text normalization used for chart matching and MusicBrainz lookups into one `chart_identity` module shared with Aurora, replacing three duplicate copies. Matching behavior is unchanged.

## [0.156.5] - 2026-09-28

### Fixed
- Match chart songs by full title first, then try a balanced-parentheses fallback with the same artist. Preserve printed titles, prefer exact titles, and leave ambiguous version matches unresolved.
- Use the same matching path for all singles imports, catalog reconciliation, the chart-match rebuild action, and published artist histories.

## [0.156.4] - 2026-09-27

### Fixed
- Synchronize the SQLite lock-recovery regression with the actual retry boundary rather than a timed progress-file poll, so macOS and Windows verify the same real lock recovery deterministically.

## [0.156.3] - 2026-09-27

### Fixed
- Retry transient SQLite contention during Aurora batch previews with fresh connections and rebuilt plans. Preserve staged-import cleanup and transfer/review safeguards, and report persistent contention as databaseBusy instead of validationFailed.

## [0.156.2] - 2026-09-27

### Fixed
- Correct the 0.156.1 release heading and validate release-note extraction during the version check, before platform builds.

## [0.156.1] - 2026-09-27

### Fixed
- Aurora intake now discovers albums inside nested artist/category folders while preserving multi-disc album roots and rejecting mixed album tags.

## [0.156.0] - 2026-09-26

### Added

- Artist Chart Busters includes matched local songs from every US Published Charts series, alongside the existing UK and Norwegian charts. Prepare the bundled archive automatically when opening the tab, and use indexed artist lookups with the established singles matching aliases.

### Changed

- Organize Chart Busters into named chart sections with country badges, song counts, US/UK/NO filters, and chart-specific date, peak, weeks, and title sorting. Keep annual Billboard rankings separate from weekly peaks and label archived US dates as first/last seen.
- Count distinct archived weeks across duplicate rows and books without inflating a song's chart run.

## [0.155.1] - 2026-09-26

### Fixed

- Aurora can now synchronize a consistent Album Artist edit across a complete album with a stable catalog identity. The guarded transaction updates album and track metadata plus both search indexes, preserves the track Artist, and leaves MP3 bytes unchanged. Partial, mixed, missing-file, and unstable-identity edits remain guarded. With Aurora 0.28.1 or newer, reopen the affected album’s Tags to retry a previously blocked edit.

## [0.155.0] - 2026-09-26

### Added

- Reproducible annual US singles ranking generator using the Published Charts weekly archive for 1940–2025, with historical predecessor transitions, verified backups, rollback on replacement failure, and preservation of pre-1940 and incomplete-source 1953 rankings.

### Changed

- Calculate annual song ranks by weeks at number one, weeks charted, then peak position, retaining printed song identities and unambiguous legacy album hints. Record archive coverage and keep plausible printed entry dates separate from first observed weeks.

### Fixed

- Match Billboard singles with LP, LP Version, Album Version, and Album Walk suffixes to library titles without them; recognize Jade [USA] and A Whole New World (Aladdin's Theme). Keep aliases during library reconciliation without broadly removing meaningful subtitles, live versions, or remixes.

## [0.154.0] - 2026-09-26

### Changed

- Revamp Published Charts around individual Artist – Song entries instead of combined artist rankings, with peak, weeks at number one, chart weeks, and first/last dates in the selected range.
- Add selectable full-archive song history with first appearance and entry position, peak date, last appearance, and weekly positions with printed entry dates and statuses. Clearly distinguish archive coverage from a confirmed original debut.
- Keep original weekly positions and source details available for exact-week selections.

## [0.153.0] - 2026-09-26

### Added

- Ship the complete US Published Charts inventory and 86 compressed weekly books as verified desktop resources.

### Changed

- Show bundled chart choices immediately and prepare the local searchable chart data automatically on first use or when the bundled data changes. Completed years are reused if preparation is interrupted. Remove the Charts folder and reimport controls from Published Charts.

### Fixed

- Resolve Published Charts from installed app resources instead of a development machine path that does not exist after a GitHub release build.

## [0.152.2] - 2026-09-26

### Fixed

- Make the Windows disposable SMB credential integration test retain the native `cmdkey` process handle, avoiding a `Start-Process -Wait -PassThru` race when the synthetic test process exits immediately on CI.

## [0.152.1] - 2026-09-25

### Changed

- Populate the Published Charts series picker directly from the US `chart_inventory.csv` before import and automatically import local weekly rows when the source is available. Remove the folder Browse button.
- Replace single-year browsing as the primary view with from/to year and week controls. Rank every published artist credit in the selected chart range by distinct number-one weeks, then chart weeks, appearances, and name; retain printed song positions and source details for exact-week selections.

## [0.152.0] - 2026-09-25

### Added

- Add a Published Charts workspace for browsing weekly US singles chart rankings across the local `Charts` collection, with chart/year/week selection, paged rows, source details, and import progress.
- Add a year-atomic import of `all_charts.csv` files checked against `chart_inventory.csv` and validation summaries. Preserve historical chart names, printed rank ties, and raw source fields without changing existing Billboard year-end rankings or matching library tracks.

## [0.151.2] - 2026-09-25

### Fixed

- Synchronize a complete, consistent album title edit from Aurora into the existing album and track catalog rows and both search indexes. Preserve the album identity and atomically reject partial renames or changed catalog/file identities.

## [0.151.1] - 2026-09-25

### Fixed

- Make the two-sided mixtape editor and previews follow the app theme, including brief and note inputs, side headings, roles, selection/transition locks, progress bars and the selected builder mode. Improve secondary text contrast in both themes.

## [0.151.0] - 2026-09-24

### Added

- **Playlist Builder → Two-sided mixtape**: separate Side A/B briefs and duration limits, opener/builder/breather/closer roles, adjustable atmosphere/role/rating weights, whole-tape artist/album repeat caps, exact selection and transition locks, and constraint-aware swaps from a reviewed candidate pool.
- **Settings → AI → Jev & OpenRouter**: secure OpenRouter key storage, removal and connection testing, with a debug `.env` fallback. Pinned Jev 1.13 uses OpenRouter's typed Decisions API to score reviewed metadata and optional notes; paths and listening history stay local.
- Explicit local-only building and free resequencing from cached scores. Saved mixtapes retain both sides, notes, roles, locks, weights and scores, while preserving the existing Side A → Side B track array for Aurora and Tonehavn. M3U8 and Markdown exports retain the side arrangement.

### Changed

- Mixtapes reject Smart refresh and stale catalog identities/durations when saved. Jev failures retain the existing draft. Thematic fit is presented as model judgment, without claiming audio analysis or beat-matching.

## [0.150.7] - 2026-09-21

### Changed

- Aurora **Remove Album** now uses `D:\MUSIC_NOT_ALBUMS\`, outside `D:\MUSIC`. Reject pending removal plans targeting the old folder and retain verified transfer, collision protection, catalog commit, and recovery behavior.

## [0.150.6] - 2026-09-21

### Fixed

- Checkpoint and truncate SQLite WAL sidecar files on clean application exit and window close in Music Library so the database file is left fully committed without a lingering non-empty WAL. Add `--checkpoint` CLI argument support for headless SQLite WAL truncation.
- Safely checkpoint and truncate clean local SQLite WAL files before replacement in `sync-library-from-main-pc.ps1` using Windows built-in `winsqlite3.dll`, ensuring all pending local transactions are preserved in the dated pre-sync backup and preventing false "pending SQLite journal data" errors when Music Library is closed.
- Add regression tests verifying that local SQLite WAL files are checkpointed, included in the pre-sync backup, and cleanly replaced.

## [0.150.5] - 2026-09-20

### Fixed

- Accept a populated MusicBee `DISPLAY ARTIST` when an MP3 has no standard `TPE1` artist tag, matching Aurora's Artist editor and Inbox readiness. Folder imports, Aurora intake, and existing-folder sync use the same scanner. Preserve standard-artist and album-artist fallbacks, reject tracks with neither artist value, and leave source tags unchanged.
- Add ID3v2.3/v2.4 regression coverage for missing and blank performer tags, artist precedence, album-artist fallback, and missing artists, plus a complete folder-wide Aurora preview/apply test that verifies the catalog credit and unchanged MP3 bytes.

## [0.150.4] - 2026-09-20

### Fixed

- Stabilize the Windows release verification test for independent album-panel loading and stale review cancellation. Explicitly control both review responses and flush deferred React updates before asserting their contents; retain the existing timeouts and verify that a late previous-album response cannot replace the current review.

## [0.150.3] - 2026-09-20

### Fixed

- Retry temporary SQLite lock failures when saving refreshed MusicBrainz artist data, reusing the downloaded response with at most three local save attempts. Open the catalog after fetching, and save artist information, origin country, and discography together so a failed update preserves the previous snapshot.
- Replace the opaque artist-update error with the underlying database error and actionable guidance when the library remains busy. Add regression coverage for competing SQLite writers, bounded retries, permanent failures, and atomic rollback.

## [0.150.2] - 2026-09-19

### Fixed

- Fix three Windows batch-intake regression tests rejecting their own snapshot when the temporary directory uses an 8.3 short-path alias. Resolve the test app-data directory through the production bridge helper for both preview and apply; retain all snapshot-binding, rollback, replacement recovery, and one-backup assertions.

## [0.150.1] - 2026-09-19

### Fixed

- Music Library 0.150.1 adds a combined Aurora intake preview for selected albums and monitored folders across General, Scores, and Synthwave roots. With Aurora 0.26.1 or newer, one batch creates one database recovery backup and one atomic catalog import. A catalog failure rolls back every album and retains the sources; replacement recovery folders and per-destination file verification remain enforced. Completed retries reuse the committed receipt without another backup.

## [0.150.0] - 2026-09-19

### Added
- Smooth selected-album details and independent track, review, popularity, and related-album reveals with React ViewTransition. Existing independent requests and stale-response cancellation remain intact.
- Cross-fade Timeline tabs and discrete selections, chart configurations and completed results, Statistics tabs and selected statistical details. Keep chart inputs, pointer hover, and drag updates immediate.
- Preserve component state, focus, and scroll across content updates, and disable content animations for reduced-motion preferences.
- Cover independent album loading, late-review cancellation, and detail-state preservation with regression tests.

## [0.149.1] - 2026-09-18

### Fixed
- Fix Aurora Inbox `previewBatch` falsely reporting `stalePlan` when rebuilding unchanged albums revives older album ratings from their track records. Preserve the authoritative catalog album rating, including a cleared rating, only when every current track matches the staged file identity and metadata hash and the track counts agree. Persist the resulting rating and score through apply, while retaining normal recalculation for changed/replaced albums and ordinary TSV imports.
- Add regression coverage for cleared and updated ratings through preview and apply, changed metadata, added/removed/replaced tracks, and ordinary import behavior.

## [0.149.0] - 2026-09-17

### Added
- Animate Artist detail tab changes with React 19 `<ViewTransition>`, sliding the panel forward or backward to match the tab order using `addTransitionType`, with a reduced-motion opt-out.
- Render each Artist detail tab inside its own `<Suspense>` boundary with a skeleton fallback, and lazy-load the Overview and Loved Tracks/Chart Busters panels so those tabs load independently.

## [0.148.2] - 2026-09-17

### Fixed
- Prevent Windows CI timeouts in Search and Charts navigation coverage by testing each album, artist, and genre destination independently with scoped queries. Retain the default test timeout and verify returning to the source results.

## [0.148.1] - 2026-09-17

### Changed
- Upgrade React and React DOM from 18.3.1 to 19.3.0 with matching TypeScript types, preparing the frontend for stable React 19.3 APIs such as ViewTransition. Existing navigation and loading flows remain unchanged.

## [0.148.0] - 2026-09-14

### Added
- Draggable column dividers in Search, Charts, Albums, Artists, and Genres tables, including their album/track detail tables. Save widths per table and column on this device, preserve neighboring widths and sorting during resizing, and support horizontal scrolling, double-click reset, keyboard resizing, and drag cancellation.

### Fixed
- Align chart columns with the visible fields instead of reserving unused grid columns, including track charts and optional chart columns.

## [0.147.5] - 2026-09-12

### Changed
- Show Year Ledger unrated bar segments and matching legend/summary markers in red.

## [0.147.4] - 2026-09-12

### Fixed
- Explicitly establish the SMB session using the saved Windows credential before opening the remote database, both on later runs and immediately after saving a password. Distinguish saved credentials from successful network sign-in, and retain file-permission errors after a successful connection without asking for another password.

## [0.147.3] - 2026-09-12

### Fixed
- Correct Windows credential command quoting so the SMB password prompt opens. Verify the intended server/account entry before proceeding instead of treating `cmdkey` exit code zero as proof of success. Cover the native Windows executable with a disposable credential regression and reject missing credentials even after a zero exit code.

## [0.147.2] - 2026-09-12

### Fixed
- Use `MicrosoftAccount\jtillnes@yahoo.com` for main PC SMB sign-in in both Windows launchers. Save the interactively entered password through Windows Credential Manager so later runs and Windows restarts can reuse it without storing passwords in scripts or command-line arguments.

## [0.147.1] - 2026-09-12

### Added
- Double-click `Sync Music Library.cmd` launcher with the main PC source, local destination, and username prefilled, a hidden-password prompt when needed, and a window that stays open to show success or failure.

### Fixed
- Prompt securely through Windows SMB sign-in and retry the database source once when credentials are missing or rejected. Support an alternate username and unattended runs, and distinguish authentication/permission failures, missing paths, conflicting SMB accounts, and databases that are actually in use.

## [0.147.0] - 2026-09-12

### Added
- Windows PowerShell script to pull the main PC's Music Library database over Tailscale/SMB, with configurable paths, copy progress, source/local file locks, pending-journal protection, temporary-file staging, and an atomic replacement that retains the previous local database as a dated backup. Document SMB authentication and add disposable SQLite regression checks.

## [0.146.4] - 2026-09-12

### Fixed
- Use a fixed 0–100% scale for Year Ledger bars, with each segment showing its share of that year’s albums. The green segment now matches Complete %, independent of other years’ album totals; retain album counts in the columns and add percentages to segment tooltips.

## [0.146.3] - 2026-09-12

### Fixed
- Stabilize the Year Ledger navigation regression on Windows CI with focused label queries, controlled genre-response loading checks, and a scoped ten-second integration-test budget. Verify every year from 1955 through 2021 in order, both range bounds, genre requests, and selected-year restoration after browsing.

## [0.146.2] - 2026-09-12

### Fixed
- Stabilize the research-panel conversation test across lazy Markdown loading by checking the current answer node during retries, and paste complete prompts instead of simulating unrelated per-character input. Keep existing assertions and timeouts.

## [0.146.1] - 2026-09-12

### Fixed
- Fix the Year Ledger navigation regression test holding a replaced loading input; scope queries to the active view and dispatch direct interaction events to reduce CI overhead. Preserve the five-second timeout and all range/filter restoration assertions.

## [0.146.0] - 2026-09-12

### Added
- Statistics Rating progress tab with the Year Ledger: combined genre filtering, exact album-year ranges and decade shortcuts, shared-scale progress bars, completion totals, and a selected-year inspector with direct album browsing. Every year in the selected range remains visible, including zero-count years; long ranges scroll without dropping years. Filters and the selected year survive navigation to Search and back.

## [0.145.25] - 2026-09-11

### Fixed
- Synchronize explicitly verified track deletions from Aurora into Music Library, including album metrics, search records, and deletion history. Retain pending work when file or catalog validation fails.

## [0.145.24] - 2026-09-11

### Added

- Report-only filesystem baseline inventory tool: compares catalog paths with all configured roots, exports missing candidates, uncataloged audio, duplicate paths and coverage errors, and stores bounded-memory file evidence without editing the library.

## [0.145.23] - 2026-09-10

### Fixed

- Normalize repeated matching MP3 release years (including year/date pairs) before import, preventing successful syncs from leaving release years blank and Aurora edits permanently pending. Conflicting repeated years remain rejected. Corrected track display credits, including featured artists, synchronize with ratings and search while album identity remains guarded. Regression coverage verifies per-file rating updates preserve missing bonus-track catalog rows.

## [0.145.22] - 2026-09-10

### Fixed

- Normalize Windows and Unix release-note line endings before combining signed platform assets.

## [0.145.21] - 2026-09-10

### Fixed

- Correct the macOS universal-binary verification command so signed and notarized installers can proceed to release publication.

## [0.145.20] - 2026-09-10

### Fixed

- Automatic Aurora album and exact-file sync now imports corrected MP3 titles alongside ratings, refreshes title search results, and preserves file identity and audio-duration guards.

## [0.145.19] - 2026-09-08

### Added

- Universal macOS DMG installers and signed updater archives in each version-bump release, with Apple signing/notarization verification and a combined Windows/Apple Silicon/Intel updater manifest. Publish only after all platform assets pass validation.
- Private interactive helper for configuring Apple signing credentials in GitHub secrets.

### Fixed
- Cross-platform release tests use real macOS temporary paths and native path separators while retaining linked-folder protection.

## [0.145.18] - 2026-09-08

### Fixed

- Read imported Windows artwork names from the configured native AlbumCovers folder on Mac, without rewriting catalog identities.

- Resolve the Aurora companion bridge data directory in macOS Application Support, matching the GUI. Add a macOS bundle override for local app/DMG builds without Windows updater signing.


## [0.145.17] - 2026-09-08

### Fixed

- Delete completed import staging inside the same transaction as the catalog update, so interruptions or later reconciliation failures cannot strand full-library copies. Cleanup failures roll back the import and preserve its resumable preview.
- Reclaim legacy completed staging rows on desktop startup while preserving incomplete sessions and import history. Released pages remain available for reuse without vacuuming the catalog on each startup or Aurora edit.

## [0.145.16] - 2026-09-07

### Fixed

- Aurora existing-album and exact-file tag sync now refreshes changed audio-quality fingerprints inside the same guarded transaction as metadata. Updated fingerprints receive local provenance so later external Music Doctor sync cannot restore stale scan data.
- Repeating sync repairs stale file records even when tags already match and publishes a completed import revision for Tonehavn. MP3 files are inspected, not rewritten. Added regression coverage for album and exact-file repair and idempotent retries.

## [0.145.15] - 2026-09-07

### Fixed
- Synchronize Aurora genre edits together with subsequent ratings and Love changes using the guarded album-sized transaction. Refresh only the affected album and track search entries so genre searches agree with the catalog.
- Treat zero-padded track numbers such as `01` and `1` as equivalent during metadata sync and recognize implicit first-disc tags while preserving the catalog representation and rejecting actual renumbering.
- Verify the audio stream duration when an embedded TLEN value disagrees with the catalog, preserving the catalog duration when the audio confirms it and rejecting genuine duration mismatches.

## [0.145.14] - 2026-09-06

### Fixed
- Remove whole-catalog snapshot preparation and import application from Aurora automatic folder sync. Unsupported or stale album metadata now returns a reviewed-reconciliation error without creating a staged import or recovery backup, allowing waiting foreground requests to proceed.
- Preserve supported album-sized metadata updates and legacy abandoned-session cleanup. Aurora 0.24.35 retains reconciliation failures as blocked edits without repeated per-track fallback attempts; broader reconciliation remains available through the reviewed import flow.

- Advertise boundedExistingFolderSync so Aurora can defer background work safely until the companion update is installed.

## [0.145.13] - 2026-09-06

### Fixed
- Prepare new Aurora album removals from the selected album's rows instead of staging and comparing the complete catalog. Recheck complete selected rows under the write lock while preserving unrelated concurrent catalog edits.
- Preserve the full recovery backup under a verified WAL checkpoint and SQLite write lock, then remove only reviewed raw, track, album, and search rows. Use indexed search-entry lookup with a safe fallback, retain affected chart/history updates, verified file transfer, and recovery journals, and leave unrelated stale chart state unchanged.
- Reject ordinary import application of removal-specific sessions and retain the original guarded apply path for existing previews.
- Detect missing cataloged MP3s before an exact-file sync fallback attempts a whole-library snapshot. Publish separate backup and catalog phases. Defer smart-playlist reevaluation to the existing playlist-load and Plex-sync paths.

## [0.145.12] - 2026-09-06

### Fixed
- Accept MusicBee LOVE RATING values with trailing NUL terminators during album removal, Move to Inbox, and folder scanning. Preserve strict validation of malformed and duplicate values without changing source MP3s.

## [0.145.11] - 2026-09-05

### Changed
- Verified single-album removal and Move to Inbox preserve retained track IDs, ratings, and search rows instead of replacing the entire catalog.
- Skip unrelated chart reconciliation while retaining alternative-release relinking when removed records have chart references.
- Preserve the full recovery backup, stale-plan checks, atomic rollback, verified file transfer, and post-commit source cleanup.

## [0.145.10] - 2026-09-05

### Fixed
- Fix `prefix not found` when removing albums or moving them to Inbox: resolve equivalent ordinary, verbatim, case-varied, and UNC Windows catalog paths while preserving folder spelling and containment checks.

## [0.145.9] - 2026-09-05

### Added
- Aurora `previewRemoveAlbum` bridge operation with a fixed `D:\MUSIC\_NOT\_ALBUMS` destination, verified folder transfer, transactional catalog removal, and recoverable source cleanup.

## [0.145.8] - 2026-09-04

### Added

- Published live Aurora bridge progress for intake scanning, fingerprinting, file/byte transfer, verification, catalog commit, artwork, and final cleanup through a request-scoped progress file that remains compatible with the version-1 protocol.

### Changed

- Reused freed SQLite staging pages after Aurora bridge intake instead of synchronously vacuuming and rewriting the multi-gigabyte catalog after every small batch.
- Replaced immediate duplicate destination SHA-256 passes with exact directory, filename, and size checks while retaining the separate full-hash checks before catalog commit and before source cleanup.
- Synchronized app metadata to `0.145.8`.

## [0.145.7] - 2026-09-02

### Fixed

- Fixed reviewed Aurora replacement batches rolling back after copying because the post-publish import guard compared the new destination against the original release fingerprint. Pre-copy validation still protects the original release, while commit-time validation now checks the unchanged source, published copy, preserved recovery folder, and catalog state.

### Changed

- Synchronized app metadata and provider user agents to `0.145.7`.

## [0.145.6] - 2026-08-31

### Fixed

- Enabled unlinking an unverified, cache-derived MusicBrainz artist match and persisted that decision so the same incorrect cache MBID does not immediately reappear. A replacement MBID can then be saved normally.

### Changed

- Synchronized app metadata and provider user agents to `0.145.6`.

## [0.145.5] - 2026-08-30

### Fixed

- Aurora intake quality validation now treats ordinary and Windows verbatim forms of the same destination root as equivalent. Published MP3s remain inside the reviewed category root instead of being rolled back with a false `prefix not found` transfer failure.

### Changed

- Synchronized app metadata and provider user agents to `0.145.5`.

## [0.145.4] - 2026-08-29

### Added

- Aurora intake now validates each published MP3 before catalog commit and stores its format, size, bitrate, duration, and scan outcome in the existing Music Doctor quality tables after commit.

### Changed

- Aurora-owned quality rows use the existing `sync_run_id = 0` provenance marker, contribute to album aggregates immediately, and remain available without another Music Doctor run. A legacy Music Doctor sync still replaces exact matching rows and preserves newer Aurora-only tracks.
- Synchronized app metadata and provider user agents to `0.145.4`.

## [0.145.3] - 2026-08-28

### Fixed

- Scoped **Ask this chart** overviews, groups, lists, and the reported match count to the chart's displayed ranked rows instead of every filtered library match. Explicit top/first-N questions can narrow that cohort further without widening the active chart.

### Changed

- Synchronized app metadata and provider user agents to `0.145.3`.

## [0.145.2] - 2026-08-28

### Fixed

- Serialized Rust tests in the release gate so integration tests sharing the process-wide import workflow guard cannot race and fail with `Another library import workflow is already running`.

### Changed

- Synchronized app metadata and provider user agents to `0.145.2`.

## [0.145.1] - 2026-08-28

### Fixed

- Matched move-back catalog folders against both the validated requested path and its canonical Windows path. This keeps ordinary `C:\...` catalog paths equivalent to `\\?\C:\...` paths produced by Windows runners and services.

### Changed

- Synchronized app metadata and provider user agents to `0.145.1`.

## [0.145.0] - 2026-08-28

### Added

- Added reviewed Aurora replacement plans for a same-named existing release. Album artist, album, and year must match; the existing album identity is preserved, rated/loved comparison counts are returned, and the verified original folder is retained as a hidden recovery copy after commit.
- Added `previewMoveToInbox`, which resolves one catalog album by stable album ID, copies it to a configured Aurora Inbox destination, verifies every byte, removes it through the normal snapshot importer, and deletes the library source only after the catalog commit succeeds.

### Changed

- Generalized the durable Aurora batch snapshot and transfer plan from add-only intake to explicit add, replace, and remove actions with destination fingerprints and crash compensation.
- Synchronized app metadata and provider user agents to `0.145.0`.

## [0.144.8] - 2026-08-27

### Fixed

- Treated a blank catalog disc number and a zero-valued MP3 disc tag as equivalent during targeted `syncExistingFolders` updates. Legacy `disc=0/0` albums now keep rating and Love edits on the one-track transaction instead of falling back to a full-catalog preview.
- Included exact added/removed track and album counts when a metadata-only safety preview is rejected.

### Changed

- Synchronized app metadata and provider user agents to `0.144.8`.

## [0.144.7] - 2026-08-27

### Fixed

- Normalized ordinary and Windows verbatim drive prefixes when selecting a configured library boundary for `syncExistingFolders`. Canonical service paths such as `\\?\D:\MUSIC\...` now match the configured `D:\MUSIC` destination instead of being rejected as a different volume.

### Changed

- Synchronized app metadata and provider user agents to `0.144.7`.

## [0.144.6] - 2026-08-27

### Fixed

- Allowed `syncExistingFolders` to run under the Tonehavn Windows service without requiring a separate enumeration of the configured parent library root. The exact album folder and changed MP3 remain canonicalized, link-checked, type-checked, and constrained to the configured destination before any catalog update.

### Changed

- Added the `serviceExistingFolderSync` bridge capability so service callers can require this boundary behavior before editing an MP3.
- Synchronized app metadata and provider user agents to `0.144.6`.

## [0.144.5] - 2026-08-25

### Added

- Successful Aurora album intake now runs the existing cover-archive/embedded-art workflow for only the newly added albums. Embedded front covers are written to the configured `AlbumCovers` folder and linked immediately, eliminating the separate manual full-library Cover add step.

### Changed

- Synchronized app metadata and provider user agents to `0.144.5`.

## [0.144.4] - 2026-08-25

### Fixed

- Aurora add-only snapshots now preserve the catalog's authoritative album rating when historical track rows contain inconsistent Album Rating values. Existing albums no longer appear as unrelated changes merely because the complete snapshot traverses their tracks in a different order.

### Changed

- Synchronized app metadata and provider user agents to `0.144.4`.

## [0.144.3] - 2026-08-24

### Fixed

- Preserved legacy embedded NUL bytes when existing catalog rows are written into generated album snapshots, preventing Aurora add-only previews from reporting unrelated changed tracks.
- Confirmed that Release Year remains optional for new album intake while keeping the strict zero-unrelated-change safety guard.

### Changed

- Synchronized app metadata and provider user agents to `0.144.3`.

## [0.144.2] - 2026-08-24

### Fixed

- Preserved verified legacy `Default`-owned POPM whole-star ratings during folder imports and Aurora fallback scans instead of interpreting those intact ratings as unrated tracks.
- Made explicit MusicBee-owned POPM ratings take precedence while retaining fail-closed handling for duplicate or unsupported rating frames.

### Changed

- Added the `defaultPopmRatingFallback` Aurora bridge capability so Aurora can refuse unsafe older helpers before synchronizing edited albums.
- Synchronized app metadata and provider user agents to `0.144.2`.

## [0.144.1] - 2026-08-24
### Fixed
- Repaired canonical MusicBee half-star ratings that older catalogs retained only in `rating_raw`, including the affected album aggregates, before Aurora existing-folder sync compares a scoped edit.
- Existing-folder no-op, rejected, failed, and abandoned previews now checkpoint discarded staging pages so a multi-gigabyte WAL is not retained after cleanup.
- Exact deprecated Aurora pre-import backups are pruned down to the newest safety copy without touching ordinary Music Library backups.
- A running Music Library window now detects completed imports from Aurora once per second while visible and immediately on focus, then invalidates Albums, Updates, and the active catalog-backed view; the Albums refresh button now reloads album rows and selected tracks as well as summary data.
- Catalog revision tokens now detect imports that complete out of ID order, startup performs a consistency refresh, and automatic invalidation retries prevent a transient read from permanently hiding an Aurora commit.
- Exact-file Aurora receipts scan only the edited MP3 for ordinary supported tag changes; absent, ambiguous, stale, or unsupported targets retain the complete-folder safety path.
- Scoped metadata commits no longer wait for an irrelevant wish-list reconciliation or eager rebuild of every smart playlist; smart playlists already evaluate against current catalog rows when opened, refreshed, or synchronized to Plex.

### Changed
- Rating, Love/Ban, and Release Year edits with an unchanged album identity now use a guarded in-place transaction that preserves catalog IDs, stored durations, and chart metadata while still writing import history, Updates activity, rating events, and the global rating snapshot. One-second scanner/catalog duration rounding is accepted without rewriting catalog time. Other edits retain the safe full-catalog fallback and its normal rollback backup.
- Full-catalog Aurora existing-folder apply now creates only the normal rollback backup immediately before the atomic import instead of creating a second redundant whole-database copy during preview.
- Advanced the SQLite schema to version 57 and synchronized app metadata and provider user agents to `0.144.1`.

## [0.144.0] - 2026-08-24
### Added
- Added the Aurora `syncExistingFolders` bridge operation for synchronizing up to 32 already-cataloged album folders after verified MP3 tag edits, with one protected whole-request rollback baseline and per-folder import receipts.

### Changed
- Existing-folder bridge synchronization reuses the guarded folder scanner and atomic import path, requires a zero add/remove delta, preserves the complete track and album identity sets, and supports safe no-op or ambiguous-commit retries.
- Synchronized app metadata and provider user agents to `0.144.0`.

### Fixed
- The folder scanner now ignores only exact regular, non-linked Aurora transaction backups named `.<MP3 filename>.aurora-<positive operation id>.original.backup`; ordinary backup files and near-miss names remain rejected.

## [0.143.1] - 2026-08-24
### Fixed
- Canonicalized the two folder-sync catalog fixtures before storing their paths, preventing GitHub's Windows short temp-path alias from producing false snapshot and non-MP3 safety-test failures.

### Changed
- Synchronized app metadata and provider user agents to `0.143.1`.

## [0.143.0] - 2026-08-24
### Added
- Added the versioned Aurora album-intake bridge, invoked as `music-library.exe --aurora-bridge <request.json> <response.json>`, with JSON `capabilities`, `previewBatch`, and `applyBatch` operations.
- Added one-album and immediate-child batch intake for General music (`D:\MUSIC`), Movie / TV / game music (`G:\_BACKUP\SCORES`), and Synthwave (`H:\Synthwave`). Album folder names, nested disc paths, sidecars, tags, ratings, genres, and every source byte remain unchanged.
- Added cross-volume copy-and-verify transfer, hidden owned staging folders, full-file SHA-256 verification, one whole-catalog staged delta, the existing SQLite rollback backup, and quarantine-first source cleanup after the catalog commit.

### Changed
- Aurora intake is strictly add-only and preview-required. Plans bind the exact source inventory, destination mappings, generated snapshot, import session, and active-catalog fingerprint; stale, mixed, linked/reparse, overlapping, occupied, case-colliding, unsupported, or changed inputs fail closed.
- Bridge preview/apply workflows are serialized across processes, write responses and recovery journals atomically, retain durable completed receipts, recover abandoned bridge-only previews without touching legacy imports, and preserve both source and verified destination whenever commit or cleanup state is uncertain.
- Synchronized app metadata and provider user agents to `0.143.0`.

## [0.142.0] - 2026-08-23
### Added
- Added safe synchronization of one complete, already-tagged MP3 album folder without MusicBee. The app reads ID3 album, artist, display-artist, title, track/disc, genre, publisher, year, release-year, Love/Ban, MusicBee POPM half-star rating, and duration fields.
- Added a native album-folder picker and kept MusicBee TSV as the legacy fallback in the same reviewed import workflow.

### Changed
- Folder sync builds a compatibility snapshot from the active normalized catalog outside the selected folder plus the freshly scanned folder, preserving app-owned metadata repairs before using the existing delta review, suspicious-removal warnings, rollback backup, and atomic apply.
- Album-folder ID3 bytes, exact path spelling, and the active catalog are fingerprinted before staging and apply. The atomic apply then rechecks the folder and rejects any catalog commit that raced with preflight, without hashing the million-track catalog while holding SQLite's writer lock. Stale previews, linked path ancestors, mixed albums, and unrecognized non-MP3 files are rejected before replacement.
- Existing album identities are preserved, partial album ratings use MusicBee's floor-average behavior, half-star ratings are first-class in statistics and drilldowns, and activity history records the selected folder instead of an internal generated snapshot.
- Synchronized app metadata and provider user agents to `0.142.0`.

## [0.141.3] - 2026-08-21
### Fixed
- Stopped completed UK-to-GB origin migrations from requesting SQLite write access on every database open, so album-chart imports can start while another app operation holds the writer lock.

### Changed
- Synchronized app metadata and provider user agents to `0.141.3`.

## [0.141.2] - 2026-08-21
### Fixed
- Stopped ordinary database opens from launching the one-time single-chart repair, which could make concurrent startup queries contend for SQLite's write lock and leave the app showing an empty library.

### Changed
- Kept single-chart reconciliation inside the explicit atomic TSV apply, where it runs once without blocking unrelated database reads.
- Synchronized app metadata and provider user agents to `0.141.2`.

## [0.141.1] - 2026-08-20
### Fixed
- Preserved and relinked Billboard, VG-lista, Official UK, Ti i Skuddet, and Norsktoppen single-chart rankings whenever a MusicBee TSV snapshot replaces the track table.
- Added a one-time automatic repair that restores single-chart rankings already erased by an earlier TSV import from the retained chart-entry data.

### Changed
- Synchronized app metadata and provider user agents to `0.141.1`.

## [0.141.0] - 2026-08-20
### Added
- Added a **Does not contain** text-filter operator to Search and Charts, including Display Artist exclusion for track results and albums containing matching artists.

### Changed
- Synchronized app metadata and provider user agents to `0.141.0`.

## [0.140.2] - 2026-08-19
### Fixed
- Canonicalized manually entered `UK` artist origins to ISO `GB`, so the United Kingdom flag renders throughout Artist views and future saves store the supported country code.
- Migrated existing `UK` artist-origin references and map locations to `GB`, removing the legacy `UK` entry from origin-country options.

### Changed
- Synchronized app metadata and provider user agents to `0.140.2`.

## [0.140.1] - 2026-08-17
### Fixed
- Kept the Wish List Deemix queue and its live track progress attached to the app session, so navigating to another workspace and returning no longer hides active, queued, completed, or failed downloads.

### Changed
- Synchronized app metadata and provider user agents to `0.140.1`.

## [0.140.0] - 2026-08-17
### Added
- Replaced the Billboard-only missing-album and missing-single validators with Missing Chart Albums for Billboard, Official UK, and VG Lista plus Missing Chart Singles for those sources, Ti i Skuddet, and Norsktoppen.
- Added source-specific Billboard, Official UK, VG Lista, Ti i Skuddet, and Norsktoppen columns to applicable Music Tools exports, including XLSX.

### Changed
- Missing chart appearances with the same normalized artist/title now merge into one row with a visible per-chart rank/year summary, and empty source tables prepare independently from their configured import folders.
- Synchronized app metadata and provider user agents to `0.140.0`.

## [0.139.2] - 2026-08-17
### Fixed
- Made Wish List artist additions request only MusicBrainz Album release groups, so an unrelated EP lookup failure no longer prevents album-only validation or adding the artist.

### Changed
- Synchronized app metadata and provider user agents to `0.139.2`.

## [0.139.1] - 2026-08-17
### Fixed
- Clarified Deemix unavailable-track failures so they name the qualities checked, state that Deezer supplied no full audio file, and explain why an incomplete album was not downloaded.

### Changed
- Synchronized app metadata and provider user agents to `0.139.1`.

## [0.139.0] - 2026-08-17
### Changed
- Removed the 500-track cap from direct Search playlist creation, saving, export, Smart refresh previews, and local search retrieval while retaining Luna's intentional 500-candidate and 200-selected-track planning bounds.
- Large playlist reviews now reveal tracks in 500-row batches to keep the Playlist Builder responsive without truncating the saved or exported playlist.
- Synchronized app metadata and provider user agents to `0.139.0`.

## [0.138.1] - 2026-08-16
### Fixed
- Made Discovery's artist **Complete the Collection** counts honor the same cached per-release official-status verification as the main Artist discography, excluding unofficial bootlegs unless they are manually included.

### Changed
- Synchronized app metadata and provider user agents to `0.138.1`.

## [0.138.0] - 2026-08-13
### Added
- Added direct Wish List actions to missing Similar Artist and Related Album cards while preserving owned-item navigation and Last.fm links.
- Added exact normalized MusicBrainz enrichment, recommendation provenance, immediate and native duplicate detection, and observable add/remove states.
- Added import reconciliation that completes Last.fm similar-artist wishes when the artist enters the library while preserving general artist discography trackers.

### Changed
- Synchronized app metadata and provider user agents to `0.138.0`.

## [0.137.1] - 2026-08-13
### Fixed
- Made the Discovery Recommendation Mixer inherit the active dark theme across its surface, typography, search and seed controls, dividers, hover states, disabled action, evidence rows, and responsive layout while preserving its light appearance.

### Changed
- Synchronized app metadata and provider user agents to `0.137.1`.

## [0.137.0] - 2026-08-13
### Added
- Added rule-backed Smart playlists that reevaluate saved SQLite filters after imports, on load, before sync, and on demand.
- Added secure Plex settings for server URL, music library, Windows Credential Manager token storage, connection checks, six-hour automatic sync, manual all-playlist sync, and per-playlist sync.
- Added managed Plex audio playlist reconciliation with exact full-path matching, stable add/remove/reorder updates, persistent status, and safe retry behavior for files Plex has not scanned yet.
- Added an indexed read-only local Plex database accelerator with authenticated API fallback, targeted caching, schema version 56, focused Rust/UI coverage, and responsive Smart/Plex controls.

### Changed
- Saved playlists now expose automation state and live desired, matched, and waiting-for-Plex counts.
- Synchronized app metadata and provider user agents to `0.137.0`.

## [0.136.0] - 2026-08-13
### Added
- Added an independent **Recommendation Mixer** below Daily Edition where two to eight local artist or album seeds can be combined with a Familiar-to-Explore ranking control.
- Added explicit per-album evidence, seed attribution, cached-Last.fm/local-match totals, direct Album navigation, mixed-seed search, and responsive keyboard-accessible controls.
- Added deterministic backend and component coverage for balance-sensitive ordering, repeatable output, duplicate and seed-artist exclusion, mixed seed selection, keyboard generation, evidence rendering, and local navigation.

### Changed
- Mixer ranking reads the existing schema-52 Similar Artists and schema-53 Related Albums caches without making provider requests, falls back to canonical genre, matches MBIDs before normalized identities, and applies seed-load and repeated-artist diversity penalties.
- Synchronized app metadata and provider user agents to `0.136.0`.

## [0.135.0] - 2026-08-13
### Added
- Added an optional Artist Overview constellation without replacing the existing Similar Artists shelf, showing up to eight first-hop artists and six on-demand second-hop connections with clear owned-versus-missing states.
- Added native-button keyboard traversal, a fully navigable list fallback, and direct local Artist or Last.fm actions for every visible relationship.
- Added focused coverage for observable expansion, in-session request reuse, stale-cache offline rendering, uncached failures, identity validation, and Last.fm request bounds.

### Changed
- Reused the schema-52 directed relationship cache for constellation branches, serialized expansion, limited each root to three explicit branch requests, rejected non-cached or conflicting first-hop identities, and prevented third-hop expansion.
- Synchronized app metadata and provider user agents to `0.135.0`.

## [0.134.0] - 2026-08-13
### Added
- Added a live **Source health** view to Daily Edition with coverage, freshness, exact last-success timestamps, affected shelves, source details, and concrete sparsity reasons for ratings, album charts, MusicBrainz identities and releases, Last.fm relationships, genres, artist life dates, and cover art.
- Added safe source-specific actions: chart matches can be rebuilt in place, while imports, MusicBrainz, Last.fm, and cover work route to their existing guarded workflows.

### Changed
- Source health remains live while archived Daily Edition snapshots remain immutable; rebuilding today's edition is unavailable from an archived date.
- Synchronized app metadata and provider user agents to `0.134.0`.

## [0.133.1] - 2026-08-13
### Fixed
- Repaired Billboard, Official UK, and VG-lista album links that were cleared when a MusicBee snapshot rebuilt the local albums table, and now reconcile those links atomically after every future library import.
- Added schema version 55 to repair existing chart corpora against the current owned albums and refresh today's saved edition once without rewriting archived dates.
- Replaced the misleading busy cursor on disabled Daily Edition selectors with a normal cursor.

### Changed
- Synchronized app metadata and provider user agents to `0.133.1`.

## [0.133.0] - 2026-08-13
### Added
- Added dated SQLite snapshots for Daily Editions with older/newer navigation, a saved-date picker, a Today return action, restart persistence, and an inclusive rolling 90-day retention policy.

### Changed
- Today's generated shelf selection is now reused until an explicit refresh; archived editions remain immutable and lock live shelf controls and explorers so changed library or chart data cannot reshuffle their evidence.
- Added schema version 54 for snapshot storage, with a migration that starts saving editions on first post-upgrade use without fabricating historical dates.
- Synchronized app metadata and provider user agents to `0.133.0`.

### Fixed
- Fixed **Chart Toppers From…** retaining or randomly choosing a chart source with no owned matches, which could leave the shelf empty and the Year selector unusable.

## [0.132.0] - 2026-08-13
### Added
- Added a paginated **See all** explorer to every Daily Edition shelf, with shelf-specific filters and sorting for anniversaries, life events, charts, Deep Cuts, collection completion, and Played/Loved recommendations.
- Added visible per-result explanation evidence, anniversary selection reasons, direct album/artist/track navigation, stable seeded paging, and search within each shelf explorer.

### Changed
- Preserved the compact Daily Edition shelf layout while replacing the old Completion-only link with one consistent drill-down and restoring the exact originating shelf position and keyboard focus on return.
- Synchronized app metadata and provider user agents to `0.132.0`.

## [0.131.0] - 2026-08-12
### Added
- Added direct Album, Artist, and Genre navigation from the corresponding Search and Charts table cells, with visible link styling, keyboard focus, and descriptive accessible names.

### Changed
- Synchronized app metadata and provider user agents to `0.131.0`.

## [0.130.0] - 2026-08-12
### Added
- Added **Played** and **Loved** modes plus Refresh to the Discovery recommendation shelf, with up to six randomized albums mixed across as many as eight recent-rating or high-score/loved anchors.
- Added explainable cached Last.fm related-album and similar-artist matching with a canonical-genre fallback and visible source-album evidence on every recommendation.

### Fixed
- Stopped recently rated albums, albums with 50% or more tracks rated, and albums by any anchor artist from being recommended; this prevents nearly completed releases and same-artist floods from returning in **Because You Played**.
- Ignored rating-removal events when choosing recent listening anchors, so the shelf follows affirmative rating activity instead of treating deleted ratings as plays.

### Changed
- Replaced the single-album recommendation anchor with a mixed multi-album snapshot and synchronized app metadata and provider user agents to `0.130.0`.

## [0.129.0] - 2026-08-12
### Added
- Added API-derived Last.fm Related Albums to Album pages using shared album tags plus similar-artist evidence, with separate **In your library** and **Explore** groups, local navigation, provider links, explicit refresh, and responsive layouts.
- Added SQLite schema version 53 for cached related-album snapshots and MusicBrainz-MBID-first local matching with normalized artist-and-title fallback and stale-result recovery.

### Changed
- Synchronized app metadata and provider user agents to `0.129.0`.

## [0.128.0] - 2026-08-12
### Added
- Added a Last.fm Similar Artists shelf to Artist Overview with relationship scores, separate **In your library** and **Explore** groups, local Artist navigation, provider links, and responsive light/dark layouts.
- Added SQLite schema version 52 for cached directed artist relationships, with MusicBrainz-MBID-first local matching, normalized-name fallback, provider cache handling, and stale-result fallback.

### Changed
- Documented rating events as listening evidence for future Discovery recommendations: rating a track means it was played, so conventional play counts are not required.
- Synchronized app metadata and provider user agents to `0.128.0`.

## [0.127.0] - 2026-08-12
### Added
- Added Artists and Albums modes to **Complete the Collection**, with five randomized suggestions, Refresh, and exact year, decade, and genre filters.
- Added album-completion suggestions for owned albums that still contain unrated tracks, including progress, tracks remaining, and direct album navigation.

### Fixed
- Fixed the artist-completion shelf incorrectly appearing empty after a successful MusicBrainz sync by removing the premature 36-artist limit and checking every well-represented artist across all app-owned MBID sources and cached official album groups.

### Changed
- Artist completion filters now apply the selected period to missing official album release years and the genre to the artist's owned catalog footprint.
- Renamed the shelf and contents-rail entry from **Complete the Artist** to **Complete the Collection**.
- Synchronized app metadata and provider user agents to `0.127.0`.

## [0.126.0] - 2026-08-12
### Added
- Added Deep Cuts period and genre filters with exact year, decade, and canonical genre choices, plus a Refresh action that preserves the active filters.

### Changed
- Deep Cuts now randomizes whenever Discovery opens or refreshes and shows at most one unrated, unloved, non-single track per highly rated album, preventing one release from taking over the shelf.
- Deep Cut rows now explain their release year and genre, and the shelf reports both the randomized four-track display and the full matching album pool.
- Synchronized app metadata and provider user agents to `0.126.0`.

## [0.125.1] - 2026-08-12
### Fixed
- Made the Discovery memorial-date regression test follow the runner's active locale instead of assuming day-first formatting, restoring Windows release builds.
- Gave the full two-turn natural-language interaction test enough time under parallel release-suite load, preventing an unrelated intermittent timeout.

## [0.125.0] - 2026-08-12
### Added
- Added interactive source, year, and week selectors to **Chart Toppers From…**, plus a Random action that chooses a populated snapshot from the owned catalog.
- Added exact album-chart snapshot queries for Billboard year-end, Official UK weekly, and VG-lista weekly imports, including source-specific available years and weeks.

### Fixed
- Removed singles from the album chart shelf and stopped matching one week number across unrelated years, so every displayed rank now belongs to the visible source and period.
- Labeled Billboard accurately as a year-end chart without a fabricated weekly selector.

### Changed
- Synchronized app metadata and provider user agents to `0.125.0`.

## [0.124.1] - 2026-08-12
### Fixed
- Fixed anniversary autoplay remaining paused after a thumbnail click or milestone selection; each interaction now starts a fresh ten-second cycle and keeps the cover, story copy, active thumbnail, and progress indicator synchronized.
- Paused the anniversary timer only while replacement milestone data is loading, then restarted it for the new era.

### Changed
- Synchronized app metadata and provider user agents to `0.124.1`.

## [0.124.0] - 2026-08-12
### Added
- Added separate **Birthdays** and **Memorials** tabs to the Daily Edition Today panel, each showing up to five locally represented artists whose MusicBrainz birth or death date matches today.
- Added functional contents-rail navigation that smoothly scrolls, moves keyboard focus, updates the active marker, and briefly flashes the selected story shelf.

### Changed
- Removed the inert **View all birthdays & memorials** link and compacted the life-event rows to fit five artists without hiding the surrounding edition.
- Synchronized app metadata and provider user agents to `0.124.0`.

## [0.123.0] - 2026-08-12
### Added
- Added an anniversary carousel with up to five owned albums, automatic ten-second rotation, direct artwork thumbnails, hover/focus pause behavior, and reduced-motion support.
- Added a 10-to-100-year anniversary selector backed by a focused local query, so changing the milestone replaces only the anniversary stories.
- Added explainable anniversary selection evidence from imported Billboard, Official UK, and VG-lista album matches.

### Changed
- Anniversary albums now rank by best imported album-chart position, then number of matched chart sources; local Album Score and loved tracks break ties and fill any remaining carousel slots.
- Removed the inert additional-anniversary count and synchronized app metadata and provider user agents to `0.123.0`.

## [0.122.0] - 2026-08-12
### Added
- Added the editorial **Your Daily Edition** Discovery front page with owned-album 50-year anniversaries, exact MusicBrainz artist birthdays and memorials, locally matched weekly chart stories, deep cuts, artist collection gaps, and rating-anchored recommendations.
- Added explicit per-story evidence, responsive editorial shelves, direct album/track/artist/Completion navigation, web-preview story fixtures, and focused frontend and SQLite coverage.

### Changed
- Discovery now treats recent rating activity and loved tracks as listening evidence without requiring play counts; the previous dashboard and outside-library workflow remain available under **More discovery tools**.
- Removed the redundant Discovery details sidebar because the edition includes its own story index.
- Synchronized app metadata and provider user agents to `0.122.0`.

## [0.121.0] - 2026-08-11
### Added
- Added **Owned MusicBrainz special releases** to Tools for positively matched local `Album + Compilation`, `Album + Compilation + Live`, `Album + Interview`, `Album + Live`, `EP`, `EP + Compilation`, `EP + Compilation + Live`, and `EP + Live` release groups that are absent from the pure Album list.
- Added a contextual **MusicBrainz type** result/export column with combined type labels when one local title matches multiple selected release-group categories.

### Changed
- MusicBrainz collection preparation now retains selected primary and secondary release-group types, keeps pure-album comparisons isolated, and prefers refreshed data independently for Album and EP so cached EPs remain available for older overlays.
- Selected-artist MusicBrainz refreshes now fetch both Album and EP release groups.
- Synchronized app metadata and provider user agents to `0.121.0`.

## [0.120.0] - 2026-08-11
### Added
- Added **Loved Tracks** and **Chart Busters** tabs to Artist pages with deferred local loading and responsive oldest-first track lists.
- Added one-row-per-song chart histories across Billboard Hot 100, Official UK Singles, VG-lista, Ti i Skuddet, and Norsktoppen, including source-priority summaries, expandable secondary charts, entry/end dates, weeks, peaks, and alternate sorting.

### Changed
- Scoped artist chart aggregation to the selected artist's indexed track cohort before reading weekly chart histories.
- Synchronized app metadata and provider user agents to `0.120.0`.

### Fixed
- Popular Tracks preview rows now use stable rank-qualified React keys when one fallback track represents multiple mock positions.

## [0.119.0] - 2026-08-11
### Added
- Added attributed Album Review panels to the Albums workspace using exact MusicBrainz release-group identity and openly licensed CritiqueBrainz community reviews.
- Added contributor, rating, language, per-review Creative Commons license, source links, explicit refresh, long-text expansion, unavailable states, and stale-cache fallback.
- Added schema version 51 with 30-day available-review caching and seven-day unavailable-result caching.

### Changed
- Synchronized app metadata and provider user agents to `0.119.0`.

## [0.118.0] - 2026-08-11
### Added
- Added Show more/Show less controls to Artist Overview Popular Tracks, keeping the initial five-row summary while allowing up to ten locally owned Last.fm matches.

### Changed
- Increased the Artist Overview popularity response from five to ten locally matched tracks.
- Synchronized app metadata and provider user agents to `0.118.0`.

### Fixed
- Last.fm artist popularity now retries a MusicBrainz-ID lookup with the library artist name and provider autocorrection when the ID lookup fails, returns no tracks, or produces no owned-track matches, covering display-name differences such as `KISS` and `Kiss`.
- Artist biographies now fall back from a missing or unusable saved MusicBrainz identity to one exact, case-insensitive, score-100 MusicBrainz artist-name match before resolving Wikidata and Wikipedia, while rejecting ambiguous matches.

## [0.117.0] - 2026-08-11
### Added
- Added an Artist Overview biography panel resolved through verified MusicBrainz links, Wikidata sitelinks, and Wikipedia summaries, with explicit refresh, expand/collapse, source links, and CC BY-SA attribution.
- Added schema version 50 with durable artist biography caching, separate positive and unavailable refresh windows, and stale-text fallback when a provider refresh fails.

### Changed
- Serialized MusicBrainz API calls behind the provider's application-wide one-request-per-second limit.
- Synchronized app metadata and provider user agents to `0.117.0`.

## [0.116.0] - 2026-08-11
### Added
- Added an Artist Overview with up to five locally owned tracks matched against Last.fm `artist.getTopTracks`, explicit refresh, cached/stale states, and visible provider attribution.
- Added Last.fm-backed 🔥 markers for the three album tracks with the strongest positive listener evidence in Albums and Artist Cover View.
- Added schema version 49 with durable artist and normalized track popularity caches that survive MusicBee track-table rebuilds.

### Changed
- Expanded the Last.fm provider settings from portrait-only enrichment to popularity metadata and portrait caching.
- Synchronized app metadata and provider user agents to `0.116.0`.

## [0.115.0] - 2026-08-11
### Added
- Added selected-place Luna questions to Music Map, using exact local country or MusicBrainz area cohorts with bounded current-view inspection and an explicit place label.

### Changed
- Discovery, Playlist Builder, Statistics, and Music Map now keep their large Luna controls in the same collapsed **Luna commands** area used by Search and Charts, while launched commands still open automatically.
- Synchronized app metadata and provider user agents to `0.115.0`.

## [0.114.0] - 2026-08-11
### Added
- Added a read-only Music Doctor connector with a configurable database path, manual synchronization, five-minute background checks for completed scans, source/format/bitrate status, and an app-owned quality cache keyed by Unicode-normalized full file paths.
- Added Music Doctor bitrate and mixed-quality fields to Album and Search results, bitrate range and mixed-quality filters, and quality sorting.
- Added Music Tools reports for audio below 320 kbps, albums with mixed bitrate quality, Music Doctor audio not present in the imported library, and empty/missing/unreadable files.

### Changed
- Upgraded the app database to schema version 48 for Music Doctor sync history, matched track and album quality summaries, unmatched audio, file issues, and aggregate format/bitrate statistics.
- Synchronized app metadata and provider user agents to `0.114.0`.

## [0.113.2] - 2026-08-03
### Changed
- Synchronized app metadata and provider user agents to `0.113.2`.

### Fixed
- Statistics country rankings now replace code-only stored names with canonical English country names in row labels, sorting, flag titles, and accessible descriptions.

## [0.113.1] - 2026-08-03
### Changed
- Synchronized app metadata and provider user agents to `0.113.1`.

### Fixed
- Search now displays library track and album totals as soon as library status loads, without waiting for Statistics or MusicBrainz startup requests.
- Reworked country catalog statistics around a normalized album-artist index and a single pre-aggregated album scan, preventing large libraries from stalling startup with repeated full album scans.

## [0.113.0] - 2026-08-02
### Added
- Added a responsive **Countries in your library** horizontal bar chart to Statistics, with Artists and Albums views, descending country rankings, direct counts, country names, and flags for every stored origin country.

### Changed
- Statistics now calculates current-library artist and album totals for all stored MusicBrainz origin countries in one local aggregate query, retaining zero-count countries at the end of the chart.
- Synchronized app metadata and provider user agents to `0.113.0`.

## [0.112.5] - 2026-08-02
### Changed
- Synchronized app metadata and provider user agents to `0.112.5`.

### Fixed
- Made canonical artist keys Unicode-aware so artists with uppercase non-ASCII letters, including **Östro 430**, load their local albums correctly from Artist details.

## [0.112.4] - 2026-08-02
### Changed
- MusicBrainz collection validators now show named preparation stages, animated activity, live elapsed time, and a continuously updated progress treatment while long scans run.
- Synchronized app metadata and provider user agents to `0.112.4`.

### Fixed
- Replaced the **Artists without MusicBrainz data** Top Genre correlated album scan with a single grouped pass, avoiding prolonged 50% preparation stalls on large libraries.

## [0.112.3] - 2026-08-02
### Changed
- Renamed the **Artists without MusicBrainz data** export's **Genre** column to **Top Genre** and populated it with the same artist-level album genre used by Artist index.
- Synchronized app metadata and provider user agents to `0.112.3`.

## [0.112.2] - 2026-08-02
### Changed
- The Completion Artists **Unverified** view now keeps its membership and ordering fixed while verification results update row statuses and actions in place; an explicit chart scan, source/year change, or view re-entry rebuilds the filtered snapshot.
- Synchronized app metadata and provider user agents to `0.112.2`.

### Fixed
- Prevented completed artist verification from removing the active artist or moving the Artist Queue back to the top, including failed lookups that need another verification attempt.

## [0.112.1] - 2026-08-02
### Added
- Added an **Unverified** Show filter to Completion's Artists queue so it can be limited to artists that have not entered verification or another review state.

### Changed
- Synchronized app metadata and provider user agents to `0.112.1`.

## [0.112.0] - 2026-07-31
### Added
- Added an **Artists** view to Updates with full-history artist rollups, separate track-added/removed and album-added/removed impact, filtering, pagination, and direct links to each Artists page.
- Added a dedicated **New artists** section that records true first appearances and their added dates without treating a new album for an existing artist as a new artist.

### Changed
- Library import history now records the track count on new and removed album events so future artist rollups can report exact track impact; older events remain album-count-only when their track total was not recorded.
- Synchronized app metadata and provider user agents to `0.112.0`.

## [0.111.3] - 2026-07-31
### Changed
- Changed Search's **Make a Playlist** action to create a populated local draft immediately from the current filters and ordering without calling Luna, while keeping natural-language Playlist Builder and insight-cohort planning unchanged.
- Raised the saved/exported playlist limit to 500 tracks for direct Search playlists while retaining Luna's 200-track planning cap.
- Synchronized app metadata and provider user agents to `0.111.3`.

## [0.111.2] - 2026-07-31
### Added
- Added a **Make a Playlist** action to the Search sidebar that carries the complete current album or track search into Playlist Builder as a locked local source instead of limiting the playlist to the visible page.

### Changed
- Synchronized app metadata and provider user agents to `0.111.2`.

## [0.111.1] - 2026-07-31
### Changed
- Synchronized app metadata and provider user agents to `0.111.1`.

### Fixed
- Reconciled Completion's **Wanted** count and Artist Discovery's **In Wish List** labels with live Wish List rows, so deleting albums or artists immediately clears orphaned wanted state, including stale decisions saved by earlier versions.

## [0.111.0] - 2026-07-30
### Added
- Added Ti i Skuddet and Norsktoppen singles evidence to Completion → Artist Discovery.

### Changed
- Split the Artist Discovery chart filter into individual album and singles options for Billboard, Official UK, and VG Lista, with dedicated Ti i Skuddet and Norsktoppen options.
- Synchronized app metadata and provider user agents to `0.111.0`.

### Fixed
- Ignored the trailing Norwegian `[NO]` chart marker when matching and displaying Artist Discovery candidates, preventing false missing artists such as `The Act [NO]`.

## [0.110.1] - 2026-07-30
### Changed
- Added a small square album-cover marker to every Career Peaks summit and replaced native text tooltips with the shared 300×300 cover preview labeled with album title and year.
- Restyled the artist, genre, year, and display-size filters as compact framed controls consistent with the Genre timeline.
- Synchronized app metadata and provider user agents to `0.110.1`.

### Fixed
- Restored readable Career Peaks year labels and filter borders in the dark theme by defining the timeline's missing local color tokens and explicit SVG text colors.
- Moved the selected-artist summary into a dedicated side rail so it no longer covers late-year peaks or album markers.

## [0.110.0] - 2026-07-30
### Added
- Added the Career Peaks artist timeline with circular artist portraits, album-derived peak shapes, selected album covers, an overview strip, focused-artist dimming, artist add/remove controls, include/exclude genre filters with the `scores` umbrella, editable year bounds, and Top 7/12/20 views.
- Added separate **Charts** and **My Scores** peak modes. Chart peaks weight Billboard and Official UK equally at 42% each, with VG Lista contributing the remaining 16%; My Scores derives each peak from the user's saved Album Score.
- Added optional Last.fm artist-image enrichment in Settings → Providers, including secure Windows Credential Manager storage for the API key, explicit 50-artist sync batches, local image caching, retryable failures, and shared portraits in Career Peaks, Artist Index, and Artist detail views.

### Changed
- Replaced the Timelines workspace's Artists placeholder with the complete Career Peaks experience and synchronized app metadata and provider user agents to `0.110.0`.
- Added representative album-cover and artist-initial fallbacks so artist portraits remain useful without a Last.fm key or network access.

## [0.109.0] - 2026-07-30
### Added
- Added a luminous Genre constellation to the Timelines workspace with real album-dot clouds, density contours, Dots/Density modes, focused-genre highlighting, overview strip, per-genre summaries, include/exclude filters, the Scores umbrella, editable year bounds, and Top 7/12/20 views.
- Added Charts, Genres, and Artists timeline tabs, with Artists clearly marked as a later follow-up.

### Changed
- Moved the genre timeline out of the Genres workspace and renamed the main Timeline navigation destination to Timelines.
- Synchronized app metadata and provider user agents to `0.109.0`.

## [0.108.2] - 2026-07-30
### Changed
- Synchronized app metadata and provider user agents to `0.108.2`.

### Fixed
- Fixed unreadable Timeline Order menu choices by giving the native dropdown an explicit dark palette with high-contrast option text.

## [0.108.1] - 2026-07-30
### Changed
- Made artist names in the Updates ledger and selected-change details open the Artists workspace with the matching normalized artist selected.
- Synchronized app metadata and provider user agents to `0.108.1`.

### Fixed
- Fixed unreadable Type and Time dropdown options in the Updates workspace by giving native light- and dark-theme option menus explicit high-contrast colors.

## [0.108.0] - 2026-07-30
### Added
- Added native PAR2 verification and repair for Usenet releases, including installed `par2cmdline-turbo` detection, dedicated verifying/repairing transfer states, and live readiness details in provider settings.
- Added selective recovery-volume downloads that try the smallest PAR2 volume first and stop as soon as repair succeeds.

### Changed
- Preserved sparse partial payloads and PAR2 data after failed downloads so retries of the same NZB can reuse recovery staging; clearing finished transfers now also removes that retained staging.
- Treated unavailable optional Usenet metadata separately from missing payload segments and synchronized app metadata and provider user agents to `0.108.0`.

### Fixed
- Prevented missing `.nfo` and similar optional articles from aborting otherwise usable downloads, and repaired missing or checksum-failed payload segments before RAR extraction or final delivery.

## [0.107.0] - 2026-07-30
### Added
- Added a standalone Updates workspace with searchable, date-filtered, and status-filtered album change history, semantic new/changed/removed/rating icons and colors, old/new value details, and import provenance.
- Added the append-only SQLite `library_updates` ledger in schema version 45 so meaningful album, metadata, track-count, and rating changes survive later library imports.

### Changed
- Reconciled regenerated MusicBee album IDs through an unambiguous normalized artist/title/year fallback, preventing full rescans from appearing as mass album removals and additions while leaving duplicate-edition matches safely unresolved.
- Synchronized app metadata and provider user agents to `0.107.0`.

## [0.106.0] - 2026-07-30
### Added
- Added manual per-release Usenet search actions and inline NZB results to artist Wish List discovery.

### Changed
- Changed artist Wish List discovery to search only Deemix initially; Soulseek and Usenet searches now run only when their button is selected on a release.
- Synchronized app metadata and provider user agents to `0.106.0`.

## [0.105.0] - 2026-07-30
### Added
- Added secure Usenet provider settings with a Prowlarr default of `http://127.0.0.1:9696`, Newsgroup Ninja defaults for encrypted port 563, configurable connection count and download folder, live connection tests, and Windows Credential Manager storage for both provider secrets.
- Added Prowlarr Audio-category NZB search to album wishes with title-match ranking, age, indexer, size, grab count, and category details.
- Added a native multi-connection NNTP downloader with TLS authentication, persistent transfer status, yEnc decoding and CRC validation, safe staging, collision-free album folders, installed-UnRAR discovery, automatic RAR verification/extraction, and readable failure reporting for unavailable or incomplete posts.

### Changed
- Expanded Settings → Providers and Wish List transfer feedback to treat Usenet as a first-class search and download source alongside Deemix and Soulseek.
- Synchronized app metadata and provider user agents to `0.105.0`.

## [0.104.2] - 2026-07-29
### Changed
- Synchronized app metadata and provider user agents to `0.104.2`.

### Fixed
- Fixed intermittent Deemix track failures by renewing expiring Deezer track tokens and following Deezer's bounded alternate track-source chain when the first media token is rejected.
- Preserved the configured download-quality policy across alternate sources, so exact MP3 320/FLAC requests remain exact and lower-quality substitution still requires **Quality fallback**.

## [0.104.1] - 2026-07-29
### Added
- Added a direct MusicBrainz artist-page link to every candidate in Artist Discovery's manual identity review, while preserving **Check identity** as a separate verification action.
- Added **Clear completed** to the Wish List Soulseek transfer history so finished releases can be dismissed without deleting downloaded files.

### Changed
- Synchronized app metadata and provider user agents to `0.104.1`.

### Fixed
- Preserved the selected artist and Artist Queue scroll position when a verification result refreshes the candidate data for manual review.
- Kept newly searched artist albums above the persistent Soulseek transfer history instead of forcing users to scroll past old downloads.

## [0.104.0] - 2026-07-29
### Added
- Added live release-level Soulseek feedback directly beneath the selected Wish List source, including local queue and peer queue distinction, file and byte progress, speed, ETA, transfer-slot use, completion, pause, retry, and failure states.
- Added readable per-file Soulseek transfer activity so the background queue explains whether each file is waiting for an app slot, requesting a peer, remotely queued, connecting, downloading, completed, paused, retrying, or failed.

### Changed
- Added an interactive Soulseek transfer simulation to the browser preview so queued and downloading states can be visually tested without the native runtime.
- Synchronized app metadata and provider user agents to `0.104.0`.

## [0.103.1] - 2026-07-29
### Fixed
- Fixed Wish List Soulseek searches being rejected before reaching the network by generating session identifiers that satisfy the native client's validation contract.

### Changed
- Synchronized app metadata and provider user agents to `0.103.1`.

## [0.103.0] - 2026-07-29
### Added
- Added automatic Soulseek searches to artist Wish List discovery so every still-missing MusicBrainz album receives peer release-folder options alongside its Deemix match.
- Added inline per-album Soulseek waiting, searching, source, empty, error, retry, and queued-download states, with six-search concurrency that preserves two native search slots for other app activity.

### Changed
- Renamed artist download actions to identify Deemix explicitly and kept **Download all with Deemix** as the bulk-provider action while Soulseek remains a deliberate per-source choice.
- Synchronized app metadata and provider user agents to `0.103.0`.

## [0.102.0] - 2026-07-29
### Added
- Added an in-process native Soulseek client, adapted from the standalone Forever client, with secure account storage, automatic reconnect, live peer search, persistent release downloads, queue progress, file verification, retry support, and direct Wish List integration.
- Added **Search with Soulseek** to album wishes. Results are grouped into peer release folders, ranked by free slots, track count, speed, and queue length, and can be queued as complete multi-file releases without launching another application.
- Added opt-in Soulseek sharing under **Settings → Providers**, including native folder selection, enabled/disabled shared roots, bounded local indexing, manual rescans, upload-slot controls, live upload totals, and peer upload handling.

### Changed
- Expanded provider settings and Wish List download feedback to show Soulseek connection, source quality, queue, transfer, and sharing state alongside the existing Deemix workflow.
- Kept Soulseek passwords in Windows Credential Manager and made sharing explicit per folder; credentials, peer addresses, and remote share lists are excluded from SQLite and app backups.
- Synchronized app metadata and provider user agents to `0.102.0`.

## [0.101.0] - 2026-07-29
### Added
- Added independent **Charts**, **From**, and **To** filters to Library Completion Workbench and Artist Discovery, including Billboard, Official UK, and VG Lista source scopes.
- Added clear-filter actions and synchronized Coverage Atlas campaign filters so the active chart and decade remain visible when a cohort opens in Workbench.

### Changed
- Moved album and artist source/year filtering into the backend query path before the normal 5,000-row display cap, while preserving complete Coverage Atlas decade campaigns.
- Collapsed Artist Discovery provenance into one aggregate row per chart and chart type, combining peak rank, appearances, and first/last chart years even when imported rows carry equivalent raw artist keys.
- Synchronized app metadata and provider user agents to `0.101.0`.

### Fixed
- Fixed low-contrast native **Show** and **Charts** dropdown menus in the dark Library Completion theme by explicitly styling popup options and selecting the correct browser color scheme.

## [0.100.0] - 2026-07-29
### Added
- Added **Artist discovery** inside Library Completion, combining missing artists from Billboard, Official UK, and VG Lista album and singles charts while excluding normalized album artists, track album artists, and track artists already in the imported library.
- Added a persistent, restart-safe artist verification queue with selection, progress, ETA, pause/resume, failed-check retry, per-provider activity, cached results, and manual MusicBrainz identity review.
- Added exact MusicBrainz artist verification with cached official studio-album release groups, plus independent Discogs corroboration through accepted studio-album masters.
- Added an explicit **Add artist to Wish List** handoff that creates or refreshes the existing Artist Wish List item with its verified missing official-album summary.

### Changed
- Added explicit MusicBrainz and Discogs outcome badges, album/singles provenance, local-absence evidence, official-album counts, and provider guidance to the artist dossier.
- Advanced SQLite to schema version 44 and synchronized app metadata and provider user agents to `0.100.0`.

### Fixed
- Prevented a paused artist verification batch from repeatedly restarting its idle worker.
- Added migration regression coverage proving that the schema 44 upgrade preserves every imported album and singles chart table.

## [0.99.0] - 2026-07-29
### Added
- Added Phase 2C on-demand cover enrichment for verified Library Completion albums: MusicBrainz confirmations use Cover Art Archive release-group artwork, while Discogs confirmations use the primary master image.
- Added independent persisted artwork states, local image caching, trusted-provider URL and content limits, cover retrieval after restart, and visible find, retry, unavailable, failed, and cached states in the candidate dossier.

### Changed
- Replaced ambiguous MusicBrainz and Discogs ledger labels with explicit per-provider badges for not checked, queued, checking, verified, no exact match, multiple matches, and failed outcomes.
- Advanced SQLite to schema version 43 and synchronized app metadata and provider user agents to `0.99.0`.

### Fixed
- Kept cover enrichment isolated from album verification so a missing or temporarily unavailable image cannot change a confirmed studio-album result.
- Extended the provider-schema migration regression to prove that all eight imported chart tables retain their rows while upgrading through the Discogs and cover-enrichment schemas.
- Fixed Wish List Deemix jobs failing before audio download when Deezer omits artwork; the album now downloads and receives all non-picture tags, completes successfully, and shows a non-blocking artwork warning.

## [0.98.1] - 2026-07-29
### Fixed
- Fixed Discogs credential testing and album lookup when the database search response encodes its `year` field as a JSON string instead of a number.
- Restricted the schema 41 to 42 upgrade to one transaction that only adds the Discogs verification columns, with regression coverage proving that all eight imported chart tables retain their rows.

### Changed
- Synchronized app metadata and provider user agents to `0.98.1`.

## [0.98.0] - 2026-07-29
### Added
- Added Discogs as a rate-limited fallback when MusicBrainz returns no exact album match or an ambiguous result, with exact master matching and conservative accepted-Album classification that rejects live, compilation, EP, single, mixtape, DJ-mix, bootleg, and unofficial markers.
- Added secure Discogs Consumer Key and Secret validation, Windows Credential Manager storage, connection testing with request-limit status, credential replacement, and removal under **Settings → Providers**.
- Added separate MusicBrainz and Discogs evidence, Discogs master identifiers, active-provider queue feedback, Discogs verification counts, and a **Try fallback** path for existing MusicBrainz no-match rows.

### Changed
- Advanced SQLite to schema version 42 and synchronized app metadata to `0.98.0`.
- Verification queue estimates now allow for the slower three-request Discogs master/key-release classification path while keeping MusicBrainz as the primary verifier.

## [0.97.1] - 2026-07-29
### Changed
- Completed verification runs now explain that **Verified** means MusicBrainz confirmed an official studio album, provide a **Review verified** filter, and expose a direct **Add to Wanted** action in the candidate dossier.
- Coverage Atlas campaign badges now distinguish the complete loaded cohort from albums still awaiting verification and albums already verified.
- Synchronized app metadata to `0.97.1`.

### Fixed
- Preserved the selected candidate and its list position while verification completion refreshes the Workbench instead of resetting the queue to its first album.
- Explicit album and multi-selection verification now searches the complete local candidate set rather than only the globally loaded top 5,000 rows, eliminating false “already checked” errors for albums opened through larger Atlas cohorts.

## [0.97.0] - 2026-07-29
### Added
- Added a persistent, single-worker MusicBrainz verification queue for individual albums, selected Workbench rows, and complete Coverage Atlas cohorts.
- Added locally cached verification outcomes, resumable queue batches, restart recovery, progress and ETA reporting, pause/resume controls, and failed-item retry.
- Added **Verified missing** Coverage Atlas counts and explicit candidate states for queued, checking, verified, no-match, ambiguous, and failed checks.

### Changed
- MusicBrainz requests in the Library Completion and Wish List verification path now share a 1.1-second request gate, and automatic verification requires one exact normalized artist/title match before official-release validation.
- Verification remains separate from Wanted: background checks never add an album to the acquisition queue without an explicit user decision.
- Advanced SQLite to schema version 41 and synchronized app metadata to `0.97.0`.

## [0.96.1] - 2026-07-29
### Changed
- Library Completion now labels chart-derived rows as unverified until MusicBrainz confirms a pure primary Album release group with at least one official release; live albums and compilations are excluded from MusicBrainz album choices.
- Improved dark-theme contrast and type sizing throughout the Candidate Queue, Provenance Ledger, provider results, and supporting metadata.

### Fixed
- Coverage Atlas campaigns now fetch the complete selected chart-source and decade cohort from SQLite instead of filtering the globally capped 5,000-row queue, so the Workbench open count reconciles with the Atlas cell.
- MusicBrainz album checks now use structured title and artist fields, rank matches near the chart year, and keep visible found, empty, error, retry, and verified states after the request completes.
- Synchronized app metadata to `0.96.1`.

## [0.96.0] - 2026-07-29
### Added
- Added the **Library Completion** command centre, which scans local Billboard 200, Official UK Albums, and VG Lista album entries against the imported library and merges repeated chart evidence into a prioritized missing-album queue.
- Added a practical candidate Workbench with local-absence evidence, on-demand MusicBrainz verification, persistent **Wanted**, **Needs review**, and **Not for me** decisions, Wish List handoff, and Deemix availability searches for wanted albums.
- Added the **Coverage Atlas** as a first-class view of owned and missing chart albums by source and decade; any cell can start a focused Workbench campaign.

### Changed
- Advanced SQLite to schema version 40 for persistent Library Completion decisions and synchronized app metadata to `0.96.0`.
- Reserved Discogs verification as an explicit next-phase provider instead of making automatic network requests during local chart scans.

## [0.95.1] - 2026-07-28
### Changed
- Synchronized app metadata to `0.95.1`.

### Fixed
- Kept the track-only Ti i Skuddet and Norsktoppen source cards visible in Album Search and Charts, with a clear one-click switch to Tracks, so the singles filters no longer appear to have disappeared.
- Increased the chart-source card minimum width so rank and debut controls remain contained when the expanded source list wraps across rows.

## [0.95.0] - 2026-07-28
### Added
- Added Official UK weekly album imports from 71 annual CSV files in `CSV_ALBUMS_UK`, preserving 278,293 chart rows from 1956 through 2026 with exact dates, rank movement, peak and weeks-on-chart details, source links, and item links.
- Added Official UK weekly singles imports from 75 annual CSV files in `CSV_SINGLES_UK`, preserving 298,194 chart rows from 1952 through 2026 and selecting one canonical matching library track per charted recording.
- Added Official UK peak-rank and debut-week filters, missing-data checks, sorting, optional columns, ranking metrics, album and track Timeline sources, and Luna Search, Charts, and Playlist Builder support.

### Changed
- Expanded the combined album and singles imports with independently selectable Official UK sources enabled by default; one source failure does not stop the other selected chart imports.
- Added automatic sibling-path expansion for the UK chart folders, ignored all large local chart datasets in Vite development watching, and synchronized app metadata to `0.95.0`.
- Advanced SQLite to schema version 39 with saved UK source paths, dedicated weekly album and singles tables, matched-library summary fields, and rank/debut indexes.

## [0.94.0] - 2026-07-28
### Added
- Added track-only Norsktoppen imports from 36 annual CSV files in `CSV_NORSKTOPPEN_NO`, retaining 22,888 valid weekly rows in a dedicated SQLite table with raw ranged ranks, points, notes, chart details, source links, and exact chart dates.
- Added Norsktoppen best-rank and debut-week filters, missing-data checks, sorting, optional columns, chart ranking metrics, and a dedicated Track Timeline source.
- Added Norsktoppen support to Luna Search, Charts, and Playlist Builder for source-specific presence, rank, debut week, missing data, sorting, and ranking requests.

### Changed
- Expanded the combined singles import to select Billboard, VG Lista, Ti i Skuddet, and Norsktoppen independently, with all four sources selected by default.
- Added Norsktoppen to the nested track-only chart-filter groups in Search and Charts and synchronized app metadata to `0.94.0`.
- Advanced the SQLite schema to version 38 for the Norsktoppen source path, weekly entry table, track summary fields, and indexes.

### Fixed
- Preserved Norsktoppen's declared chart year/week for historical year-boundary rows such as `1988-W53` while retaining the exact source chart date, instead of failing the complete import on the source inconsistency.
- Norsktoppen album Timeline and Luna requests are rejected as singles-only rather than being mapped to another chart source.

## [0.93.1] - 2026-07-28
### Changed
- Renamed the generic Search and Charts `Single` labels to **Billboard single** so the source is distinct from VG Lista and Ti i Skuddet.
- Synchronized app metadata to `0.93.1`.

### Fixed
- Added the missing **Billboard single** Search table-column control and made the column fully optional in Tracks mode.

## [0.93.0] - 2026-07-28
### Added
- Added Ti i Skuddet weekly singles imports from `CSV_TIISKUDDET_NO`, preserving all valid source rows in a dedicated SQLite table while enriching matched tracks with best rank and first chart week.
- Added track-only Ti i Skuddet rank and debut-week filters, sorting, columns, chart rankings, Timeline source selection, and Luna Search/Chart/Playlist query fields.

### Changed
- Grouped Billboard, VG Lista, and Ti i Skuddet controls into a nested **Chart filters** disclosure inside Search's **Advanced filters** and Charts' **Advanced chart controls** so more chart sources can be added without expanding the primary filter layout.
- Expanded the combined singles import to select Billboard, VG Lista, and Ti i Skuddet independently, with all three selected by default.
- Bumped SQLite schema to version 37 and synchronized app metadata to `0.93.0`.

### Fixed
- Stabilized the authenticated Deemix gateway mock so its request assertions cannot reset the local connection during parallel Rust test runs.

## [0.92.2] - 2026-07-28
### Changed
- Extended Luna's structured query plan with VG Lista rank, debut-week, missing-data, sorting, and chart-ranking fields.
- Synchronized app metadata to `0.92.2`.

### Fixed
- Fixed Luna interpreting an explicitly named VG Lista position as a Billboard rank.
- Fixed Luna dropping the required VG Lista presence condition from requests for albums that charted in Norway but not on Billboard.

## [0.92.1] - 2026-07-28
### Changed
- Moved the Billboard album, Billboard single, and VG Lista chart-debut ranges into Search's **Advanced filters** and Charts' **Advanced chart controls**, including their active-control counts.
- Synchronized app metadata to `0.92.1`.

### Fixed
- Expanded bare Norwegian chart-folder defaults into full sibling paths whenever the corresponding US chart folder is configured with a full path.

## [0.92.0] - 2026-07-28
### Added
- Added Norwegian VG Lista weekly album and single imports from `CSV_ALBUMS_NO` and `CSV_SINGLES_NO`, preserving every weekly chart row in country-specific tables while enriching matched library albums and one canonical track copy with peak rank and first chart week.
- Added VG Lista rank and debut-week filters, sorting metrics, and optional table columns to Search and Charts for both album and track views.
- Added a US Billboard / NO VG Lista source selector to Album and Track Timeline views.

### Changed
- Consolidated chart imports into **Year-end album charts** and **Year-end singles charts**, with independent US and Norway checkboxes selected by default and both countries handled in one import action.
- Added persistent Norwegian album and single source paths, defaulting to the repo-local VG Lista folders.
- Bumped SQLite schema to version 36 and synchronized app metadata to `0.92.0`.

## [0.91.1] - 2026-07-28
### Added
- Added an explicit **All weeks** Timeline state so a season or custom period opens as a complete snapshot instead of highlighting the first visible item's week.

### Changed
- Individual week buttons now filter the Album and Track Timeline artwork, counts, selected item, ordering scope, and exact playlist handoff to that week.
- Choosing **All weeks**, another period, another chart year, or another Timeline mode restores the complete period cohort.
- Synchronized app metadata to `0.91.1`.

### Fixed
- Fixed Timeline week buttons changing only the selected-item text while leaving the full season's artwork visible.

## [0.91.0] - 2026-07-28
### Added
- Added persistent Billboard single source-album provenance and normalized album keys from the `CSV_SINGLES` `Album` column.
- Added always-visible title and artist information below every Album and Track Timeline cover, plus the selected library album on track cards so missing artwork stays identifiable.

### Changed
- Billboard singles now enrich one canonical library track per charted song, preferring the CSV's official artist album, then an artist-owned period-appropriate copy, while retaining a compilation fallback when no better copy exists.
- Catalog notation such as ` - Columbia 38710` is removed only from the matching key when its label agrees with `Label/Number`; raw CSV album text remains preserved and legitimate hyphenated album titles remain intact.
- Existing chart rows without source-album metadata refresh automatically from the configured `CSV_SINGLES` path when the Track Timeline first opens.
- Bumped SQLite schema to version 35 and synchronized app metadata to `0.91.0`.

### Fixed
- Removed duplicate soundtrack, compilation, remake, and reissue copies of the same charted song from Track Timeline cohorts and playlist handoff.

## [0.90.1] - 2026-07-28
### Fixed
- Fixed startup upgrades from databases created before Billboard singles chart-entry dates were added by deferring the new date index until after the legacy table receives its date columns.

### Changed
- Bumped synchronized app metadata to `0.90.1`.

## [0.90.0] - 2026-07-28
### Added
- Added Billboard singles `Date Entered` import from `CSV_SINGLES`, with exact calendar dates, ISO weeks, qualified historical-date handling, and independent earliest-debut selection when a track appears in multiple chart years.
- Added a Tracks mode to the standalone Timeline with the same seasonal and custom periods, fullscreen stage, exact track playlist handoff, track rating/Billboard/custom ordering, and direct track navigation as the album experience.
- Added exact single chart-debut date ranges, sorting, missing-date filters, and columns to Search and Charts, plus true track charts ranked by track rating, Billboard singles rank, or chart debut.
- Added Luna support for track chart-entry date ranges, named seasons, track chart ranking, and playlist recipes without confusing chart entry with release year.

### Changed
- Track exports now include the normalized Billboard single debut date and ISO week, and the singles import summary reports dated tracks plus exact, qualified, missing, and malformed source dates.
- Bumped SQLite schema to version 34 and synchronized app metadata to `0.90.0`.

### Fixed
- Correctly infers the century for qualified two-digit historical dates such as `12/31/21+` while rejecting implausible date typos.

## [0.89.1] - 2026-07-28
### Changed
- Restored the Timeline proposal's cinematic selected-year treatment with a warm breathing light stage, luminous decade rail and nodes, a glowing year beam, and longer cover connectors aligned to the central axis.
- Kept the selected-year beam visually clear by omitting its redundant representative cover marker while preserving year selection through the interactive axis.
- Bumped synchronized app metadata to `0.89.1`.

## [0.89.0] - 2026-07-28
### Added
- Added Timeline album-strip ordering by Billboard first-appearance week, Album Score, Billboard rank, album title, artist, or a manual custom order.
- Added contextual score and Billboard-rank badges, reversible sort directions, custom earlier/later controls, reset, and exact visible-order handoff to Playlist Builder.

### Changed
- Timeline still defaults to chronological first appearance; missing scores and unranked albums remain at the end in either direction.
- Bumped synchronized app metadata to `0.89.0`.

## [0.88.0] - 2026-07-27
### Added
- Added Spring, Summer, Fall, Winter, Christmas, New Year, and full-year Timeline presets plus custom single-month and wrapping month-range periods such as January or November through February.
- Added responsive period-picker presentation and exact custom-period handoff to Playlist Builder.

### Fixed
- Fixed 300×300 album artwork hover previews disappearing in true fullscreen by mounting the preview inside the active fullscreen surface.

### Changed
- Expanded the browser preview data across every month and bumped synchronized app metadata to `0.88.0`.

## [0.87.0] - 2026-07-27
### Added
- Added a standalone dark **Timeline** workspace inspired by the selected cinematic design, with a decade-spanning album ribbon, chart-year navigation, season views, week-level album selection, real cover art, fullscreen mode, and responsive mobile presentation.
- Added exact season-album handoff to Playlist Builder plus direct album and library-search entry points from the timeline.

### Changed
- Moved **Albums through the years** out of Charts and promoted it to a first-class sidebar destination; legacy saved Chart timeline view modes now open in Grid view.
- Added a dedicated aggregate timeline query so the experience loads year counts and representative covers without running a full ranked chart request.
- Added self-hosted Cormorant Garamond and Manrope typography, Phosphor interface icons, and generated abstract cover fallbacks for the browser preview.
- Bumped synchronized app metadata to `0.87.0`.

## [0.86.0] - 2026-07-27
### Added
- Added Billboard album first-appearance month and week import from `CSV_ALBUMS`, including correct ISO-year handling at January and December boundaries.
- Added Billboard chart-debut week ranges, columns, sorting, exports, album details, and an interactive **Albums through the years** Chart timeline.
- Added Luna Search, Chart, and Playlist Builder support for chart-debut periods and named seasons such as `summer 1989`.

### Changed
- Replaced the legacy default album chart folder `CSV` with `CSV_ALBUMS`; existing exact-default settings migrate automatically.
- Bumped the SQLite schema to version 33 and synchronized app metadata at `0.86.0`.

## [0.85.0] - 2026-07-27
### Added
- Added lossless FLAC as a Deemix audio-quality option, including Vorbis metadata and embedded front-cover artwork.
- Added a persisted quality-fallback preference. When enabled, each track uses the best available format in the order FLAC, MP3 320 kbps, then MP3 128 kbps; exact-quality mode remains available.

### Changed
- Bumped the SQLite schema to version 32 for the Deemix fallback preference and synchronized app metadata at `0.85.0`.

## [0.84.1] - 2026-07-27
### Fixed
- Fixed Wish List missing-album panels being clipped by artist cards or the bottom of the app window. The panel now renders in a viewport-level layer, flips above the eye control when needed, stays within the horizontal viewport, and scrolls internally for long album lists.

### Changed
- Bumped synchronized app metadata to `0.84.1`.

## [0.84.0] - 2026-07-26
### Added
- Added inclusive year-range recipes to outside-library Discovery, including natural decade wording such as `1980s`, `80s`, `'80s`, and `’80s` plus bounded requests such as `from 1982 through 1987`.

### Fixed
- Fixed decade Discovery requests retaining the decade only in their title and summary while silently querying MusicBrainz without a year constraint. MusicBrainz now receives the inclusive range, every returned item is checked against it locally, and the active range appears in the verified-result badge.

### Changed
- Bumped synchronized app metadata to `0.84.0`.

## [0.83.1] - 2026-07-26
### Fixed
- Fixed Wish List artist summaries and Deezer discovery including MusicBrainz Album release groups with secondary types such as Compilation, Live, Remix, DJ-mix, or Soundtrack. Only official pure Album release groups now count, including when an existing cached snapshot is used.

### Changed
- Bumped synchronized app metadata to `0.83.1`.

## [0.83.0] - 2026-07-26
### Added
- Added per-artist official-album completion summaries to the Wish List, including singular/plural missing counts and an eye control that reveals missing titles and years on hover or keyboard focus.
- Added persisted MusicBrainz official-album snapshots with sequential background loading for artists that do not have a cached summary yet.
- Added an **Add artist or album** flow directly on the Wish List page with MusicBrainz artist and Album release-group search, catalog-match selection, selected-album existence/type confirmation, and accessible result states.

### Changed
- Artist wishes now remain as persistent discography trackers after any of the artist's music enters the library; automatic reconciliation continues to remove acquired album wishes only.
- Missing counts now combine normalized albums in the imported library with completed Deemix receipts, update immediately after a queued download completes, and prevent **Download all albums** from queueing releases already in the library.
- Artist additions now verify the full official-album snapshot before saving and explain without adding when the collection already contains every official album or MusicBrainz has no official albums for the artist.
- Bumped synchronized app metadata to `0.83.0`.

## [0.82.0] - 2026-07-26
### Added
- Added persistent Deemix download receipts and **Downloaded** badges for album wishes and artist-discography results.
- Added a fast duplicate-folder preflight with the existing destination path plus an explicit **Download another copy** action that chooses a numbered sibling folder without overwriting files.
- Added artist Wish List discovery that verifies primary Album release groups with at least one Official MusicBrainz release, searches Deezer for each bounded album, and renders an **Albums found** panel.
- Added a sequential Deemix album queue with per-album queue states, individual enqueue actions, and **Download all albums** for missing matched artist releases.

### Changed
- Bumped the SQLite schema to version 31 and synchronized app metadata at `0.82.0`.

## [0.81.1] - 2026-07-26
### Fixed
- Fixed Deemix album downloads failing during authenticated metadata loading by retaining the ARL and Deezer-issued session cookies in one ephemeral cookie jar for account, album, track-list, and media requests.
- Added one bounded CSRF/API-token refresh retry for Deezer gateway responses and clearer sanitized messages for expired sessions, rate limits, album-detail failures, and track-list failures.

### Changed
- Bumped synchronized app metadata to `0.81.1`.

## [0.81.0] - 2026-07-26
### Added
- Added direct Deemix album downloads from Wish List matches with authenticated Deezer media authorization, exact MP3 320/128 quality selection, striped-stream decryption, live per-track progress, and a completed destination summary without requiring the Deemix GUI or a separate service.
- Added comprehensive ID3v2.4 tagging for title, track artists, album artist, album, publisher, genres, release date/year, disc and track numbers/totals, ISRC, copyright, duration, composer/production credits, barcode, explicit status, and Deezer source identifiers.
- Added embedded front-cover artwork plus a sibling `cover.jpg` or `cover.png`, determined from the verified image content.
- Added persisted folder-organization preferences for flat `Artist - Album (Year)` folders and nested `Artist/Album (Year)` folders, with the flat layout as the default and SQLite schema version 30.

### Changed
- Deemix album jobs now write into an app-owned staging folder, sanitize generated Windows names, reject unexpected CDN hosts, avoid silent bitrate fallback and existing-folder overwrite, and publish the completed album folder only after every track is downloaded and tagged.
- Bumped synchronized app metadata to `0.81.0`.

## [0.80.0] - 2026-07-26
### Added
- Added a Providers settings section with Deemix ARL validation, secure Windows Credential Manager storage, connection testing, account capability status, credential replacement, and removal without returning the ARL to the frontend.
- Added authenticated Deemix/Deezer searches for album wishes, including exact/likely/possible artist-title-year scoring, bounded results, constructed Deezer album links, and empty/error states.
- Added a self-contained Rust provider boundary with HTTPS-only requests, zeroized credential buffers, sanitized service failures, input validation, and focused backend/frontend tests; no Deemix GUI or separate service is required for this proof of concept.
- Added a persisted Deemix download-folder preference with a native Windows folder picker, clear action, and SQLite schema version 29 so later download work has an explicit destination.

### Changed
- Bumped synchronized app metadata to `0.80.0`.

## [0.79.2] - 2026-07-25
### Fixed
- Made Music Library Trimmer review imports accept Excel-saved Windows-1252 CSV files in addition to UTF-8 with or without BOM and UTF-16/UTF-32 Excel exports.
- Added automatic comma, semicolon, and tab delimiter detection, including Excel `sep=` directives, and report the detected review format before validation.
- Converted review-file decoding, read, and CSV parsing failures into normal safe CLI errors instead of Python tracebacks.

### Changed
- Bumped synchronized app metadata to `0.79.2` and the standalone trimmer version to `1.1.1`.

## [0.79.1] - 2026-07-25
### Added
- Added continuous stderr progress across every Music Library Trimmer command and long-running stage, including elapsed time, item counts, percentages, rates, ETAs, cache/network source, checkpoints, CSV review work, move preflight, hashing, verified moves, and undo.

### Fixed
- Fixed Windows library-root and quarantine containment checks when temporary paths use different short-name and long-name forms, which caused the `0.79.0` GitHub CI and release workflows to fail despite passing locally.
- Kept the million-track library-root pass fast by using lexical path checks normally and cached filesystem canonicalization only for Windows path aliases.
- Kept `--json` stdout machine-readable while all status and progress output remains on stderr.

### Changed
- Bumped synchronized app metadata to `0.79.1`.

## [0.79.0] - 2026-07-25
### Added
- Added a standard-library Python Music Library Trimmer under `Tools/library_trimmer` with read-only app/MusicBrainz candidate discovery, cached and resumable Discogs classification, editable CSV review decisions, manifest-driven quarantine moves, and journal-based undo.
- Added optional `D:\MUSIC`-style library-root scoping that requires every album track path to remain beneath the selected root, reports mixed/outside locations, and prevents quarantine destinations inside the scanned root.
- Added repeatable canonical-genre exclusions with exact expansion of the app's `scores` umbrella plus explicit `Soundtrack` and `Synthwave` support before any MusicBrainz or Discogs work.
- Added Discogs personal-token and Consumer Key/Consumer Secret authentication through environment variables, anonymous fallback, throttling, response caching, resumable 500-album batches, a read-only raw request command, stable JSON output, and focused Python tests.

### Changed
- Bumped synchronized app metadata to `0.79.0`.

## [0.78.1] - 2026-07-25
### Fixed
- Bundled MapLibre's GeoJSON worker explicitly and start it through a WebView-compatible classic Blob URL so country circles, area clusters, precise-area dots, and their labels render in the packaged Tauri app.
- Made location drill-down load only artists from the selected country or area and resolve representative covers only for the top 24 artists, removing the minute-long inspector delay on large places such as London.
- Showed an immediate loading state when changing locations and prevented stale or initial detail requests from replacing the latest selection.

### Changed
- Bumped synchronized app metadata to `0.78.1`.

## [0.78.0] - 2026-07-25
### Added
- Added a Music Map workspace backed by the local MusicBrainz origin-country and begin-area data, with country aggregates at world scale and exact MusicBrainz areas revealed as the map zooms in.
- Added album-weighted dominant-genre colors for every resolved country and area, circle sizing by artists, albums, or loved tracks, location/genre search, clustered area markers, and a country/area layer override.
- Added location drill-down with genre shares, library counts, representative artists, and handoff to the existing Artists workspace.
- Added an app-owned SQLite coordinate cache in schema version 28 plus explicit Wikidata enrichment by exact MusicBrainz area ID and ISO country code; unresolved refreshes preserve previously resolved coordinates.
- Added an OpenFreeMap/OpenStreetMap basemap, responsive light/dark layouts, the `M` workspace shortcut, web-preview fixtures, focused frontend helpers, and Rust aggregation/cache tests.

### Changed
- Bumped synchronized app metadata to `0.78.0`.

## [0.77.1] - 2026-07-24
### Fixed
- Fixed Imports source paths so edits save automatically and exact Windows paths, including trailing backslashes, survive an app restart without reintroducing stale or doubled folder segments.
- Kept the Imports saved-state indicator tied to backend-confirmed values, leaving **Save paths** available for retry when persistence fails instead of incorrectly reporting success.
- Prevented a completed settings write from overwriting newer path text entered while that write was in flight.

### Changed
- Bumped synchronized app metadata to `0.77.1`.

## [0.77.0] - 2026-07-24
### Added
- Added 300×300 floating hover previews for compact album covers in Search, Charts table/list/grid views, and the shared album lists used by Albums, Artists, Genres, and Discovery.
- Added viewport-aware preview placement, smooth row-to-row artwork handoff, animated entrance/exit treatment, and reduced-motion support without changing list row dimensions.

### Changed
- Bumped synchronized app metadata to `0.77.0`.

## [0.76.2] - 2026-07-24
### Fixed
- Fixed the final pre-import track delta comparisons so the existing `(file_path, filename)` index is used instead of repeatedly scanning the entire active track table for every staged row.
- Made cancellation interrupt an in-flight SQLite staging or analysis statement and return the last durable checkpoint as resumable instead of remaining on **Stopping safely**.
- Showed the final comparison and completed-stage compaction phases as **Analyzing** and **Optimizing** instead of leaving the workflow labeled **Preparing**.
- Reclaimed large completed import staging allocations after Apply so the main SQLite file does not permanently retain the temporary checkpoint growth.

### Changed
- Removed the redundant second active-track identity index in SQLite schema version 27.
- Clarified that preparation writes only resumable checkpoint rows, can temporarily grow the SQLite file, leaves the active snapshot untouched, and creates the rollback backup immediately before Apply.
- Bumped synchronized app metadata to `0.76.2`.

## [0.76.1] - 2026-07-24
### Changed
- Promoted **Exclude genres** into the six always-visible Search filters and moved the displaced rating minimum controls into **Advanced filters**.
- Matched Charts to the Search layout with **Genres** in the top-right, **Year from**, **Year to**, and **Exclude genres** on the second row, and **Limit** in **Advanced chart controls**.
- Updated hidden-control summaries and synchronized app metadata at `0.76.1`.

## [0.76.0] - 2026-07-24
### Added
- Added guided Whitespace Anomalies repair with exact affected-row before/after diffs, per-repair high-confidence labels, and an explicit warning that MusicBee TSV rows and audio tags remain unchanged.
- Added persistent Music Tools fix history in SQLite schema version 26, including repair counts, generated backup paths, timestamps, status, and the exact field changes needed for undo.
- Added one-click, conflict-aware undo that creates a fresh pre-undo database backup and restores only fields that still match the reviewed repair.

### Changed
- Reframed report-only Music Tools with source-review guidance instead of offering unsafe inferred fixes.
- Required a fresh preview before repair apply and kept the reviewed affected-row set fixed between preview and apply.
- Bumped synchronized app metadata to `0.76.0`.

## [0.75.0] - 2026-07-24
### Added
- Added six focused Settings sections: General, AI, Data & Backups, MusicBrainz, Updates, and Diagnostics.
- Added a sticky, keyboard-operable section switcher that keeps all section state mounted while showing only the selected controls.
- Added responsive section navigation that changes from one row on wide desktops to a readable three-by-two grid at the supported 1040px minimum width.

### Changed
- Moved the Settings summary into General and grouped cache, origin-country, artist-information, and overlay-sync tools under MusicBrainz.
- Reduced the default web-preview Settings height from roughly 3,580px to about 950px while preserving drafts and in-progress panel state across section changes.
- Bumped synchronized app metadata to `0.75.0`.

## [0.74.0] - 2026-07-24
### Added
- Added one contextual Luna command center with explicit Plan & filter, Ask this view, Analyze library, Build playlist, Discover outside, and Research music modes.
- Added a visible attached-context badge and mode-specific privacy boundary so users can see what Luna will receive before launching a task.
- Added one local Luna timeline that combines automatic AI snapshots with explicitly saved playlists and outside-library discoveries and reopens each item in its owning workflow.

### Changed
- Embedded Music Research inside the shared Luna panel and routed Search, Charts, Statistics, Playlist Builder, and Discovery launches through the same mental model.
- Removed duplicate inline AI snapshot histories while keeping saved playlist and discovery libraries available as explicitly managed artifacts.
- Added programmatic workspace handoffs for exact Search/Chart filters and answers, Library Analyst reports, saved playlists, and saved discovery lists.
- Bumped synchronized app metadata to `0.74.0`.

## [0.73.1] - 2026-07-24
### Fixed
- Opened genre rows from Statistics **Loved density** in the Tracks view with the genre and loved-track filters applied, using the loved-track count as the cohort result count.
- Replaced ambiguous action-dock “items” counts with explicit album or track labels and clarified that Loved Density album/track totals describe the aggregate behind the selected cohort.

### Changed
- Bumped synchronized app metadata to `0.73.1`.

## [0.73.0] - 2026-07-24
### Added
- Added a consistent action dock for actionable Statistics and Discovery cohorts with **Open in Search**, **Save view**, and **Build playlist** handoffs.
- Added operational cohort mappings for missions, heatmap cells, artists, genres, albums, decades, years, rating bands, rating progress, loved-density groups, metadata gaps, duration/track-count groups, catalog leaders, outliers, and rating events.
- Added one-click bulk **Add missing items to Wish List** for verified outside-library artist and album results.
- Added missing-metadata Search support for release year, publisher, track title, display artist, track/disc number, filename, and cover art so every metadata-coverage gap can open as a real cohort.

### Changed
- Locked Playlist Builder launches to the exact selected cohort request while still letting Luna plan targets and sequencing; users can explicitly clear the source badge before building.
- Added keyboard-operable cohort selection, focused action/request coverage, and synchronized app metadata at `0.73.0`.

## [0.72.0] - 2026-07-24
### Added
- Added a required pre-import MusicBee delta with added, changed, and removed track/album counts plus suspicious rated/loved album removals, material track-count drops, and disappearing identity metadata.
- Added durable 5,000-row staging checkpoints with TSV byte offsets and partial album aggregates, safe cancellation, restart-safe resume when the source fingerprint still matches, and stale-source protection.
- Added one-click rollback for the exact backup generated by a completed import, with the existing pre-restore safety copy retained.
- Added Rust coverage for checkpoint resume without duplicate rows and transaction rollback after a simulated final-apply failure, plus focused rendered workflow coverage.

### Changed
- Kept the active library untouched during preparation and reduced final replacement to a reviewed, staged, atomic SQLite transaction after backup creation.
- Removed the legacy direct-import Tauri command so imports cannot bypass delta review.
- Added SQLite schema version 25 import-session staging tables and synchronized app metadata at `0.72.0`.

## [0.71.0] - 2026-07-24
### Changed
- Reworked Charts into a ranking-first workflow with search, view mode, ranking, direction, limit, genre, and year controls visible while the current chart begins in the first screen at desktop and the supported 1040px minimum width.
- Consolidated chart-building and current-ranking Luna tools into one closed-by-default command area with task switching that preserves each panel's state.
- Moved built-in presets, lifecycle, MusicBrainz, scoring, completeness, column, cover-size, and export controls into a closed-by-default Advanced drawer with an active hidden-control count.
- Added focused progressive-disclosure and hidden-control summary coverage and synchronized app metadata at `0.71.0`.

## [0.70.1] - 2026-07-24
### Fixed
- Reserved header-only space for Luna and details controls whenever the contextual sidebar is collapsed or drawer-based, preventing them from covering workspace actions without narrowing metrics or tables.
- Kept the single Luna control aligned to the window edge on workspaces without useful detail content and separated both shell controls at compact widths.

### Changed
- Bumped synchronized app metadata to `0.70.1`.

## [0.70.0] - 2026-07-24
### Changed
- Reworked Search into a results-first workflow with six view-aware common filters and the album or track result table visible in the first screen at desktop and the supported 1040px minimum width.
- Consolidated Search's filter-building and current-result Luna tools into one closed-by-default command area with task switching that preserves each panel's state.
- Moved lifecycle, MusicBrainz, metadata, file, scoring, sort, row-limit, and table-column controls into a closed-by-default Advanced drawer with an active hidden-filter count.
- Added focused disclosure and filter-summary coverage and synchronized app metadata at `0.70.0`.

## [0.69.2] - 2026-07-23
### Changed
- Made the shell adaptive at 1280px and below by replacing the fixed details column with an accessible, closed-by-default overlay drawer that supports outside click, Escape, focus restoration, focus trapping, and page scroll locking.
- Reclaimed the details column automatically when a workspace has no distinct contextual content, including static duplicate panels and selection-based views without an active selection.
- Added focused layout-state coverage and synchronized app metadata at `0.69.2`.

## [0.69.1] - 2026-07-22
### Fixed
- Fixed **Albums not on MusicBrainz official list** appearing to stop at 58% on large libraries by normalizing temporary MBIDs once, restoring indexed release/status joins, batching temporary-table writes in one transaction, and materializing the expensive comparison once per request.
- Kept MusicBrainz preparation progress moving through the real work phases and added regression coverage for case-insensitive MBID matching plus indexable comparison SQL.

### Changed
- Bumped synchronized app metadata to `0.69.1`.

## [0.69.0] - 2026-07-22
### Added
- Added an **Albums not on MusicBrainz official list** validator to Tools, listing local database albums absent from pure official MusicBrainz album lists for trusted artist matches.
- Added normalized title comparison, refreshed-snapshot precedence, representative album file metadata, existing search/sort/export support, web-preview data, and focused Rust coverage.

### Changed
- Limited the inverse MusicBrainz audit to artists with trusted matches and usable official-album snapshots so unresolved or empty-cache artists are not mislabeled as missing.
- Bumped synchronized app metadata to `0.69.0`.

## [0.68.0] - 2026-07-19
### Added
- Added a responsive Genre Timeline directly below the Genre Index, with interval rows for every canonical genre's first and last release years observed in the local library.
- Added filtered earliest-start, latest-release, and longest-span summaries plus genre search, year from/to, overlap/start/end/contained range matching, minimum albums, sorting, row limits, and optional album/completeness/loved-track color encoding.
- Added keyboard-selectable timeline rows that update the existing genre albums and detail views, explicit library-coverage caveats, dark-mode styling, and focused selection/component tests.

### Changed
- Loaded the existing bounded full canonical-genre result set independently for timeline exploration while preserving the paginated Genre Index request.
- Bumped synchronized app metadata to `0.68.0`.

## [0.67.1] - 2026-07-19
### Added
- Added a fully rated album percentage column to every Genre progress row.

### Changed
- Reused the filtered Genre progress album totals for the percentage calculation, including zero-album safety and focused rendered and unit coverage.
- Bumped synchronized app metadata to `0.67.1`.

## [0.67.0] - 2026-07-19
### Added
- Added Genre progress controls for an exact dual-ended year range, oldest-first decade jumps, canonical include/exclude genre filters, and the shared `scores` group for film, TV, animation, anime, and video-game score genres.
- Added Top 12, Top 25, Top 50, Top 100, and all-genre display choices plus popularity and alphabetical sorting.

### Changed
- Genre progress now recomputes album, rating, loved-track, and score totals for the active filters and grows vertically with the selected genre count.
- Added a bounded SQLite Genre progress command, full web-preview data, focused frontend/Rust coverage, and responsive rendered QA.
- Bumped synchronized app metadata to `0.67.0`.

## [0.66.0] - 2026-07-19
### Added
- Added Year progress controls for exact from/to selection with a dual-ended slider, decade jumps, and canonical genre include/exclude filters using the shared `scores` group for film, TV, animation, anime, and video-game score genres.
- Added a fully rated album percentage column to every Year progress row.

### Changed
- Year progress now renders every selected year in oldest-first order and grows vertically with the result set instead of limiting the table to 14 years.
- Added filtered SQLite Year progress aggregation, focused frontend/Rust coverage, and a long-range web preview dataset for rendered QA.
- Bumped synchronized app metadata to `0.66.0`.

## [0.65.1] - 2026-07-19
### Fixed
- Added the shared `scores` genre-group suggestion and expansion to Completion heatmap include/exclude filters, matching Search and Charts behavior for film, TV, animation, anime, and video-game score genres.

### Changed
- Centralized the frontend score-genre group definition so Search, Charts, the web preview, and the Completion heatmap use the same members.
- Bumped synchronized app metadata to `0.65.1`.

## [0.65.0] - 2026-07-19
### Added
- Added Completion heatmap controls for Top 12, Top 25, Top 50, and Top 100 genre rows, decade jumps, exact from/to year selection with a dual-ended slider, and genre include/exclude filters.
- Added horizontally scrollable consecutive year columns with sticky genre labels, allowing custom ranges such as 1945–1959 without dropping lower-population years.

### Changed
- Ranked heatmap genres by album population inside the active year range and expanded the Discovery query from 12 genres across 16 popularity-selected years to every populated year for the library's top 100 genres.
- Bumped synchronized app metadata to `0.65.0`.

## [0.64.0] - 2026-07-19
### Added
- Added a dedicated **Wish List** workspace with separate artist and album sections, persistent SQLite storage, manual removal, and MusicBrainz links when available.
- Added one-click Wish List actions to missing albums in the selected artist's MusicBrainz Discography and to artist/album results in **Find what your library is missing**.
- Added automatic Wish List reconciliation after MusicBee imports and whenever the workspace opens, using MusicBrainz IDs and normalized local artist/album identities to remove newly acquired music.
- Added web-preview behavior plus React and Rust coverage for adding, deduplicating, listing, linking, removing, and reconciling Wish List items.

### Changed
- Added the `W` workspace shortcut and SQLite schema version 24 for persistent Wish List items.
- Bumped synchronized app metadata to `0.64.0`.

## [0.63.0] - 2026-07-17
### Added
- Added bounded follow-up questions to Search and Charts Ask Luna, with inherited query scope for references such as `Can you list the albums I haven't rated 100% yet?`.
- Added a dedicated local **Not fully rated** filter that includes both partially rated and unrated albums without rounding the condition to 100%.
- Added one-to-five-turn Search/Chart conversations to local snapshots, readable in-app restores, and Markdown exports.
- Added deterministic, interaction, SQLite boundary, persistence, and opt-in live Luna coverage for the Billboard follow-up flow.

### Changed
- Expanded explicitly requested current-view named lists from 20 to 50 rows while keeping grouped values capped at 20 and all file paths, filenames, and database contents local.
- Ask Luna clears a completed direct-answer prompt and immediately offers a follow-up field while keeping the prior questions and answers visible.
- Bumped synchronized app metadata to `0.63.0`.

## [0.62.0] - 2026-07-17
### Added
- Added direct answer intent to Search and Charts Ask Luna, so count, comparison, total, average, summary, and similar questions automatically apply their local cohort filters and run the bounded current-view answer flow in one submission.
- Added combined Search/Chart snapshots and Markdown exports that retain the exact direct answer alongside its original prompt, compiled local request, model usage, and recorded library state.
- Added deterministic, interaction, persistence, and opt-in live Luna coverage for multi-part Billboard rating-progress questions.

### Fixed
- Opened direct Ask Luna answers immediately instead of showing only `Applied · saved` until the new snapshot was clicked.
- Kept comparison fields out of the cohort filters, preventing a question about fully rated versus remaining albums from filtering away the unfinished group.
- Defined `left to rate` and `left to finish` as partially rated plus unrated albums, so Luna reports the requested combined remainder instead of only its interpretation or separate components.

### Changed
- Search and Chart query plans now explicitly distinguish filter intent from answer intent while remaining backward-compatible with existing saved snapshots.
- Bumped synchronized app metadata to `0.62.0`.

## [0.61.0] - 2026-07-17
### Added
- Added a readable in-app document when reopening Ask Luna Search and Chart snapshots, including the original request, interpretation, active filters, applied view/sort limits, chart setup, and recorded library state.
- Added automatic absolute-path copying after every successful file export, with a compact filename, explicit `Path copied` confirmation, and an in-place retry when clipboard writing is unavailable.
- Added a least-privilege Tauri clipboard integration that can write exported paths but cannot read clipboard contents.

### Changed
- Export success messages no longer expose long, obscured paths as their primary text; the full path remains available in the tooltip and clipboard.
- Preserved the exact submitted prompt/question for Search/Chart and current-view Markdown exports even if the visible input is edited afterward.
- Bumped synchronized app metadata to `0.61.0`.

## [0.60.0] - 2026-07-17
### Added
- Added automatic local snapshot history for Music Research conversations, including the selected page context, exact Markdown answers, citations, tool disclosures, token usage, and the latest five exchanges.
- Added one-click Markdown export to Ask Luna Search/Charts, Ask about this view, Library analyst, Music Research, Playlist Builder, and outside-library Discovery, including reopened snapshots and saved playlists/discovery lists.
- Added safe GitHub-flavored Markdown rendering for Music Research headings, emphasis, lists, tables, quotations, code, and HTTPS links while ignoring raw HTML and preventing remote image loading.
- Added frontend and Rust coverage for Markdown rendering, exact snapshot reopen/delete/export behavior, export validation, and newline normalization.

### Changed
- Reopening a Music Research snapshot restores its exact context and bounded conversation without calling Luna or spending tokens.
- Bumped synchronized app metadata to `0.60.0`.

## [0.59.0] - 2026-07-17
### Added
- Added a fixed global Luna button that stays visible in the top-right corner whether the details sidebar is open or hidden and opens a compact Music Research conversation from every workspace.
- Added selected-album, selected-artist, and selected-genre context with contextual starter questions; Search and Charts intentionally open in general-research mode instead of inheriting their separate Ask Luna state.
- Added Responses API web search with visible HTTPS citations plus a strict local `inspect_selected_library_context` tool that can share only a selected entity's summary and at most 20 relevant track or album names.
- Added bounded in-memory follow-up history, automatic conversation reset when the workspace or selection changes, explicit clear/close controls, and token, web-search, and local-inspection disclosures.
- Added frontend, Rust contract, SQLite privacy-boundary, opt-in live Luna, and rendered collapsed-sidebar coverage for Music Research.

### Changed
- Reserved top-right workspace space when the details sidebar is hidden so the fixed Luna and sidebar controls remain accessible without covering page actions.
- Bumped synchronized app metadata to `0.59.0`.

## [0.58.2] - 2026-07-17
### Fixed
- Allowed Playlist Builder track candidates to sort by their album's effective rating, so requests such as `Discover unrated deep cuts from highly rated albums` no longer fail validation.
- Restricted the strict playlist response schema to executable track sort fields and added deterministic plus opt-in live coverage for the reported request.
- Included the rejected sort field in validation errors to make any future planner-contract mismatch diagnosable without exposing library data.

### Changed
- Bumped synchronized app metadata to `0.58.2`.

## [0.58.1] - 2026-07-16
### Added
- Added track year, numeric rating when available, and a loved-heart indicator to every Playlist Builder draft and reopened saved playlist.

### Changed
- Kept playlist metadata visible in the compact responsive row layout while preserving fixed space for duration and reorder/remove controls.
- Bumped synchronized app metadata to `0.58.1`.

## [0.58.0] - 2026-07-16
### Added
- Added an outside-library Discovery panel for natural-language artist, album, and song requests, including explicit count, release/formation-year interpretation, genre, country, and keyword recipes from Luna.
- Added one-request bounded MusicBrainz artist, release-group, and recording searches with visible source evidence and HTTPS links to the verified catalog records.
- Added a process-wide 1.1-second MusicBrainz request-start gate so repeated Discovery searches respect the catalog service's per-IP request-rate guidance.
- Added local SQLite ownership exclusion using MusicBrainz IDs where available plus normalized artist, artist/album, and artist/song identities; no library rows or owned-name lists are sent to Luna or MusicBrainz.
- Added SQLite schema version 23 for explicitly saved Discovery lists containing the exact verified result order, recipe, evidence, and source library import/count state so lists reopen without AI or catalog calls.
- Added web-preview artist/album/song fixtures, React save/reopen interaction coverage, Rust recipe/schema/ownership/persistence tests, and opt-in live Luna and MusicBrainz contract tests.

### Changed
- Expanded the external-link allowlist from MusicBrainz artist pages to artist, release-group, and recording pages while retaining the HTTPS and hostname restrictions.
- Bumped synchronized app metadata to `0.58.0`.

## [0.57.2] - 2026-07-16
### Fixed
- Kept playlist row duration and up, down, and remove controls in their intended columns when a track is not loved, preventing the action buttons from being clipped by the review panel.
- Added an unloved-track regression state to the web preview and Playlist Builder interaction coverage.

### Changed
- Bumped synchronized app metadata to `0.57.2`.

## [0.57.1] - 2026-07-16
### Added
- Added an amber download badge to the Windows taskbar icon and app system tray icon while a newer signed app version is known to be available.
- Added an always-available system tray icon whose tooltip names the available version and whose left-click restores and focuses the main window.
- Added deterministic icon-artwork coverage for the transparent taskbar overlay and non-mutating tray-icon badge composition.

### Changed
- Kept the update badge visible through later checks or install progress until a successful check confirms that no update is available.
- Enabled the scoped Tauri tray and window-icon capabilities required for runtime update indicators.
- Bumped synchronized app metadata to `0.57.1`.

## [0.57.0] - 2026-07-16
### Added
- Added a dedicated Playlist Builder workspace where Luna converts a natural-language request into a strict bounded track-filter recipe and local SQLite selects the actual tracks.
- Added ranked, variety, discovery, and random selection strategies, duration/track targets, per-artist and per-album repeat caps, a 500-candidate ceiling, and a 200-track result ceiling.
- Added review-first draft controls for renaming, reordering, and removing tracks plus explicit UTF-8 M3U8 export using local file paths.
- Added SQLite schema version 22 with exact ordered saved playlists, their Luna recipe, and source library import/count state so playlists can reopen, update, delete, and participate in normal backups without another AI call.
- Added strict recipe/schema tests, local-selection and saved-playlist round-trip tests, M3U8 coverage, a live Luna contract test, and Playlist workspace interaction coverage.

### Changed
- Kept track, album, artist, filename, and path rows out of Playlist Builder model context; only the user's request is sent to Luna and local rows remain inside SQLite/the desktop UI.
- Added `P` as the Playlist workspace shortcut without changing the established numbered workspace shortcuts.
- Bumped synchronized app metadata to `0.57.0`.

## [0.56.1] - 2026-07-16
### Fixed
- Changed Library analyst useful-next-question buttons to run the selected follow-up immediately instead of only copying it into the Focus question field.
- Cleared the Focus question after a manual or suggested analysis starts while preserving the submitted question in Luna's request and the saved snapshot.
- Disabled follow-up buttons while an analysis is running to prevent duplicate Luna requests and snapshots.
- Added React regression coverage for the automatic follow-up analysis and snapshot flow.

### Changed
- Bumped synchronized app metadata to `0.56.1`.

## [0.56.0] - 2026-07-16
### Added
- Added automatic local snapshot history for Ask Luna Search and Charts queries, Ask about this view answers, and Statistics Library analyst reports.
- Added one-click reopening without another OpenAI request, including reapplying saved Search/Chart filters, restoring exact current-view answers and analyst narratives, and deleting individual snapshots.
- Added SQLite schema version 21 with typed snapshot payloads, creation timestamps, and the source library import/count state for historical context.
- Added React restore-flow coverage and Rust migration, validation, round-trip, filtering, and deletion coverage for Luna snapshots.

### Changed
- Changed successful Luna filter compilations and analyst reports to save automatically in the local app database and therefore participate in normal SQLite backups.
- Clarified that reopened Search/Chart snapshots rerun the stored filters against the current library, while analyst snapshots preserve the report produced from the recorded library state.
- Bumped synchronized app metadata to `0.56.0`.

## [0.55.0] - 2026-07-16
### Added
- Added a Statistics Library analyst with Overview, Rating backlog, Taste profile, Catalog balance, and Metadata health lenses plus an optional focus question.
- Added a strict `inspect_library_profile` Luna function tool that selects one to four compact local aggregate sections and a strict typed report with evidence, interpretation, and useful next questions.
- Added per-report disclosure of profile sections, aggregate points, combined input/cached/output token usage, and the zero-name privacy boundary.
- Added Rust projection/privacy/schema tests, a live two-request Luna contract test, React interaction coverage, and rendered desktop/mobile QA.

### Changed
- Reused the established Statistics calculations for collection-wide AI analysis instead of creating a second analytics system or sending the Statistics payload wholesale.
- Kept Library analyst reports stateless and excluded raw rows, album/track/artist names, paths, filenames, covers, saved objects, source paths, and arbitrary SQL results from model context.
- Bumped synchronized app metadata to `0.55.0`.

## [0.54.0] - 2026-07-16
### Added
- Added Ask about this view panels to Search and Charts for questions about the active filtered album or track results.
- Added a strict `inspect_current_view` Luna function tool backed by exact local SQLite overviews, bounded groups, and lists capped at 20 names.
- Added per-answer disclosure of matching rows, local analysis count, names shared, and combined input/cached/output token usage.
- Added Rust, React, live-model, desktop, and mobile coverage for the bounded current-view question flow.

### Changed
- Changed the AI privacy boundary to distinguish row-free filter compilation from explicit current-view questions, which can share only the requested compact aggregates, groups, or bounded names while excluding paths and filenames.
- Kept current-view questions stateless and limited to one strict tool call with one to three analyses to bound cost and context.
- Bumped synchronized app metadata to `0.54.0`.

## [0.53.2] - 2026-07-16
### Added
- Added true local random ordering for Search, including a visible Random sort option and SQLite `RANDOM()` execution without sending library rows to Luna.
- Added deterministic and live-model coverage for random unrated albums and random albums from Swedish musicians.

### Fixed
- Fixed natural-language requests such as `10 random albums from 1989 that I haven't rated yet` by giving Luna a typed missing-fields array whose accepted values match the app's filter vocabulary.
- Changed unrated phrases to compile to the existing missing-rating filter instead of an unsupported field, zero rating, or completeness range.

### Changed
- Bumped synchronized app metadata to `0.53.2`.

## [0.53.1] - 2026-07-16
### Fixed
- Fixed Ask Luna numeric ranges such as `artists who died between 1985 and 1989` by replacing nullable generic conditions with typed Structured Output groups whose numeric values and range endpoints are required.
- Added regression coverage for artist death-year ranges and live-model coverage for both the reported prompt and the original AOR query.

### Changed
- Changed death-year and dissolution-year ranges to activate their corresponding lifecycle filters automatically.
- Bumped synchronized app metadata to `0.53.1`.

## [0.53.0] - 2026-07-16
### Added
- Added Ask Luna panels to Search and Charts using `gpt-5.6-luna`, strict Structured Outputs, and the existing local browse/chart request types.
- Added secure OpenAI key management in Settings backed by Windows Credential Manager, including connection testing, replacement, removal, and a debug-only `OPENAI_API_KEY` fallback.
- Added per-query input, cached-input, and output token reporting plus Rust and React coverage for the natural-language query flow.

### Changed
- Changed natural-language queries to send only the user's request, target workspace, and fixed query schema to OpenAI; validated filters are executed against local SQLite without sending library rows.
- Added `.env` and `.env.*` to `.gitignore` and the release/security guard while preserving a keyless `.env.example` path.
- Bumped synchronized app metadata to `0.53.0`.

## [0.52.0] - 2026-07-10
### Added
- Added accessible Local albums, Artist info, MusicBrainz discography, and Cover view tabs to the selected-artist details area, including keyboard navigation.
- Added focused frontend coverage for artist tab selection, keyboard behavior, and deferred-request routing.

### Changed
- Changed Artists so Local albums is the default tab and MusicBrainz plus cover-track work starts only after its corresponding tab is selected.
- Changed artist selection to return the detail area to Local albums and discard deferred data from the previously selected artist.
- Bumped synchronized app metadata to `0.52.0`.

## [0.51.0] - 2026-07-09
### Added
- Added Vitest, React Testing Library, jest-dom, and jsdom with focused coverage for browse request creation/serialization, saved search/chart normalization, settings normalization, workspace navigation/shortcuts, and MusicBrainz review-state rendering.
- Added focused Search, Artists, and Settings workspace presentation components without introducing a global state library.
- Added SQLite schema version 20 to migrate the legacy developer-specific MusicBrainz overlay-sync default to an unconfigured portable state.

### Changed
- Split frontend backend responsibilities into Tauri client wrappers, web-preview fixtures/mock state, and shared normalization helpers.
- Split Rust migration helpers, settings persistence/normalization, and database backup/restore behavior into focused `src-tauri/src/db/` modules while preserving command payloads.
- Updated the full local check to run frontend tests and `cargo check` in addition to security checks, the TypeScript/Vite build, and Rust tests.
- Bumped synchronized app metadata to `0.51.0`.

### Fixed
- Fixed workspace navigation so a newly selected workspace opens at the top.
- Removed the hardcoded `C:\Users\jtill\OneDrive\_musicbackup\musicbrainz-overlay-sync.sqlite3` default; manual and automatic overlay sync now require a user-configured path.

## [0.50.0] - 2026-07-09
### Added
- Added Search and Charts filters for MusicBrainz artist type, gender, born/founded year ranges, dead/dissolved status, and died/dissolved year ranges.
- Added Rust coverage for MusicBrainz artist-info browse filters.

### Changed
- Bumped synchronized app metadata to `0.50.0`.

## [0.49.0] - 2026-07-09
### Added
- Added a selected-artist MusicBrainz Artist Info box above Discography with MBID review/linking, manual MBID entry, Origin Country editing, and imported type, gender, sort name, life-span, and begin/end area details.

### Changed
- Changed the selected-artist MusicBrainz Update action to persist artist-info rows from the live MusicBrainz artist payload alongside refreshed release groups and Origin Country.
- Moved selected-artist MBID and Origin Country controls out of MusicBrainz Discography so the discography panel focuses on release scope and exports.
- Bumped synchronized app metadata to `0.49.0`.

## [0.48.0] - 2026-07-08
### Added
- Added a Settings MusicBrainz Artist Information import tool with preview, import, cancel/resume behavior, live progress counters, recent activity, and a searchable report for artist type, gender, born/founded, and died/dissolved data.
- Added SQLite schema version 19 with app-owned MusicBrainz artist-info rows and artist-info import-run logging.
- Added web-preview mock artist-info rows for David Bowie, The Chordettes, Def Leppard, and Madonna.
- Added Rust coverage for MusicBrainz artist-info life-span extraction and verified-link artist-info imports.

### Changed
- Bumped synchronized app metadata to `0.48.0`.

## [0.47.0] - 2026-07-08
### Added
- Added global number-key navigation shortcuts: `1` through `9` open Search through Imports in sidebar order, and `0` opens Settings while preserving normal typing in editable controls.

### Changed
- Bumped synchronized app metadata to `0.47.0`.

## [0.46.1] - 2026-07-08
### Fixed
- Fixed Artist MusicBrainz Origin Country suggestions so code-only country rows display derived country names, such as `AE - United Arab Emirates`, and choosing a known code auto-fills the matching country name.

### Changed
- Bumped synchronized app metadata to `0.46.1`.

## [0.46.0] - 2026-07-08
### Added
- Added a Billboard table-column option to Search, enabled by default for album and track result tables.

### Changed
- Changed Charts table rows to use the dedicated Billboard column by default instead of also showing the inline album-title Billboard badge.
- Bumped synchronized app metadata to `0.46.0`.

## [0.45.0] - 2026-07-08
### Added
- Added bundled SVG country flags from `flag-icons` for Origin Country displays across Search, Charts, Albums, Artists, MusicBrainz review panels, filter chips, and country suggestions.
- Added a Settings preference to render Origin Countries as flag plus country name, country name only, or flag only.
- Added SQLite schema version 18 with a persisted `country_flag_display` app setting.

### Changed
- Bumped synchronized app metadata to `0.45.0`.

## [0.44.2] - 2026-07-08
### Fixed
- Fixed Origin Countries include/exclude inputs and active filter chips to show known country codes with names, such as `RO - Romania`, while keeping saved filters keyed by two-letter codes.

### Changed
- Bumped synchronized app metadata to `0.44.2`.

## [0.44.1] - 2026-07-08
### Fixed
- Fixed Origin Country labels so MusicBrainz city/raw-area details such as `Indonesia (Jakarta)` and `Norway (Oslo)` display and update as country names only.
- Fixed MusicBrainz artist origin-country saves to strip trailing town parentheticals from stored country names.

### Changed
- Bumped synchronized app metadata to `0.44.1`.

## [0.44.0] - 2026-07-08
### Added
- Added Search and Charts Exclude origin countries filters backed by the shared browse request model and SQLite country joins.
- Added token-aware live Origin Country suggestions so comma-separated country filters keep suggesting matches after the first country.

### Changed
- Bumped synchronized app metadata to `0.44.0`.

## [0.43.0] - 2026-07-08
### Added
- Added selected-artist Origin Country refresh to the Artist MusicBrainz Update action, saving MusicBrainz artist country/area data into the app-owned origin tables.
- Added manual Origin Country code/name saves in the Artist MusicBrainz panel, with immediate Artist page refresh and Rust coverage for manual origin persistence.

### Changed
- Bumped synchronized app metadata to `0.43.0`.

## [0.42.3] - 2026-07-08
### Changed
- Origin Countries import now trusts attached or cached MusicBrainz MBIDs even when the cache mapping is duplicate-heavy, leaving later corrections to the Artist review flow.
- Bumped synchronized app metadata to `0.42.3`.

## [0.42.2] - 2026-07-08
### Added
- Added a filterable MusicBrainz Origin Countries coverage report in Settings for skipped, unresolved, eligible, imported, and all preview rows.

### Fixed
- Fixed Origin Countries preview/import eligibility so exact cache matches with large release-group counts are no longer skipped solely for having broad discographies.

### Changed
- Bumped synchronized app metadata to `0.42.2`.

## [0.42.1] - 2026-07-07
### Added
- Added live MusicBrainz Origin Countries import progress with done/left/succeeded/skipped/unresolved/failed counters and a recent activity log in Settings.
- Added a web-preview simulation for the Origin Countries progress stream.

### Changed
- Bumped synchronized app metadata to `0.42.1`.

## [0.42.0] - 2026-07-07
### Added
- Added SQLite schema version 17 with app-owned MusicBrainz origin-country tables and import-run logging.
- Added Settings preview/import/cancel workflow for MusicBrainz artist Origin Country enrichment.
- Added Search and Charts Origin Country and missing-origin filters, local browse joins, optional columns, and exports.
- Added origin-country display for Search, Albums, Artists, Charts, and web-preview mock states.
- Added Rust coverage for schema migration, country derivation, suspect-link skipping, manual override precedence, browse filtering, and filter serialization defaults.

### Changed
- Bumped synchronized app metadata to `0.42.0`.
- Documented the remaining sync gap for reviewed/manual Origin Country overlay rows; local import, display, filtering, and export behavior is complete.

## [0.41.0] - 2026-07-07
### Added
- Added Album rating min/max and Loved max filters to Charts.
- Added a Loved max filter to Search, including exact track loved filtering in web preview mode.

### Changed
- Bumped synchronized app metadata to `0.41.0`.

## [0.40.0] - 2026-07-07
### Added
- Added Search export controls for adding IDs, cover metadata, and representative album filename/path columns to exported result files.
- Added Rust coverage for optional album file columns in Search exports.

### Changed
- Bumped synchronized app metadata to `0.40.0`.

## [0.39.1] - 2026-07-06
### Fixed
- Fixed selected-artist fuzzy MusicBrainz candidate suggestions so they start at the SPEC-defined 85/100 confidence gate instead of 68/100.

### Changed
- Bumped synchronized app metadata to `0.39.1`.

## [0.39.0] - 2026-07-06
### Added
- Added a High-confidence missing MusicBrainz albums validator in Tools that reports collection-wide pure official MusicBrainz album gaps from trusted artist matches.
- Added Rust coverage for cache-backed missing albums, suspect cache mapping exclusion, and verified refreshed overlay release groups in the new collection report.

### Changed
- Bumped synchronized app metadata to `0.39.0`.

## [0.38.0] - 2026-07-06
### Added
- Added an Artists without MusicBrainz data validator in Tools that compares local album artists against the configured `musicbrainz_cache.db` and app-owned verified/refreshed MusicBrainz overlay rows.
- Added Rust coverage for missing MusicBrainz artist rows, normalized cache-name matches, and verified overlay release-group matches.

### Changed
- Tools now supports artist-scoped validators with affected-artist labels in the index, issue table, and detail panel.
- Bumped synchronized app metadata to `0.38.0`.

## [0.37.2] - 2026-07-06
### Added
- Added a Save paths action in Imports so custom TSV, cover-art, Billboard album, and Billboard singles source paths persist across app restarts.
- Added SQLite schema version 16 with persisted Imports workspace source paths.

### Changed
- Bumped synchronized app metadata to `0.37.2`.

## [0.37.1] - 2026-07-06
### Fixed
- Fixed release asset preparation so installer filenames are normalized before upload and the updater `latest.json` URL matches the published GitHub Release asset.

### Changed
- Bumped synchronized app metadata to `0.37.1`.

## [0.37.0] - 2026-07-06
### Added
- Added Tauri in-app update checks on startup, from Settings with a manual Check now button, and on a configurable automatic interval in minutes.
- Added an in-app update banner with Update now, signed updater download/install progress, and automatic app relaunch after installation.
- Added SQLite schema version 15 with persisted app update auto-check settings.
- Added Tauri updater/process plugins, signed updater artifact generation, GitHub Release `latest.json` manifest preparation, and release workflow signing-secret checks.

### Changed
- Release automation now uploads installer assets, updater signature assets, and the updater `latest.json` manifest.
- Bumped synchronized app metadata to `0.37.0`.

## [0.36.2] - 2026-07-06
### Fixed
- Fixed Windows release builds so launching the installed app opens only the desktop window and no persistent terminal window.

### Changed
- Bumped synchronized app metadata to `0.36.2`.

## [0.36.1] - 2026-07-06
### Fixed
- Updated GitHub Actions official action pins to current major versions to avoid deprecated Node.js action runtime warnings.

### Changed
- Bumped synchronized app metadata to `0.36.1`.

## [0.36.0] - 2026-07-06
### Added
- Added GitHub Actions CI for pushes and pull requests that runs the release/security guard, frontend build, and Rust tests on Windows.
- Added a version-triggered GitHub release workflow that builds Tauri Windows installers when the package version changes on `master`, extracts the matching changelog section, creates a `v<version>` GitHub Release, and uploads `.exe` and `.msi` installer assets.
- Added release helper scripts for detecting package version changes and extracting release notes from `CHANGELOG.md`.

### Changed
- Documented the Phase 26 release automation workflow.
- Bumped synchronized app metadata to `0.36.0`.

## [0.35.4] - 2026-07-06
### Fixed
- Fixed Settings saves so the MusicBrainz overlay Auto minutes value is preserved after blur or Enter even when another settings save is still finishing.

### Changed
- Bumped synchronized app metadata to `0.35.4`.

## [0.35.3] - 2026-07-06
### Fixed
- Fixed the Settings MusicBrainz overlay Auto minutes field so typing is not interrupted by saving on every keystroke; the value now saves on blur or Enter.

### Changed
- Bumped synchronized app metadata to `0.35.3`.

## [0.35.2] - 2026-07-06
### Fixed
- Fixed MusicBrainz overlay autosync so missing or invalid autosync settings are treated as disabled instead of creating a zero-delay sync loop.
- Stopped background autosync from holding the manual Sync button in the syncing state or logging no-op runs.

### Changed
- Bumped synchronized app metadata to `0.35.2`.

## [0.35.1] - 2026-07-06
### Fixed
- Fixed Settings MusicBrainz overlay sync saves so older cached settings without the new sync path field fall back to the default path instead of crashing.

### Changed
- Bumped synchronized app metadata to `0.35.1`.

## [0.35.0] - 2026-07-06
### Added
- Added MusicBrainz overlay sync through `C:\Users\jtill\OneDrive\_musicbackup\musicbrainz-overlay-sync.sqlite3` so app-owned artist links, release decisions, release-status cache rows, and refreshed release-group overlays can move between machines without syncing the main app database.
- Added SQLite schema version 14 with MusicBrainz overlay sync settings, artist-link tombstones, release-decision tombstones, and a local sync log.
- Added Settings controls for manual MusicBrainz overlay sync, autosync interval in minutes, and recent sync log entries with import/export counts.
- Added Rust coverage for shared overlay row copying and unlink tombstone application.

### Changed
- MusicBrainz verify, ignore, unlink, not-in-scope/include, and selected-artist refresh actions now run overlay sync after saving local app-owned rows.
- Bumped synchronized app metadata to `0.35.0`.

## [0.34.0] - 2026-07-06
### Added
- Added a selected-artist MusicBrainz update action that fetches release groups from MusicBrainz by the reviewed MBID and reloads the Artist MusicBrainz panel.
- Added SQLite schema version 13 with an app-owned `musicbrainz_artist_release_groups` overlay table so refreshed artist release groups do not mutate the recovered `musicbrainz_cache.db`.
- Added source/timestamp indicators for selected-artist MusicBrainz release groups and Rust coverage for overlay rows overriding stale cache rows.

### Changed
- Bumped synchronized app metadata to `0.34.0`.

## [0.33.0] - 2026-07-06
### Added
- Added CSV/XLSX export for the currently visible selected-artist MusicBrainz owned/missing album rows.
- Added MusicBrainz artist export columns for status, year, MusicBrainz title, local match, confidence, release/artist MBIDs and links, match method, cached name, and artist-link trust state.
- Added Rust coverage for excluding hidden MusicBrainz rows from selected-artist export tables.

### Changed
- Bumped synchronized app metadata to `0.33.0`.

## [0.32.0] - 2026-07-06
### Added
- Added selected-artist MusicBrainz candidate review rows for unmatched artists using fuzzy local `artist_cache` matching.
- Added candidate review rows for suspect MusicBrainz cache matches using alternate cached names and fuzzy alternate MBIDs.
- Added Rust coverage for fuzzy candidate generation and suspect-match alternate cached-name candidates.

### Changed
- Candidate rows in the Artists MusicBrainz panel can now be saved as verified `musicbrainz_artist_links` rows.
- Bumped synchronized app metadata to `0.32.0`.

## [0.31.4] - 2026-07-06
### Fixed
- Fixed MusicBee TSV imports so date-like `Year` and `Release Year` values such as `2019-06-28` are stored as canonical years such as `2019` instead of empty database years.

### Changed
- Bumped synchronized app metadata to `0.31.4`.

## [0.31.3] - 2026-07-06
### Fixed
- Fixed desktop startup so the main window restores the last saved position, size, and maximized state when the app is reopened.

### Changed
- Bumped synchronized app metadata to `0.31.3`.

## [0.31.2] - 2026-07-06
### Fixed
- Fixed artist grouping so common Unicode dash variants in album artist names collapse to the same artist key, preventing visually identical artists such as The All-American Rejects from splitting in Artists, Search filters, Discovery, Music Tools, and MusicBrainz local-album matching.
- Inferred Album Artist from Display Artist during import when an album has blank Album Artist values and exactly one normalized Display Artist, while leaving mixed-artist albums uninferred.

### Changed
- Bumped synchronized app metadata to `0.31.2`.

## [0.31.1] - 2026-07-06
### Fixed
- Fixed selected-artist MusicBrainz MBID links so they open the matched artist page in the system default web browser from the Tauri desktop app.

### Changed
- Added the Tauri opener plugin with an explicit main-window permission and bumped synchronized app metadata to `0.31.1`.

## [0.31.0] - 2026-07-05
### Added
- Added MusicBrainz artist match review controls in Artists with Verify, Ignore, Unlink, and manual MBID correction actions.
- Added a Tauri command for persisting selected-artist MusicBrainz match decisions in the app-owned `musicbrainz_artist_links` table.
- Added Rust coverage for ignored artist suppression and manual MusicBrainz artist-link decisions.

### Changed
- Verified MusicBrainz artist links now override raw cache lookup, and ignored artist links suppress selected-artist MusicBrainz album rows.
- Bumped synchronized app metadata to `0.31.0`.

## [0.30.3] - 2026-07-05
### Changed
- Hid excluded MusicBrainz release rows from the selected-artist owned/missing table and renamed the summary count to `Filtered`.
- Bumped synchronized app metadata to `0.30.3`.

## [0.30.2] - 2026-07-05
### Fixed
- Excluded MusicBrainz release groups with no official releases from selected-artist missing-album counts after app-owned official-status verification, fixing bootleg-only rows such as Def Leppard's `Yeah! Unfinished and Unreleased` and `Retromania`.

### Added
- Added SQLite schema version 12 with an app-owned MusicBrainz release-status cache.
- Added bounded MusicBrainz release-status verification for selected artists when the local app status cache is missing.
- Added Rust coverage for automatic non-official MusicBrainz release-group exclusion.

### Changed
- Bumped synchronized app metadata to `0.30.2`.

## [0.30.1] - 2026-07-05
### Added
- Added MusicBrainz release not-in-scope controls in Artists so cache-only bootlegs or other out-of-scope rows can be excluded from missing counts and restored later.
- Added a Tauri command for persisting MusicBrainz release decisions in the app-owned `musicbrainz_release_decisions` table.
- Added Rust coverage for excluding release decisions from MusicBrainz missing-album counts.

### Changed
- Bumped synchronized app metadata to `0.30.1`.

## [0.30.0] - 2026-07-05
### Added
- Added a MusicBrainz Discography panel in Artists for the selected artist, showing cache state, suspect mapping warnings, pure official album counts, owned/missing totals, completion, and release rows.
- Added a read-only Tauri MusicBrainz artist discography command that matches verified app-owned artist links first, then exact and normalized cache names, and compares pure official album release groups against local artist albums.
- Added web-preview MusicBrainz artist discography mock data for frontend layout work without a local cache.
- Added Rust coverage for deterministic owned/missing MusicBrainz comparison and suspicious artist mapping warnings.

### Changed
- Bumped synchronized app metadata to `0.30.0`.

## [0.29.0] - 2026-07-05
### Added
- Added a MusicBrainz Cache panel in Settings for saving and checking the local `MusicBrainz/musicbrainz_cache.db` path.
- Added a read-only Tauri MusicBrainz cache status command that validates the cache schema and reports counts, year/date ranges, and suspicious artist mapping examples.
- Added SQLite schema version 11 with a persisted MusicBrainz cache path plus app-owned artist-link and release-decision tables for later verified MusicBrainz matching.
- Added web-preview MusicBrainz cache status data for frontend layout work without a local cache.

### Changed
- Updated release/security checks to require `MusicBrainz/` to remain ignored by git.
- Bumped synchronized app metadata to `0.29.0`.

## [0.28.1] - 2026-07-05
### Changed
- Expanded the MusicBrainz roadmap in `SPEC.md` with the local cache strategy, cache quality checks, app-owned verification/ignore decisions, and explicit artist refresh guidance.
- Ignored the local `MusicBrainz/` cache folder so large MusicBrainz databases and backups stay out of git.

## [0.28.0] - 2026-07-04
### Added
- Added `npm run security:check`, `npm run check`, and `npm run release:check` for release/security verification.
- Added a release/security guard that checks CSP hardening, inline HTML restrictions, explicit Tauri capabilities, ignored local data, and version alignment across package, Tauri, and Cargo metadata.

### Changed
- Enabled explicit Tauri production and development CSP values instead of leaving CSP disabled.
- Moved startup theme bootstrapping out of inline HTML and into the bundled TypeScript entrypoint.
- Synced the app version across `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`.

## [0.27.0] - 2026-07-04
### Added
- Added an on-demand Performance Proof panel in Settings that runs representative Search, Charts, Music Tools, Statistics, and Discovery probes against the active SQLite database and reports timings, counts, and sampled query details.
- Added a Tauri performance probe command plus Rust coverage for the structured diagnostics report.

## [0.26.0] - 2026-07-04
### Added
- Added the first Music Tools fix action for Whitespace Anomalies, with preview/apply controls that compact visible track metadata rows and affected album display fields.
- Added pre-fix SQLite safety backups for desktop Music Tools apply actions and a Rust test covering preview, apply, and validator cleanup behavior.

### Changed
- Expanded Whitespace Anomalies detection to include raw genre and file path whitespace so it matches the fields cleaned by the fix action.

## [0.25.0] - 2026-07-04
### Added
- Added database backup inventory and restore support in Settings, including schema validation, restore confirmation, success/failure messaging, and a pre-restore safety backup before replacing the active SQLite database.
- Added Rust backup lifecycle tests for metadata-enriched backup listing, backup path validation, and restore behavior.

## [0.24.4] - 2026-07-04
### Changed
- Reworked `SPEC.md` into a living product spec and roadmap covering current capabilities, data contracts, architecture boundaries, phase history, and Now/Next/Later planning.
- Updated the README roadmap section to point to the living spec instead of duplicating a stale short roadmap.

## [0.24.3] - 2026-07-04
### Changed
- Split frontend app constants, request factories, chart presets, display helpers, genre suggestion logic, and input helpers out of `App.tsx` into focused `src/app` modules.

## [0.24.2] - 2026-07-04
### Fixed
- Fixed Windows Rust unit tests for the Tauri app by excluding desktop-only Tauri/Wry command glue from lib test builds, avoiding the Common Controls v6 loader failure that surfaced as `STATUS_ENTRYPOINT_NOT_FOUND`.

## [0.24.1] - 2026-07-03
### Fixed
- Fixed upgrades from existing databases so the Billboard singles rank index is created only after the new track columns are added.

## [0.24.0] - 2026-07-03
### Added
- Added Billboard year-end singles CSV imports from `CSV_SINGLES/`, matching `Yearly Rank`, `Artist`, optional `Featured`, and `Track` against library track display artists and titles.
- Added track-level Billboard singles rank/year fields, Search track badges, Single Billboard sorting and min/max filters, export columns, and a Missing Billboard Singles tool backed by persisted singles chart rows.

### Changed
- Local `CSV_SINGLES/` chart data is now ignored by git and Vite file watching alongside the existing album `CSV/` folder.

## [0.23.2] - 2026-07-01
### Fixed
- Fixed Missing Billboard Albums to collapse overlapping chart-year entries for the same imported Billboard artist/title and keep only the earliest year in the tool results.

## [0.23.1] - 2026-07-01
### Fixed
- Fixed Missing Billboard Albums so selecting it prepares comparison rows from the default `CSV/` folder when the new chart-entry table is empty, making upgraded databases work without a separate manual re-import first.
- Clarified the Missing Billboard Albums empty state when no rows are returned.

## [0.23.0] - 2026-07-01
### Added
- Added a Missing Billboard Albums tool that lists imported Billboard chart rows not linked to any library album, with filtering, sorting, pagination, and existing Music Tools exports.
- Persisted imported Billboard chart rows in SQLite so missing Billboard albums can be compared from the database after running the Billboard import.

## [0.22.4] - 2026-07-01
### Fixed
- Fixed Charts grid album cards so Billboard badges always render below the artist line and above the ranking metric, preventing long title rows from making individual cards taller.

## [0.22.3] - 2026-07-01
### Fixed
- Fixed Charts grid cards so long album titles, artist names, cover art, and Billboard badges stay contained within each album tile.

## [0.22.2] - 2026-07-01
### Fixed
- Fixed Billboard CSV matching so library artists and albums with diacritics can match plain ASCII chart text such as `Mötley Crüe` to `MOTLEY CRUE`.

## [0.22.1] - 2026-07-01
### Fixed
- Fixed upgrades from existing databases so the Billboard rank index is created only after the new album columns are added.

## [0.22.0] - 2026-07-01
### Added
- Added Billboard year-end CSV imports from the `CSV/` folder, storing each matched album's best year-end rank and chart year.
- Added Billboard badges, filters, sorting, chart ranking support, chart columns, detail-panel display, and exports for album rows across the app.

### Changed
- Ignored local Billboard CSV data in git and Vite file watching alongside the MusicBee TSV and cover archive.

## [0.21.0] - 2026-06-30
### Added
- Added an Artist page album cover board with clickable covers and inline track detail showing rating stars, loved status, and clock time.

## [0.20.0] - 2026-06-30
### Added
- Added direct export controls to the Music Tools issue result panel for CSV, TSV, XLSX, JSON, and TXT exports.

### Changed
- Music Tools exports now preserve the active validator, text filter, and sort order from the visible issue result set.

## [0.19.0] - 2026-06-30
### Added
- Added a Music Tools validator for albums missing imported archive or embedded cover image records, with affected album rows and exports.

## [0.18.0] - 2026-06-27
### Added
- Added a second batch of Statistics dashboards: Library Shape by Time, Loved Density, Catalog Concentration / Long Tail, Duration Analytics, and Outlier Stats.
- Added statistics API payloads for library shape, loved-density groups, catalog concentration, duration analytics, and aggregate outlier summaries, with web-preview mock data.

## [0.17.1] - 2026-06-27
### Fixed
- Fixed MusicBee TSV imports so quote characters in titles and tags are treated as literal text instead of collapsing later rows into one parsed record.

## [0.17.0] - 2026-06-27
### Added
- Added a first batch of expanded Statistics dashboards: Library Health Score, Rating Completion Burndown, Decade Progress Timeline, Genre Portfolio Matrix, Import Delta Timeline, and Metadata Coverage.
- Added statistics API payloads for library health scoring, decade progress, and metadata coverage, with web-preview mock data for the new panels.

## [0.16.0] - 2026-06-27
### Added
- Added on-demand layout controls for collapsing the left navigation sidebar, switching it to icon-only mode, and hiding or showing the right detail sidebar.
- Added Settings defaults for full, icon-only, or hidden left navigation and shown or hidden right detail panels.

## [0.15.2] - 2026-06-27
### Fixed
- Fixed Discovery heatmap aggregation performance on large libraries so the Discovery page populates instead of appearing empty while the backend query runs.
- Improved Discovery loading states so initial startup shows loading copy instead of misleading zero-count empty states.

## [0.15.1] - 2026-06-27
### Fixed
- Fixed startup hydration so slow or failed Discovery aggregates cannot block core Search summary metrics, library status, statistics, settings, saved searches, or saved charts from loading.

## [0.15.0] - 2026-06-27
### Added
- Added the Phase 10 Discovery workspace with a completion heatmap, backlog quest board, smart missions, love-vs-rating scatter, genre universe bubbles, artist constellation bubbles, and clickable album-result drilldowns.
- Added a desktop `get_discovery` aggregate command and web-preview mock discovery data for exploration dashboards.

## [0.14.0] - 2026-06-27
### Added
- Added Search min/max filters for rated track counts so album results can be limited to ranges such as 3-5 rated tracks.

## [0.13.0] - 2026-06-27
### Added
- Added min/max rating completeness range sliders to Search, Albums, and Charts so albums can be filtered to intervals such as 30-70%.

## [0.12.3] - 2026-06-27
### Fixed
- Fixed album detail track rating counts to show `rated / total rated` instead of `total / rated rated`.

## [0.12.2] - 2026-06-27
### Fixed
- Fixed desktop genre suggestions to load from a dedicated canonical genre-name command before falling back to the heavier genre summary query.

## [0.12.1] - 2026-06-27
### Fixed
- Fixed desktop genre suggestions so Search, Albums, and Charts retry loading the canonical genre index independently of startup data loading instead of falling back to only the built-in `scores` alias.

## [0.12.0] - 2026-06-27
### Added
- Added five-result in-place genre suggestions to Search, Albums, and Charts include/exclude genre filters, with keyboard navigation and substring matching across canonical genre names.

### Changed
- Raised the desktop genre-list request cap so the suggestion cache can load the full canonical genre index.

## [0.11.1] - 2026-06-27
### Fixed
- Fixed the Charts builder to expose the existing Exclude genres filter, including saved chart configurations and exports.

## [0.11.0] - 2026-06-27
### Added
- Added a `scores` genre group alias for Search, Albums, Charts, and exports, expanding to Action, Animation, Comedy, Documentary, Drama, Fantasy, Horror, Sci-Fi, Thriller, TV, Video Game, Western, and Anime in include/exclude genre filters.
- Added a built-in Scores chart template backed by the new genre group.

## [0.10.12] - 2026-06-26
### Fixed
- Fixed Search, Albums, and Charts genre filter fields so comma-separated genre lists can be typed without the comma being stripped mid-entry.

## [0.10.11] - 2026-06-26
### Changed
- Clarified Search missing-field checkboxes and active-filter chips with album- or track-specific labels.

### Fixed
- Fixed web-preview Search missing-field filters so track view follows the same missing track metadata rules as the desktop backend.

## [0.10.10] - 2026-06-26
### Fixed
- Fixed Search track-view Loved min/max filters to match each track's exact `Love = "L"` marker instead of the album's loved-track total.

## [0.10.9] - 2026-06-26
### Fixed
- Fixed Search track Minutes min/max filters to compare against each track's duration instead of the album's total duration.

## [0.10.8] - 2026-06-26
### Added
- Added a chart grid cover-size slider for resizing album artwork in Grid view.

### Fixed
- Fixed chart grid album covers to render as uniform square thumbnails regardless of source artwork dimensions.

## [0.10.7] - 2026-06-26
### Fixed
- Fixed artist and genre detail sidebars to show fully rated albums as `rated / total` instead of `total / rated`.

## [0.10.6] - 2026-06-26
### Fixed
- Improved dark-mode artist detail stat value contrast so compact totals such as total time remain readable.

## [0.10.5] - 2026-06-26
### Added
- Added album cover thumbnails to Search album results, Search track album cells, chart compact rows, and chart table rows.

### Changed
- Reused one cover/title cell across album-bearing tables so album, artist, genre, search, and chart result surfaces render artwork consistently.

## [0.10.4] - 2026-06-26
### Changed
- Changed embedded MP3 cover fallback to save missing artwork into the configured `AlbumCovers` source folder instead of the app data cover cache.
- The cover import panel now defaults embedded fallback on and clarifies that missing embedded art is extracted into `AlbumCovers`.

### Fixed
- Albums with embedded MP3 artwork but no standalone archive image can now populate `AlbumCovers/<folder name>.<ext>` during cover import.

## [0.10.3] - 2026-06-26
### Changed
- Changed cover archive imports to link directly to `AlbumCovers` source files instead of copying every archive image into the app data folder.
- Cover rendering now loads image data through a local backend command, so the app can read configured cover source paths without broad Tauri asset protocol access.

### Fixed
- Re-running cover import now relinks existing cache-copy entries back to source archive images and removes stale app-cache cover copies for those albums.

## [0.10.2] - 2026-06-26
### Fixed
- Ignored the local MusicBee TSV export, cover archive, Tauri sources, and built assets in Vite's dev watcher so `npm run tauri:dev` can serve the UI instead of hanging on large local library data.

## [0.10.1] - 2026-06-26
### Fixed
- Matched the Tauri dev URL to Vite's `127.0.0.1:1420` loopback server so `npm run tauri:dev` no longer opens a blank desktop window when `localhost` resolves differently.

## [0.10.0] - 2026-06-26
### Added
- Added Phase 9 cover art support with a cover import panel in the Imports workspace.
- Added folder-name matching against the local `AlbumCovers` archive with live scan percentage, new-cover, imported, skipped-existing, and missing-cover counts.
- Added optional embedded MP3 artwork fallback, local cover caching, and Tauri asset rendering for cached images.
- Added real cover rendering in album indexes, album detail, artist/genre album lists, and chart cover grids with placeholder fallback.

### Changed
- Ignored the local `AlbumCovers/` archive so cover image collections stay out of git.

## [0.9.4] - 2026-06-26
### Changed
- Changed Charts table header sorting to reorder only the current ranked result set while preserving each album's original rank number.
- Chart result queries now continue to use the selected ranking metric and limit even when the table is display-sorted by Album, Artist, Year, or another visible column.

## [0.9.3] - 2026-06-26
### Added
- Added clickable sortable column headers to Search, Charts, and the dedicated Albums table.

### Changed
- Saved chart configurations now retain the selected chart table sort field separately from the displayed ranking metric.

## [0.9.2] - 2026-06-26
### Added
- Added live percentage progress for selected Music Tools validation counts and issue row loading.

### Changed
- Updated the Tools workspace to show selected-tool progress in the summary metric, validator list, issue panel, and detail panel.

## [0.9.1] - 2026-06-26
### Fixed
- Made the Music Tools catalog render immediately instead of waiting for every validation count query to finish.
- Updated the Tools workspace to load selected-tool counts and affected rows on demand.

## [0.9.0] - 2026-06-26
### Added
- Added the Phase 8 Music Tools workspace with validation issue counts, affected album/track rows, severity, filtering, pagination, sorting, and exports.
- Added Tauri commands for listing Music Tools, listing selected tool issues, and exporting selected tool issue rows.
- Added the initial validation suite for duplicate albums, duplicate tracks within albums, invalid times, rating anomalies, missing tags, non-MP3 files, year issues, track/disc numbering issues, inconsistent metadata, whitespace anomalies, genre normalization issues, conflicting album artists, and multiple years per album.
- Added web-preview mock data for the Tools workspace.

## [0.8.0] - 2026-06-25
### Added
- Added the Phase 7 Genres workspace with a searchable canonical-genre index, selected genre album lists, genre-level summary stats, and genre album-list exports.
- Added a Tauri `list_genres` command backed by normalized canonical-genre grouping.
- Added web-preview mock data for the Genres workspace.

## [0.7.0] - 2026-06-25
### Added
- Added the Phase 6 Artists workspace with a searchable album-artist index, selected artist album lists, artist-level summary stats, and artist album-list exports.
- Added normalized artist-key filtering for album searches so artist album lists are not split by display casing differences.
- Added web-preview mock data for the Artists workspace.

## [0.6.0] - 2026-06-25
### Added
- Added the Phase 5 Albums workspace with a dedicated album index, album detail drill-down, ordered track lists, cover placeholders, and album-level track-list export.
- Added exact album-id filtering for album detail and export flows so alternate versions remain distinct.

### Fixed
- Exported track rows now use per-track duration instead of album total duration for the Time column.

## [0.5.3] - 2026-06-25
### Changed
- Split the future sidebar roadmap into separate Albums, Artists, Genres, Tools, cover art, and enrichment phases.
- Clarified that current cover UI is placeholder-only and real cover art support remains future Phase 9 work.

## [0.5.2] - 2026-06-25
### Changed
- Updated the spec and README roadmap to document current sidebar workspace status and move dedicated Albums, Artists, Genres, and Tools work into future Phase 5.

## [0.5.1] - 2026-06-25
### Fixed
- Applied the cached dark mode preference before React starts so the app no longer flashes light mode on startup.

## [0.5.0] - 2026-06-25
### Added
- Added a Settings workspace for app preferences.
- Added configurable rolling database backup retention with a default of 3 backups.
- Added persisted dark mode support for the desktop app and web preview.
- Added SQLite schema version 5 with persisted app settings.

## [0.4.0] - 2026-06-25
### Added
- Added the Phase 4 Statistics workspace with library overview, rating progress, year progress, genre progress, rating distribution, loved-track, import history, and rating history dashboards.
- Added SQLite schema version 4 with import delta counters, rating snapshots, and rating events.
- Added import-time tracking for added, changed, and removed tracks and albums.
- Added rating event tracking for newly rated, completed, changed, and removed rated albums.

## [0.3.0] - 2026-06-25
### Added
- Added the Phase 3 Charts workspace with built-in chart templates, a custom chart builder, rating completeness thresholding, and Album Score, loved-track, AE, and TMOE rankings.
- Added saved chart configurations backed by SQLite schema version 3.
- Added ranked table, compact list, and cover-grid-ready chart view modes.
- Added XLSX export support for Search and Charts.

## [0.2.2] - 2026-06-25
### Fixed
- Avoided rerunning no-op SQLite schema migrations on every search when the Phase 2 database schema is already current.
- Serialized real migration work and added a SQLite busy timeout so overlapping startup/search commands do not surface transient migration errors.
- Included the underlying SQLite error detail in migration failures.

## [0.2.1] - 2026-06-25
### Fixed
- Moved search, saved-search, export, and library status database work off the Tauri UI thread so the desktop app stays responsive while large FTS indexes are prepared.
- Stopped background search refreshes when the user switches away from the Search workspace.

## [0.2.0] - 2026-06-25
### Added
- Added a Search workspace with album and track table browsing.
- Added SQLite FTS5 indexes for album and track search fields.
- Added a composable query builder with text, genre, year, duration, rating, completeness, loved-track, file, publisher, and missing metadata filters.
- Added active filter chips and saved searches backed by SQLite.
- Added CSV, TSV, JSON, and TXT export for filtered result sets with optional calculated columns.

## [0.1.0] - 2026-06-25
### Added
- Scaffolded the Tauri 2, React, TypeScript, Rust, and SQLite music library app.
- Added streaming MusicBee TSV import with required header validation.
- Added SQLite migrations for import runs, backups, raw tracks, normalized tracks, and calculated album aggregates.
- Added database backup creation before imports with retention of the last 3 backups.
- Added album calculations for total time, rated-track count, rating completeness, loved tracks, TMOE, AE, effective album rating, and Album Score.
- Added an imports dashboard with progress, summary metrics, import history, and phase 1 calculation status.
- Added a web-only mock runtime state so the Vite UI can be previewed without Tauri.
