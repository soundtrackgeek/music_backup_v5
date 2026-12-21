# Music Library

## TMDB Movie & TV Score Credits (0.223.0)

Connect your free TMDB Read Access Token (or API Key) in **Settings → Providers → Score credits · TMDB** (or `TMDB_API_READACCESSTOKEN` / `TMDB_API_KEY` in `.env` during local development) to enrich movie and TV score albums (excluding video game scores) with permanent local credits:

- **Automatic matching:** Strips common soundtrack/score/season suffixes, matches within ±1 year, and verifies the album artist against TMDB's `Original Music Composer` credit.
- **Full credits stored locally:** Saves **Directors**, **Creators** (for TV series), **Writers** (preserving **Screenplay**, **Novel**, **Book**, and other writing jobs), **Composers**, and **Top Billed Actors** in SQLite (`tmdb_score_matches` and `tmdb_score_credits`, schema v73).
- **Book adaptation tracking:** Automatically flags movies and TV shows adapted from novels/books so you can filter scores based on book adaptations.
- **Charts → Score Credits:** Rank or compare multiple actors, directors, creators, writers, screenplay writers, and novel authors (comma- or semicolon-separated, for example `Arnold Schwarzenegger, Sylvester Stallone, Bruce Willis`) across your score library, filter by Movie/TV, genres, excluded genres, one or more composers, year range, rating completeness, **Based on a book**, or **One credit per movie/TV show** (collapsing multi-season/episode albums into one credit per series/film), and click any person to view every score they appear in.
- **Resumable live sync:** Start syncing from **Settings → Providers → Score credits · TMDB** or **Charts → Score Credits** with a live progress bar, percentage, estimated time remaining (ETA), per-score match status updates, and inline **Pause**, **Continue**, and **Cancel** controls. Every processed score is saved immediately so interrupted runs resume where they left off.
- **Album details & manual overrides:** View clickable credit chips on any movie/TV score album, jump straight to a person's scores, or manually search and override a TMDB match.

## Play in Aurora

Use **Play in Aurora** or **Queue in Aurora** on an album, track, discovery
result or saved playlist. Play starts the selection in Aurora. Queue adds it
after the current queue, subject to Aurora's 200-song queue capacity. Long
playlists can use Play, which loads the remaining songs as playback advances.
Install Aurora **0.80.0** or later and use the same Music Library catalog in
both apps. Use **Open album in Music Library** in Aurora to return to the album.


## Disc numbers from Aurora tag edits (0.218.2)

When Aurora changes a disc tag from blank or `0/0` to `1/1`, the catalog now stores disc 1 instead of keeping no disc number, so Aurora's album naming check agrees with the `1-01 - Artist - Title` names it gives the tracks.

## Release build fix (0.218.1)

The 0.218.0 release build failed on macOS, so 0.217.0 and 0.218.0 were never published. 0.218.1 fixes the cross-platform path handling behind the album rename and ships both: in-place album renames for Aurora (`relocateAlbum`) and the reviewed album sync that Aurora 0.58.0's library auto-tagger needs.

## Auto-tag library albums from Aurora (0.218.0)

Aurora 0.58.0 can auto-tag an album that is already in the library, for example to drop four bonus tracks from a 15-track copy of an 11-track release and renumber the rest. Music Library takes that reviewed edit in one update instead of asking for a reviewed import, so the album keeps its ratings, added date and play history.

## Rename library albums from Aurora (0.217.0)

Aurora 0.58.0 can rename an album folder and its tracks when you fix the Album Artist, Album or Year tags, for example `D:\Music\Artist - Album (1978)` to `D:\Music\Artist - Album (1976)`. Music Library renames the files in place and updates every path it stores, so the album keeps its ratings, added date, play history, playlist entries and sound analysis. An interrupted rename is finished or rolled back the next time Aurora talks to Music Library.

## Correct lengths for CRC-protected MP3s (0.215.8)

Some MP3 encoders add a checksum to every frame. Music Library's audio reader then skipped the header that holds the track length and guessed from the first few frames, so a 3:34 song could read as 19 minutes. Music Library now reads the length from that header itself when the guess disagrees. Aurora tag edits for such albums (for example an Album Artist rename) sync again instead of waiting with "cannot apply this change on its own".

## Ratings saved on the 5-step scale are read (0.215.7)

Some taggers save a 3-star rating as byte 153 and a 4-star rating as 204 (the 5-step Windows scale) in both the MusicBee and the Default rating frame. Music Library used to reject those tracks with "unsupported MusicBee rating byte", which stopped Move to Inbox, imports and Aurora syncs for the album. When both frames hold the same 5-step byte, Music Library now reads it on that scale.

## Drive-letter case no longer blocks Aurora syncs (0.215.6)

Windows treats `d:\MUSIC` and `D:\MUSIC` as the same folder. Music Library now does too when it syncs Aurora's tag edits, so albums stored with a lowercase drive letter (seven albums from one earlier import) no longer wait with "not in the Music Library catalog".

## Chart links update in the background after a removal (0.215.4)

When Aurora moves an album to the Inbox or removes it, Music Library no longer re-matches every chart against the whole catalog before it finishes. That step took 25-40 seconds of each move on a large library. The removed album's chart links are cleared in the same atomic commit, and a background helper then re-matches the affected charts, so an entry can link to another copy of the album or song you still own. If Aurora starts its next operation while the helper runs, the operation waits for it instead of failing. Smart playlists refresh after the charts are updated.

## Aurora previews no longer wait on old plans (0.215.3)

Every Aurora preview first tries to finish leftover follow-up work (quality scan, cover archive) from earlier adds, moves and removals. Plans that could never finish, such as an album whose files changed afterwards or an album with no cover anywhere, were retried on every preview and cost about two minutes each time. Each plan is now finished once: albums without a cover are reported as a warning, changed albums are marked as abandoned, and later previews skip them. A Move to Inbox preview now takes a second or two. The first preview after updating clears the old backlog one last time.

## Move to Inbox previews in seconds (0.215.2)

Aurora's **Move to Inbox** now prepares only the selected album, the same way **Remove album** does, instead of copying and comparing the whole catalog. The preview no longer times out on a large library, and the move keeps its backup, file checks and single atomic catalog update.

## Move albums with missing tracks back to the Inbox (0.215.1)

If a track was deleted from an album's folder outside Music Library, Aurora's **Move to Inbox** used to fail because the catalog still listed it. Music Library now verifies that the file is really gone and drops it from the catalog as part of the move, so the album can be moved back and added again.

## Interrupted Aurora syncs are retried (0.214.1)

If an album's MP3s or the catalog change while Music Library syncs Aurora's tag edits (for example because you rated the next track), the sync is now reported as **interrupted** instead of "requires reviewed reconciliation". Aurora 0.56.4 and later retry it automatically, so those edits no longer wait for a reviewed import. Edits that really need one, such as renumbered tracks, still report the old message.

## Tag edits and ratings sync together (0.213.1)

The tags in your MP3 files are the source of truth. If you correct an album's **Year** or **Publisher** (for example to match RYM) and then rate its tracks in Aurora, Music Library now imports both in one automatic sync: the album, its tracks and the search indexes take the new year or publisher, and the ratings count straight away (for example in the Charts **100% rated** column). Before, such an album stayed at **Pending tag import** in Aurora until a reviewed import. The edit must be on every track of the album; a partly edited album, a changed track or disc number, or an album without an Album Unique Id still goes through a reviewed import.

## Faster Aurora imports (0.202.0)

Adding albums from Aurora no longer rewrites the whole catalog. When an import only adds new albums, Music Library inserts just those albums, tracks and search entries, keeps every existing id, and rechecks chart links only if a new album or track could appear on a chart. Replacements, edits and removals still use the complete, verified snapshot replacement. When a new track does appear on a chart, only the chart links that actually change are written (0.202.1). Previews of pure additions stage only the new albums instead of copying the whole library (0.203.0). Smart playlists refresh in the background after an Aurora import, whether or not the desktop app is open (0.203.1). Smart playlists refresh in the background after the import instead of holding Aurora's dialog open, and the bridge reports named catalog steps for Aurora to display.

## Playable sonic atlas (0.201.0)

Music Library computes and persists versioned sound neighborhoods, representative tracks, stable brightness/level maps, and owned/rated/loved/available-history counts. Open Tools → Audio analysis → Open sonic atlas; search a track, explore regions, open albums and save reviewed region playlists.

Music Library owns the saved map, progress and playlist writes; Aurora supplies playback and navigation. Reload counts keeps positions and region membership fixed. Rebuild neighborhood explicitly updates the sound selection. Each atlas covers up to 180 distinct recordings, with bounded indexed retrieval, fresh analysis checks, readable brightness/average-level axes and numbered regions. The map does not establish mood, genre, musical key or LUFS. See [behavior, evidence and limits](docs/sonic-atlas.md).


Music Library **0.200.1** fixes manual **Artist info → Origin Country** saves
during temporary database contention. The country reference and artist values
save together, with up to three attempts. If the library stays busy, the error
shows the underlying cause; wait for the current import or sync to finish and
save again. Failed saves preserve the previous stored values.

Music Library **0.200.0** supplies the shared metadata boundary policy for
Aurora **0.45.0**'s **Same sound, different world** listening challenge. From a
track inspector, compare nearby sounds within or across decades, album-artist
credits or catalog genres, listen before revealing, then save discoveries to
Music Library playlists. No reanalysis is required. See [usage and limits](docs/same-sound-different-world.md).

Music Library **0.198.1** fixes Smart playlist saves and refreshes failing with
`database is locked` during background catalog activity. Saves reserve catalog
write access before evaluating rules and use bounded retries for temporary
contention. Audio analysis can keep writing its separate store. Persistent
contention retains your editor entries and existing saved result; wait for the
current library write to finish, then retry Save or Refresh. The editor also
explains when Save needs a playlist name. Aurora uses this fix through the
existing Music Library bridge; no Aurora update is needed.

Music Library **0.198.0** adds **Sonic Smart playlists**. In Playlists, choose
**Create Smart playlist → Sounds like these examples**, select 1–8 analyzed songs,
and combine their sound with metadata filters, a distance limit and an artist cap.
Recipes refresh manually or with library/open refreshes; missing seeds retain the
last result, and playing queues stay stable. Aurora 0.43.0 edits the same recipes.
See [usage, refresh behavior and limits](docs/sonic-smart-playlists.md).

Music Library 0.197.0 adds the shared calculation behind **An album’s many sides**.
In Aurora 0.42.0, open an album inspector and choose **Explore its sound** to
hear real representative tracks, explore their groups, and find other albums
containing the selected sound. Complete usable analysis is required; no new
audio scan is needed. Discovery waits for the shared sound index if it is still
being prepared. See [usage, coverage and limits](docs/album-many-sides.md).

Music Library **0.196.0** adds **Discovery → What should I rate next?** Choose
your available time and an album or mixed mission. Get a likely fit, a choice
close to completion, and a deliberate stretch using your saved sonic analysis
and rating evidence. Review the tracks, start a shared mission, and track progress
from actual ratings. Aurora **0.41.0** plays the remaining mission directly from
**Ratings**. Save the exact reviewed order as a regular Music Library playlist.
Reload progress after ratings sync; missions survive restarts and refreshes.
See [rating missions](docs/rating-missions.md) for selection limits and evidence.

Music Library **0.195.0** adds **Discovery → Hidden favorites → You already own this**.
Choose **Find hidden favorites** for up to five tracks connected to several five-star
or loved examples, including rated music worth revisiting and one broader discovery.
The ranking uses your ratings when a small artist-held-out taste model proves useful;
otherwise it uses favorite sound neighborhoods. Recent matched plays are excluded,
and the shelf states how much listening history is available.
**Keep for later** and **Not today** are shared with Aurora **0.40.0** through Music
Library. Save the kept shortlist as a regular playlist; play tracks directly in
Aurora's **Ratings → Hidden favorites**. Reload either shelf to see the other app's
changes. No new audio scan is needed. See [Hidden favorites](docs/hidden-favorites.md).

In **Search → By sound**, describe what you want to hear, such as “rainy Sunday
jazz”, and optionally narrow the search by year and track rating. Open the album
or artist from a match, save the displayed tracks in ranked order, or explore
nearby sounds in **Sonic Atlas**. In **Playlists → Create Smart playlist**, enable
**Describe a sound** to combine a description with reusable metadata rules and
rerank on refresh. Sound search uses LAION CLAP (`larger_clap_music_and_speech`).
Start or continue the two-step analysis job from **Tools → Audio analysis**.
Step 1 produces Bliss features and timelines. Step 2 embeds three loud ten-second windows
of each track for sound search. The panel shows a progress bar for each step and
the time left. **Continue analysis** keeps its place after a pause or a crash, adds
tracks added to the library since, and runs both steps for them. On Windows the model
runs on the GPU through DirectML (about 13 tracks per second from a USB hard drive,
roughly a day for 1.1 million tracks) and falls back to the CPU. The first run
downloads the model, about 475 MB, from Hugging Face and checks its SHA-256.
Embeddings take about 1.3 GB per million tracks in `music-clap.sqlite3`. Nothing is
uploaded. Intel Macs cannot run sound search. See [Sound search](docs/sonic-analysis.md#sound-search).

Music Library **0.208.0** saves a per-second timeline for each analyzed track:
pitch-class energy, brightness, level, stereo width and correlation, and timbre,
about 12.6 GB for a 1.1-million-track library in `music-timelines.sqlite3`.
Already analyzed tracks get theirs on the next **Continue analysis** or
**Analyze library** run (about 0.35 s per track); saved sound features do not
change. Since **0.208.1** a saved queue reopens its checked entries once for this,
so its progress restarts from zero. See [Per-second timelines](docs/sonic-analysis.md#per-second-timelines).

Music Library **0.209.0** shows them: open an album and scroll to **Sound timeline**.
It lists the album's tracks with their timeline state and opens the first ready track.
Lanes show level (dBFS), brightness (Hz), stereo width, left/right correlation and a
pitch-class strip; point at a moment, or focus the chart and use the arrow keys, to read
the values there. Mono files hide the stereo lanes. Tracks longer than ten minutes are
averaged to at most 600 points. The view only reads saved analysis and never decodes audio.

Music Library **0.192.1** fixes Audio analysis stopping with **Access is denied**
when a randomly named output file collides with an existing Windows Temp folder.
Analyzer output now uses bounded pipes instead of temporary files. After updating,
choose **Tools → Audio analysis → Continue analysis** to retry failed entries and
resume the saved queue; completed analysis is reused.

Music Library **0.190.2** adds **Tools → Audio analysis → Continue analysis**
with saved progress, errors and a Pause button directly in the analysis panel.
Continue works while coverage is loading. **Analyze library** also resumes an
unfinished library job instead of creating another full-library queue.
Before analysis continues, superseded historical queues are reclaimed and large
amounts of free queue storage are compacted. Current/paused checkpoints, failed
track records and completed analysis are preserved; older job history remains
available and Retry rebuilds a reclaimed queue using saved results. The first
cleanup of a large work database can take several minutes.

Music Library **0.190.1** and Aurora **0.37.1** keep listening history separate
for reviewed same-name artist profiles. Use **Artists → Split artist** to assign
albums and add a distinguishing description, for example for Creed or The Kids.
History rows, Top artists and Aurora's artist play counts use those assignments;
older plays are recalculated without importing the history again. Exact file
matches take priority, and album/title evidence can identify moved tracks.
Ambiguous plays show **Unresolved artist** instead of choosing a group. In Music
Library, find them in **Statistics → Listening → Unmatched plays**. Original
history records and music tags stay intact. Track Artist remains the performing
artist on compilations; Album Artist remains the owner of the album.

Music Library **0.189.2** fixes Aurora intake failing after the recovery backup
when another connection writes unrelated cache or bookkeeping data. The final
check compares the reviewed catalog content, authoritative album ratings and
completed import revision inside the atomic write transaction; source and
destination file checks remain enforced.
A real catalog conflict can use Aurora's existing bounded re-preview only after
all copied destinations have been safely rolled back. Changed or unverifiable
copies remain a recovery error. Update Music Library, then preview the intake
again; no Aurora update is required.

Music Library **0.186.3** fixes overnight audio analysis stopping on MP2 audio
stored with `.mp3` filenames and valid MP3s without a readable header duration.
Individual file errors are saved in **Failed tracks** while the queue continues;
analyzer launch, crash, protocol and database faults stop with saved checkpoints.
After updating, use **Retry** on the interrupted Activity Center job to continue
the same queue and recheck failed tracks. Completed analysis remains compatible.

Music Library **0.186.2** fixes Aurora intake previews for replacements whose
catalog album summary is unchanged, including identical copies and track-only
metadata edits. Preview, apply, and recovery retain the validated change count;
unexpected changes outside the reviewed albums still stop the batch. Aurora
**0.34.1** shows whether every incoming MP3 file matches the existing release
byte for byte. Replacements still require review and preserve the old files.

Music Library **0.186.1** extends Aurora's shared playlist bridge with regular
playlist creation, rename/delete, ordered append, move and remove. Queue and M3U8
imports retain repeated songs. Edits validate the opened revision and current file
identities in one transaction, keep missing entries and unknown recipe fields, and
protect Smart rules and mixtape sides. Update Aurora to **0.34.0** for its authoring
controls. Music Library's **Update saved** also rejects drafts superseded in Aurora.
See [Shared playlists](docs/shared-playlists.md).

Music Library 0.186.0 adds **Tools → Audio analysis → Failed tracks** with saved
filenames, folders, reasons, CSV export, and **Retry failed tracks**. A retry
queues only unresolved failures, follows your schedule, and keeps completed work.
Reasons remain visible until a track succeeds, including across new runs and restarts.

Use **Analysis coverage check → Check analysis coverage** after a library scan
to compare MP3s in Music Library's master catalog with saved current-profile results.
The report distinguishes recorded failures from other missing analysis and exports
every missing track to CSV. It checks database coverage without decoding audio.
See [failure recovery and coverage](docs/sonic-analysis.md#failed-tracks-and-coverage-check).

Music Library 0.185.1 fixes audio analysis of MP3s with ID3 tags and large
embedded covers. Retry the interrupted or cancelled analysis job in Activity
Center to retain completed checkpoints and retry failed files. Remaining time
uses successful new analyses, excluding cached skips, failures and idle waits;
it appears after three samples. Analyzer or storage faults stop with a visible explanation.

Music Library 0.185.0 and Aurora 0.33.0 share **Smart playlists**. Use **Playlist
Builder → Create Smart playlist** for local song or album rules, sorting, a song
limit, and automatic/manual refresh. **Edit rules** preserves existing advanced
filters. Album rules include all songs of matching albums. Empty Smart results
remain saved and can acquire songs later.

Aurora can create ordered playlists from selected Songs or Albums and author or
refresh the same Smart recipes through the versioned Music Library bridge. Existing
saved playlists and legacy Smart behavior are retained. Music Library remains the
catalog writer; no files are moved or retagged. Update both apps before editing
the new `smartSettings` recipe fields. See [the shared contract](docs/shared-playlists.md).

The ["Sounds like" roadmap item](docs/app-review-2026-10.md#4-sounds-like-similarity---done)
is complete through Music Library 0.184.0 and Aurora 0.32.0, including the shared
index and scale benchmarks. See the [sonic guide](docs/sonic-analysis.md) for use.

Music Library 0.184.0 uses a persistent sonic similarity index shared by both apps.
The current 23-dimensional weighted metric keeps exact nearest-neighbor ranking.
Recent analysis and relevant catalog edits are searched alongside the saved tree;
background rebuilds and a full-scan fallback keep partial libraries usable.
Open Music Library 0.184.0 once to initialize existing analysis stores, then use similarity as usual.
The local `sonic-index.bin` cache is disposable and is rebuilt on receiving PCs;
it is not included in portable analysis backups. See the
[index and scale proof](docs/sonic-index-performance.md) for timings and reproduction.

Music Library 0.182.0 adds configurable **Automatic backups** under
**Tools → Audio analysis → Backup and cross-PC reuse**. Enable them, set
**Backup every (hours)** (default 6) and **Backups to keep** (default 7), then save.
Music Library must be running; missed backups catch up after sleep or restart.
Retention removes only this computer's validated automatic archives after a
new backup succeeds. Manual and other computers' backups remain available.
Backups, archive checks and merges build their temporary copies (up to the size
of `music-analysis.sqlite3`) in the `sonic-backup-staging` folder inside the app
data folder (`%APPDATA%\com.local.musiclibrary` on Windows). Music Library empties
that folder each time it starts, so a backup cut off by quitting or by an update
no longer leaves those files behind.

Music Library saves its database backups (the safety copies made before imports,
album removals, restores and Music Tools fixes) exclusively in **OneDrive\_musicbackup**
when OneDrive is present, so OneDrive keeps them off this computer (falling back to
`%APPDATA%\com.local.musiclibrary\backups` only if no OneDrive folder exists).
Backup retention and restore listing apply only to `music-library-*.sqlite3` backup files
and clean up their `-wal`/`-shm` sidecars without touching other databases in that folder.

Music Library also provides **Tools → Audio analysis → Backup and cross-PC reuse**.
Backups default to **OneDrive\_musicbackup\\sonic-analysis**. Save a checksummed
archive of completed features, merge it on another computer, then run **Verify
reused analysis** to fingerprint local MP3s without decoding them again. Verified
tracks become usable in Aurora as the scheduled, resumable scan progresses.
See [analysis backup and restore](docs/sonic-analysis.md#backup-and-cross-pc-reuse).

Music Library 0.180.1 speeds up sonic matching in large, partially analyzed
libraries: album coverage starts from analyzed albums, track display metadata
is loaded only for final matches, and journeys clone only shortlisted candidates.
Existing saved analysis is reused. See the [performance proof](docs/sonic-performance.md).

Music Library 0.180.0 adds **Sonic journey** in Playlist Builder. Choose 2–10
ordered track stops, add 1–10 sonic connectors between each pair, preview the
whole journey, and save its exact order as a normal playlist.

Music Library 0.178.2 automatically saves the visible idle/hour settings when
starting audio analysis. Use **Save schedule** to apply changes to a running
batch; Activity Center shows **Analyzing** as soon as its waiting period ends.

Music Library 0.178.1 fixes universal macOS installer builds by preparing the
Apple Silicon and Intel audio analyzers alongside the combined universal binary.

Music Library 0.179.0 adds **Sounds like this album** in album details. Find
similar local albums, choose 50%, 80%, or complete analysis coverage, and open
matches. Existing per-track analysis is reused; no new full-library scan is needed.
Local MP3 **Audio analysis** is available in Tools and album details.
Analyze favorites first, use Windows idle-only scheduling or overnight hours,
and pause/resume in Activity Center. Results are saved per track, so **Sounds
like** playlists and Aurora's sonic radio work while analysis is incomplete.
See [local sonic analysis](docs/sonic-analysis.md) for scheduling, storage,
resource limits, and the packaged GPL analyzer's source/license notices.

Music Library 0.159.0 removes Plex integration while preserving saved playlists, local Smart rules, and the Aurora/Tonehavn catalog workflows.

Music Library 0.158.0 adds a persistent job system and global **Activity Center**. Open the Activity icon beside Luna to see running, queued, paused, failed, and finished work from every workspace. See [Activity Center](#activity-center).

Music Library 0.161.1 virtualizes large lists with measured rows and a small overscan buffer. Library Completion album and artist queues and the Artist and Genre tables mount only the visible rows once a list exceeds 40 items; scroll them to reach the complete loaded result set. Search results, Chart results, the selected Playlist Builder playlist, and both Updates lists instead show every row at full height (including 200-row pages) so the page itself scrolls, with no inner vertical scroll bar. Table headers remain sticky, saved column widths and horizontal scrolling still work, and selection, verification checkboxes, keyboard focus, reordering, exports, and playlist saves use the full data set. Verification events keep unchanged candidate rows intact.

The app reuses SQLite connections across commands. Catalog migrations run once at desktop startup or on the first database operation in an Aurora bridge request, then run again after an in-app restore. Schema 59 makes the legacy UK-to-GB origin repair a one-time migration. Search, catalog revision checks, artist/genre browsing, statistics, provider cache reads, and other read-only queries share up to four readers alongside one cached writer. Overlapping commands can use temporary writer handles when a provider/import workflow retains the cached connection during network or file work; SQLite serializes write transactions. Connections use a 32 MiB page-cache budget and up to 256 MiB of memory-mapped reads; SQLite allocates resources as needed. Restore and rollback drain these connections before replacing the catalog, and clean exit runs bounded `PRAGMA optimize` before the WAL checkpoint. The existing **Settings → Performance Proof** probe remains available.

Music Library 0.157.6 serves album covers, Last.fm portraits, and Library Completion artwork through a local thumbnail protocol. List covers use 96 px, grids and hover previews use 300 px, and large album details use 600 px images. See [Cover thumbnails](#cover-thumbnails).

Music Library 0.157.4 shares HTTP connections and MusicBrainz request pacing across artist refreshes, Wish List, Discovery, biographies, and album reviews. Provider reads retry temporary throttling and outages with bounded backoff, while a shared circuit breaker lets queued work fail promptly during an outage. See [External provider requests](#external-provider-requests).

Music Library 0.212.2 recognises an incoming album as a replacement when the existing library folder differs only by how a colon or other Windows-illegal character was written (`Tail_ Fievel` against `Tail  Fievel`), instead of refusing it as already in the catalog. Music Library 0.157.3 uses indexed track lookups and an immediate write transaction when caching Aurora intake quality. Post-import quality and cover writes retry only temporary SQLite locks on fresh connections, keep durable completion records, and resume unfinished work during the next intake preview or committed apply replay. Recovery creates no new backup, catalog import, or file transfer. Covers include new and replacement albums, prefer the incoming embedded front cover, and are published atomically; missing artwork is reported as pending. A repairBatch bridge request with the original planId/sessionId repairs an already committed batch without touching its audio or source folders.

Music Library 0.157.2 waits for the selected chart years before loading Published Charts rankings, so selecting a song right after the view opens keeps its history panel.

Music Library 0.157.1 matches charted songs to library tracks credited to collaborations, so `JOHN LENNON – WOMAN` finds a track tagged `John Lennon & Yoko Ono`. See [Chart identity](#chart-identity).

Music Library 0.157.0 groups Published Charts rankings and song histories by artist/title identity instead of exact printed text, so spellings such as `Daryl Hall & John Oates`, `Daryl Hall John Oates`, and `Daryl Hall / John Oates` count as one credit. See [Chart identity](#chart-identity).

Music Library 0.156.5 improves chart song matching with an exact-title-first parenthetical fallback, shared across singles imports, catalog reconciliation, and published artist histories.

Music Library 0.156.3 automatically retries temporary database locks during Aurora intake previews (up to four attempts, retaining SQLite's busy wait). Each retry rebuilds the review from current catalog state. Persistent locks remain a clear database-busy error; permanent failures are not retried, and reviewed file transfers are never replayed by this retry.

Music Library 0.156.2 repairs release-note extraction for the nested Inbox intake fix. `npm run check:version` now also requires a nonempty, correctly formatted changelog section before a release build.

Music Library 0.156.1 fixes Aurora intake for nested artist/category folders and empty containers left after Inbox renaming. Multi-disc albums stay together, and mixed album tags remain blocked.

Music Library 0.156.0 expands **Artists → Chart Busters** to every US Published Charts series, with named chart sections, country filters, and weekly history for matched local songs.

Music Library 0.155.1: Aurora can now synchronize a consistent Album Artist edit across a complete album with a stable catalog identity. The guarded transaction updates album and track metadata plus both search indexes, preserves the track Artist, and leaves MP3 bytes unchanged. Partial, mixed, missing-file, and unstable-identity edits remain guarded. With Aurora 0.28.1 or newer, reopen the affected album’s Tags to retry a previously blocked edit.

Music Library 0.154.0 ships the US Published Charts collection inside the desktop installer. Open **Published Charts** to see every bundled chart series and year immediately; the app prepares its searchable weekly rows automatically on first use, with progress shown in the view. There is no source folder, Browse, or import control. Choose a chart and from/to years; leave the week controls at their first/last defaults to include every week in those years, or select exact week-ending dates for a narrower range. Song rankings show Artist – Song, ordered by distinct weeks at number one, then weeks charted, peak, and name. Each row includes its peak and first/last appearance within the selected range. Select a song for its full archived weekly history, first archived appearance and entry position, first peak date, last appearance, and printed entry dates/statuses. Archive boundaries and credit variations mean the first archived appearance is not necessarily the original debut. Selecting the same date in both week controls also shows original song positions and source book/page details. This source remains separate from `CSV_SINGLES/` Billboard year-end data; matched local songs also appear in Artists → Chart Busters.

Music Library 0.151.2 accepts an Aurora album title edit when every MP3 in the cataloged album has the same new title and the album's stable identity is unchanged. Its guarded sync updates album cards, tracks, and search together. After installing this version, open the affected album's Tags in Aurora 0.26.21 or later to requeue a previously blocked title edit without rewriting the MP3s.

Music Library 0.150.2 fixes the Windows release verification failure in the combined Aurora intake tests. Their temporary app-data directory now uses the same canonical path resolution as the production bridge, including Windows short-path aliases. The one-backup, atomic batch import and snapshot safety checks are unchanged.

Music Library 0.150.1 adds a combined Aurora intake preview for selected albums and monitored folders across General, Scores, and Synthwave roots. With Aurora 0.26.1 or newer, one batch creates one database recovery backup and one atomic catalog import. A catalog failure rolls back every album and retains the sources; replacement recovery folders and per-destination file verification remain enforced. Completed retries reuse the committed receipt without another backup.

Music Library 0.149.1 fixes Aurora Inbox previews failing with “The prepared intake delta did not match its add/replace plan” when unrelated albums have cleared or updated album ratings but retain older values in their track records. Intake preserves the current album rating only after verifying the complete track set is unchanged, including file identity and metadata hashes. New and replacement albums still recalculate normally; source/catalog validation and add/replace delta checks remain required. Update Music Library to receive this bridge fix; no Aurora update is required.

Normalize repeated matching MP3 release years (including year/date pairs) before import, preventing successful syncs from leaving release years blank and Aurora edits permanently pending. Conflicting repeated years remain rejected. Corrected track display credits, including featured artists, synchronize with ratings and search while album identity remains guarded. Regression coverage verifies per-file rating updates preserve missing bonus-track catalog rows. Use Aurora 0.25.12 with Music Library 0.145.23 or newer for this recovery.

Title corrections made in Aurora are saved and verified in the MP3 files themselves. Music Library 0.145.20 or later imports these titles and subsequent ratings automatically, including title search updates. Previously exhausted sync entries need a retry after updating Music Library.

## Copy the main PC database to another Windows PC

Close **Music Library and Aurora on both PCs**, including tray apps and companion bridge processes, and connect both PCs to Tailscale. On the receiving PC, **double-click `Sync Music Library.cmd` in the repository folder**. It supplies the source, destination, and username to the PowerShell script, prompts for the SMB password if needed, and keeps the window open so you can read the result. It works regardless of the current directory; keep it alongside the `scripts` folder. Its three `LIBRARY_*` settings can be edited if your existing SMB share/account differs.

Alternatively, run the PowerShell script directly:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\sync-library-from-main-pc.ps1
```

The default source is `\\jorncomputer.tail5ef358.ts.net\C$\Users\jtill\AppData\Roaming\com.local.musiclibrary\music-library.sqlite3`. This assumes the main PC stores its catalog under the `jtill` profile and exposes its standard administrative `C$` share. The destination is `%APPDATA%\com.local.musiclibrary\music-library.sqlite3`, which is `C:\Users\jtill\AppData\Roaming\com.local.musiclibrary\music-library.sqlite3` for jtill. The main PC remains the source of truth: the script only reads it and refuses to run on JornComputer itself.

SMB requires its own sign-in and share permissions in addition to Tailscale connectivity. The launcher and script default to the main PC's Microsoft account, `MicrosoftAccount\jtillnes@yahoo.com`. If Windows needs credentials, the script opens Windows' native hidden-password prompt, saves the credential in **Windows Credential Manager**, and retries the database once. Enter the Microsoft account password. Subsequent runs reuse the saved credential, including after restarting Windows, while that password remains valid. The password is never written into the `.cmd`/`.ps1` files or process arguments. To use another account, set `LIBRARY_USER` in the launcher or add `-UserName` when running the PowerShell script. Use `-NoCredentialPrompt` for unattended runs that should fail immediately when authentication is needed.

You can also save the credential separately with the following command, which prompts privately for the password:

```powershell
cmdkey /add:jorncomputer.tail5ef358.ts.net /user:MicrosoftAccount\jtillnes@yahoo.com /pass
```

The script verifies that Windows lists a credential for the intended server/account, then explicitly connects to the SMB share using it before opening the database. It also establishes this connection at startup when a saved credential already exists. Saving the password and successfully signing into the main PC are checked separately; `cmdkey` success alone does not prove network access. The saved entry belongs to the current Windows user and the server name used in `-SourcePath`; keep using the same hostname to reuse it. To update or forget it, open **Control Panel → Credential Manager → Windows Credentials** and edit/remove the entry for `jorncomputer.tail5ef358.ts.net`. If a saved password is rejected, an interactive run prompts again so it can be updated. [Microsoft documents the credential storage command here](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cmdkey).

`C$` requires an account allowed to access administrative shares. If the Mac script uses a different existing share, provide its Windows UNC path instead; `Jorncomputer`, `100.105.78.85`, and `jorncomputer.tail5ef358.ts.net` can be used as the server name. For example, replacing `YOUR_SHARE` with the actual share:

```powershell
.\scripts\sync-library-from-main-pc.ps1 -SourcePath '\\100.105.78.85\YOUR_SHARE\music-library.sqlite3'
```

Authentication errors, permission errors, missing paths/shares, and busy databases have separate messages. If Windows reports an existing connection with different credentials (error 1219), inspect `net use` and resolve the connection to that server, or use its current account; the script does not disconnect other SMB sessions. [Microsoft documents the SMB password prompt and connection options here](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-server-2012-r2-and-2012/gg651155(v=ws.11)).

The script locks the source against writes, downloads to a temporary local file with progress, checks the SQLite header and copied byte count, and atomically replaces the destination. The previous local database is retained beside it as `music-library.before-sync-<timestamp>-<id>.sqlite3`. Allow room for the incoming database alongside the old one; each successful replacement retains another backup. If the local destination database has a closed SQLite WAL sidecar, the script automatically checkpoints and truncates it before replacement so all local changes are captured in the backup. It stops if either database is busy or has an uncheckpointed rollback journal or source WAL. In that case, open and cleanly exit Music Library on the affected PC before retrying (Music Library automatically checkpoints and truncates SQLite WAL sidecars upon clean exit); do not manually delete pending journals. Empty local journals and stale shared-memory files are removed only after copying succeeds. A failed download leaves the existing database in place. These transfer checks do not perform a full SQLite integrity scan.

Use `-WhatIf` to preview the source/destination without connecting or copying, or `-DestinationPath 'C:\other\music-library.sqlite3'` to select another local destination. Windows PowerShell 5.1 or newer is sufficient; no Python or SQLite installation is needed to run the copy. Run the disposable-database regression checks with `npm run test:database-sync` (Python is needed only for these tests).

## macOS installers and in-app updates (0.145.19)

Every version bump on `master` builds Windows installers and a **universal macOS DMG** (Apple Silicon and Intel). Release publication waits for both platforms, Apple signature/notarization checks, updater signatures, and a combined `latest.json`. The Mac updater uses the signed `.app.tar.gz` archive; the DMG is for first installation. Download the DMG from GitHub Releases, open it, and drag the app into Applications before launching it.

Use **Settings → Updates** to check from inside the app. Available updates download, install, and restart the app. Automatic checks remain enabled according to the app’s existing settings. App data and the music catalog remain outside the application bundle.

The repositories already have their Tauri updater signing keys. Standard Mac distribution additionally needs a **Developer ID Application** certificate and Apple notarization credentials. These are different from an App Store Apple Distribution certificate. Release builds fail rather than publish an unsigned or unnotarized Mac app.

To configure both repositories from a local `.p12` export, run this helper in either repository:

```sh
python3 scripts/configure-macos-signing.py /absolute/path/DeveloperID.p12 --repo soundtrackgeek/aurora --repo soundtrackgeek/music_backup_v5
```

It prompts privately for the export password and an Apple app-specific password, validates the certificate type, and sends values directly to GitHub secrets. It does not print secret values. Required secrets: `APPLE_CERTIFICATE` (base64 `.p12`), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` (app-specific), and `APPLE_TEAM_ID`. Alternatively, notarization can use `APPLE_API_KEY`, `APPLE_API_ISSUER`, and `APPLE_API_PRIVATE_KEY` (the `.p8` contents), with the same certificate secrets. Keep signing files outside the repository.

Reference: [Tauri macOS signing](https://v2.tauri.app/distribute/sign/macos/) and [Tauri updater artifacts](https://v2.tauri.app/plugin/updater/). First deployment still requires configuring those Apple secrets and verifying the published release on a Mac. Do not rotate the existing Tauri updater keys: installed apps trust their current public keys.

For an unsigned local development build only, use `npm run tauri -- build --debug --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'`. This is not a distributable notarized release.

## macOS local build (0.145.18)

For local Mac builds, use the development build command in the macOS installation section above; production releases require the signing credentials described there.

On Mac, archived artwork can be read from the **Imports → AlbumCovers** folder even when the imported cover index contains Windows paths. Set that folder to your mounted archive.

The GUI and Aurora companion bridge use `~/Library/Application Support/com.local.musiclibrary/music-library.sqlite3`. With the apps closed, populate this with a consistent local catalog snapshot. Preserve the original snapshot as a backup. Windows music and import paths in the catalog are unchanged; this change does not enable remote catalog editing or automatic catalog synchronization. Aurora Network Mode handles mounted music paths for playback. Use the home PC for library import/edit operations during this initial Mac rollout.

A local-first desktop app for synchronizing already-tagged MP3 album folders, importing legacy MusicBee TSV snapshots, and searching, browsing, and analyzing the resulting music catalog.

Aurora album intake uses Music Library's reviewed add/replace/move-back transaction. Newly added and replacement releases run the existing cover-archive workflow, validate every published MP3, and save format, size, bitrate, duration, and scan outcomes to the existing Music Doctor quality tables after catalog commit. The bridge publishes live scan, fingerprint, transfer, verification, catalog, artwork, and cleanup progress for Aurora, including exact transferred files and bytes. Small batches reuse released SQLite staging pages instead of synchronously vacuuming the complete catalog, and redundant immediate destination re-hashes are replaced by exact structure checks without removing the independent pre-commit and post-commit SHA-256 verification. This lets Aurora own quality scanning for new music while the completed Music Doctor dataset remains the historical baseline. Intake quality validation treats ordinary and Windows verbatim forms of the same destination root as equivalent. Replacements preserve the catalog album identity and retain the verified old folder as a hidden recovery copy, while move-back copies an album to Aurora Inbox before removing it from the catalog and library root. Move-back treats ordinary and Windows verbatim forms of the same validated source path as one folder. Verified single-album removal and move-back now delete only the selected catalog and search rows, retaining other track identities and ratings. Chart reconciliation is skipped when no removed records are linked; affected chart links still use the complete reconciler. The full recovery backup, source/destination verification, atomic commit, and post-commit cleanup remain in place. New **Remove Album** previews (Music Library 0.145.13 with Aurora 0.24.33) store only the selected album scope; apply rechecks those complete rows under the write lock and does not stage, compare, or rewrite retained tracks. Other albums may change without invalidating that scope. Removal-specific sessions cannot be applied as ordinary TSV imports. Move to Inbox previews (Music Library 0.215.2) use the same album-sized scope; previews prepared by older versions keep their original snapshot validation. The full recovery backup still scales with catalog size and uses a verified WAL checkpoint and a held SQLite write lock while copying a consistent image. When another app (typically Aurora reading the catalog) still holds an older snapshot, the pre-backup checkpoint retries in 5-second attempts for up to 30 seconds, releasing the writer lock between attempts and reporting each retry as backup progress. If the reader is still there, the backup is copied through SQLite's online backup API instead: the copy is built next to the catalog on local storage (about 25 seconds for a 6.4 GB catalog) and then copied to the backup folder, such as OneDrive\_musicbackup, with one fast file copy, which includes every committed WAL change and cannot be blocked by old readers, while the held write lock keeps the image consistent. How many checkpoint retries happen before that fallback depends on how fast the machine is, and the tests check only the order of the progress messages, not how many there are. Backup, search-entry removal, catalog rows, totals, chart links, and commit report separate phases. Smart playlists refresh in the background when the Playlists page opens and through **Refresh rules**, instead of delaying every removal. Unrelated chart state that was already stale stays visibly stale for the existing chart-rebuild flow; linked removed records are still reconciled. Automatic folder sync cannot start whole-catalog fallback staging. MusicBee extended-text fields accept trailing NUL terminators during preview scanning, including LOVE RATING, without rewriting the source tags; malformed and duplicate love values remain blocked. The release gate serializes Rust tests that share the process-wide import workflow guard so validation remains deterministic.

The current build runs on a Tauri, React, TypeScript, Rust, and SQLite foundation with hardened release/security checks and automated GitHub release operations. The app can stage `musicbee-library.tsv` into durable 5,000-row checkpoints while the active library remains untouched, use indexed whole-library comparisons to show added/changed/removed track and album deltas plus suspicious rated/loved removals or metadata regressions before apply, safely interrupt staging or final analysis and resume from the saved TSV byte offset, atomically apply the reviewed snapshot after generating a rollback backup, reclaim completed staging space, roll back the exact completed import in one click, store raw track rows, calculate album aggregates with single-artist Album Artist inference when MusicBee exports a blank album artist, keep configurable rolling SQLite backups, list and restore local database backups with a pre-restore safety copy, run a Performance Proof probe against the active SQLite database, validate a local read-only MusicBrainz cache from Settings, preview and import app-owned MusicBrainz artist Origin Country rows from attached or cached MusicBrainz MBIDs with live progress counters, an activity log, and a filterable coverage report, preview and import app-owned MusicBrainz artist information rows for type, gender, life-span dates, and begin/end areas with the same live import workflow, compare a selected artist against MusicBrainz pure official albums with cached official-release verification, artist match review, app-owned not-in-scope release decisions, explicit MBID-based MusicBrainz artist updates stored in an app-owned overlay with selected-artist Origin Country refresh, manual Artist-page Origin Country saves, sync app-owned MusicBrainz overlay rows through a user-selected shared SQLite file with manual/auto sync and local sync logs, and CSV/XLSX export of the visible selected-artist MusicBrainz rows, import and display real album cover art, import Billboard year-end, Official UK weekly, and Norwegian weekly album and singles chart data, save custom Imports source paths, browse sortable album and track tables, save searches, filter Search albums by rated-track, album-rating, loved-track, source-specific chart rank/debut, Origin Country include/exclude lists, missing-origin ranges, and MusicBrainz artist type/gender/lifecycle fields, filter Search tracks by imported chart rankings and entry dates, exact loved min/max ranges, Origin Country include/exclude lists, and MusicBrainz artist type/gender/lifecycle fields, build ranked album or track charts with include/exclude genre filters, album/track-rating and loved-track ranges, min/max rating-completeness ranges, MusicBrainz Origin Country include/exclude filters, MusicBrainz artist type/gender/lifecycle filters, source-specific chart ranking and entry controls, and in-place genre suggestions, explore album and track arrivals in the standalone seasonal/fullscreen Timeline, display-only table-header sorting inside the current ranked set, resizable square cover-grid artwork, and smooth 300×300 hover previews for compact album covers throughout Search, Charts, Timeline, and related album lists, save chart configurations, expand the `scores` genre group in include/exclude genre filters, export filtered result sets with optional Search export columns for IDs, cover metadata, Origin Country, and representative album filename/path data, find verified MusicBrainz artists, albums, and songs that are absent from the local library and save exact Discovery lists, keep wanted artists and albums in a persistent Wish List with MusicBrainz links, automatic post-import collection reconciliation, and authenticated Deemix/Deezer album availability searches, read a story-driven **Your Daily Edition** whose anniversary lead rotates through five chart-ranked owned albums every ten seconds, supports direct thumbnail selection and 10-to-100-year milestones, separates five artist birthdays and five memorials into tabs, and uses a smooth scroll-and-flash contents rail for every story shelf, alongside imported chart matches, unrated deep cuts on highly rated albums, MusicBrainz collection gaps, and rating-event recommendations, explore the earlier discovery dashboards for rating backlogs, loved outliers, genre clusters, artist constellations, and smart missions, analyze library health, rating burndown, time shape, loved density, catalog concentration, duration, outlier, decade progress, genre portfolio, metadata coverage, rating, and import dashboards, manage settings, switch between light and dark mode, remember the desktop window position and size between launches, choose default sidebar visibility and Origin Country flag/name display, drill into dedicated album detail pages with ordered track lists, loved-track hearts, and origin-country provenance, browse album artists with artist-level summary stats, a MusicBrainz Artist Info box for MBID, origin country, type, gender, life-span, and area details, album lists, MusicBrainz owned/missing pure album status, and cover boards, browse canonical genres with genre-level summary stats and album lists, and review Music Tools validation issue lists, including high-confidence collection-wide missing MusicBrainz albums, local albums absent from comparable pure official MusicBrainz album lists, library artists without usable MusicBrainz cache or overlay data, albums missing imported cover image records, and imported Billboard albums or singles missing from the library, with exports and a guarded whitespace cleanup action.

Search and Charts table views expose album, artist, and genre values as keyboard-focusable drill-down controls that open the corresponding dedicated page.

Music Tools includes **Owned MusicBrainz special releases**, which finds locally owned compilation, live, interview, and EP release-group types that are absent from each artist's pure Album list and shows the matched MusicBrainz type in the issue table and exports.

The repository also includes a standalone Python **Music Library Trimmer** under `Tools/library_trimmer`. It reads the app database and MusicBrainz cache without modifying either, limits work to an optional library root such as `D:\MUSIC`, excludes repeatable canonical genres with exact `scores` group expansion, enriches only MusicBrainz official-list candidates through cached and resumable Discogs searches, exports a human approval CSV, moves exact approved audio files into an external quarantine, and writes a per-file journal for undo. It never moves complete source directories or sidecar files.

The desktop app checks GitHub Releases for signed updates when it starts. Startup and recurring checks run in Rust and publish results to the UI; a minimized or hidden webview does not delay the schedule. Settings also has a manual Check now button, an Update now action when a version is available, and an Auto minutes interval for recurring background checks; installing an update closes, updates, and relaunches the app. An amber download badge appears on both the Windows taskbar icon and system tray icon while an update is available. The tray tooltip includes the available version, and left-clicking the tray icon restores and focuses the app.

The sidebar currently enables Search, Charts, Published Charts, Timelines, Discovery, Music Map, Completion, Wish List, Playlists, Statistics, Updates, Albums, Artists, Genres, Tools, Imports, and Settings. Press `1` through `9` to jump through the established numbered sections, `0` for Settings, `C` for Completion, `M` for Music Map, `P` for Playlists, `U` for Updates, `W` for Wish List, or `Y` for Timelines; keys still type normally while focus is inside text fields or other editable controls. Selecting a workspace by click or shortcut opens it at the top. The left navigation can be shown in full, icon-only, or hidden mode. On wide desktops the contextual detail sidebar follows the user's shown/hidden preference; at 1280px and below it becomes a closed overlay drawer so metrics and tables retain the full workspace width. The drawer closes on Escape, outside click, or workspace changes, and restores focus to its toggle. Details are omitted entirely when the current workspace or selection has no distinct contextual content, including Music Map, Completion, Playlists, Wish List, Timelines, Settings, and selection-based views before an item is selected. The Imports workspace requires a pre-import MusicBee delta review, supports safe cancellation and checkpoint resume during TSV staging, applies the staged snapshot atomically, exposes the generated import backup for immediate rollback, saves custom source paths, scans an `AlbumCovers` folder for folder-named images, links matching source images directly, skips covers that are already imported, extracts missing embedded MP3 artwork into the same `AlbumCovers` folder, imports yearly Billboard album chart CSV files with first-appearance month and ISO week data from `CSV_ALBUMS/`, and imports yearly Billboard singles chart CSV files with normalized `Date Entered` dates and ISO weeks from `CSV_SINGLES/`. Singles imports also use the CSV `Album` and `Label/Number` fields to select one canonical library copy: the official artist album is preferred, catalog suffixes such as ` - Columbia 38710` are removed only for matching, artist-owned releases are the next fallback, and a compilation remains eligible when it is the only copy. The Settings workspace can save and check a local MusicBrainz cache path, defaulting to `MusicBrainz/musicbrainz_cache.db`, preview/import app-owned MusicBrainz artist Origin Country rows with live done/left/succeeded/skipped/unresolved/failed feedback and a searchable coverage report, preview/import MusicBrainz artist information rows for type, gender, born/founded, and died/dissolved data with a live import window, sync app-owned MusicBrainz overlay rows after the user chooses a shared `.sqlite3` path, configure optional Last.fm portrait enrichment, and manage app update checks.

Official UK albums and singles import from weekly CSV rows in `CSV_ALBUMS_UK/` and `CSV_SINGLES_UK/`, retaining exact chart dates, rank movement, peak, weeks on chart, and source/item links. Norwegian VG Lista albums and singles import from `CSV_ALBUMS_NO/` and `CSV_SINGLES_NO/`. The unofficial Norwegian Ti i Skuddet singles list imports from `CSV_TIISKUDDET_NO/`, while the Norwegian-language Norsktoppen singles chart imports from `CSV_NORSKTOPPEN_NO/`; original ranged rank text, points or voting details, notes, chart details, exact dates, and source links are retained alongside normalized searchable ranks. Album imports select Billboard, Official UK, and VG Lista by default, while singles imports also select Ti i Skuddet and Norsktoppen; each source can be toggled independently and a failed source does not stop the others. Every weekly row is retained in its own chart table, and matching library rows receive the best rank and earliest chart week for fast Search, Charts, Timeline, and Luna use. Schema 77 indexes every singles chart table (Official UK, VG Lista, Ti i Skuddet, Norsktoppen, and Billboard) on `(artist_key, title_key, rank)`, so peak lookups by printed artist and title, such as Aurora's track chart peaks, read a few index entries instead of the whole table.

Settings is split into **General**, **Providers**, **AI**, **Data & Backups**, **MusicBrainz**, **Updates**, and **Diagnostics**. A sticky section switcher keeps the active area close at hand, supports click and arrow-key navigation, and changes to a three-column layout at the supported 1040px minimum width. Only the selected section is shown, while every section remains mounted so unsaved drafts and live operation state survive switching between areas.

## Two-sided mixtapes with Jev

The mixtape editor and side previews follow the app's **Settings → General → Dark mode** preference, including notes, role controls and locked selections.

Open **Playlist Builder → Two-sided mixtape** to make a C90-style mix. Give Side A and Side B separate musical briefs and minute limits (45 each by default). Load a local candidate search, use a launched Search/cohort source, or choose **Use current draft**. The shortlist spreads up to 60 tracks across artists from at most 500 local results; tracks without a known positive duration are excluded. Review the candidates, exclude any you do not want, and optionally add musical notes before scoring. Use Search's filters and handoff for a more specific source.

Configure an OpenRouter key under **Settings → AI → Jev & OpenRouter**. The desktop backend stores it in Windows Credential Manager, independently of the OpenAI key, and supports replacement, removal and a small paid connection test. Debug builds also support `OPENROUTER_API_KEY=...` in the gitignored repo-root `.env`; secure storage takes precedence. Keys are never returned to the UI after saving or included in catalog data, exports or logs. Production builds do not load project `.env` files.

**Score with Jev & build** explicitly sends the reviewed titles, artists, album artists, albums, genres, years, briefs and notes to OpenRouter/TypeSafe. File paths, filenames, ratings and listening history stay local. The integration pins `typesafe/jev-1.13` through OpenRouter's [Decisions API](https://openrouter.ai/docs/guides/community/jev-tutorial). Six independent descriptive scores per candidate judge each side's atmosphere and the four roles: **opener**, **builder**, **breather**, and **closer**. The app normalizes them and combines atmosphere, role and local rating with your weights, following TypeSafe's [composite scoring pattern](https://docs.typesafe.ai/patterns/composite-scoring). Scores and confidence are model judgments; metadata can be sparse. This is thematic sequencing, without audio analysis or beat-matching. Titles and descriptions come from local templates.

Code fits both duration ceilings, prevents duplicate tracks, and enforces artist/album repeat caps across the whole tape. **Lock** keeps a selection's exact side, position and role; **Lock transition** protects both neighboring tracks and their order. **Swap** chooses an unused candidate for that role only if the complete tape still meets its limits. Change role choices, reorder unlocked tracks, or adjust weights and **Rebuild from saved scores** without new API calls. Changed briefs, notes or candidates require rescoring; **Build locally** remains available without a key or network and uses ratings and exact constraints rather than thematic judgments. Contradictory locks/limits and failed API calls leave the existing draft unchanged. The bounded greedy sequencer may leave unused time and reports when it cannot fill around a lock; it does not promise a globally optimal packing.

**Save playlist** retains the two sides, notes, roles, locks, weights, candidate pool and scores. Saving remains explicit. Existing Aurora and Tonehavn readers receive the exact flat **Side A → Side B** sequence through their normal catalog loading/publication paths. **Export M3U8** preserves that order with side comments; Markdown includes the side/role arrangement. Saved mixtapes cannot enable Smart refresh, which would replace their curated order. Saving checks that selected catalog identities and durations are still current. Native Aurora/Tonehavn playback is a separate device check.

## Smart playlists

The **Saved playlists** list reads the stored playlists immediately, without waiting for Smart rule evaluation. It shows **Loading playlists…** during the initial database read and a retry action if that read fails. Automatic Smart playlists refresh in the background while the saved list remains available; this refresh preserves the draft you have open.

Saved Playlist Builder results can be turned into **Smart playlists**. A Smart playlist keeps its saved SQLite filters rather than treating the original track IDs as permanent membership, so a rule such as loved tracks from 1980 through 1989 is reevaluated after a successful MusicBee import, in the background when the Playlists page opens, or from **Refresh rules**. The playlist shows its local matching count, last refresh time, and any rule evaluation error. Direct Search handoffs that contain an explicit list of track IDs remain snapshots and must be rebuilt as a rule-based Playlist Builder recipe before Smart mode can be enabled.

Plex integration was removed in 0.159.0. Schema 60 preserves saved playlists, their exact track order, Smart rules, and local evaluation state while removing Plex mappings, cache, and synchronization schedules. Music Library no longer reads Plex settings or tokens and makes no Plex requests. Existing Plex playlists, server data, and any previously stored profile or credential are left untouched. Local M3U8 export and the Aurora/Tonehavn catalog workflows remain available.

## Cover thumbnails

Desktop artwork uses the asynchronous `cover://localhost/<kind>/<id>?size=96|300|600` protocol (`http://cover.localhost/` in Windows WebView2). IDs resolve through a reusable read-only catalog connection; image bytes no longer pass through IPC as full-size base64 strings. Images load lazily and decode asynchronously, while missing or unreadable artwork keeps the existing album/artist fallback.

The app creates WebP thumbnails under `appData/thumbs/`, preserves aspect ratio and transparency, and never enlarges small originals. Cache identities include the artwork ID, indexed revision, source path, source modification time and byte length, and requested size. Windows unversioned URLs redirect without caching to source-versioned URLs with a one-year immutable browser cache and ETag validation. Native schemes on Mac/Linux deliver the cached thumbnail directly with ETag revalidation, avoiding unsupported scheme redirects. Imports, catalog refreshes, restores, portrait sync, and cover enrichment refresh mounted artwork, including previously failed images. Only the latest source revision for each ID and size stays on disk; restores and import rollbacks close the thumbnail reader before replacing SQLite files.

Cover imports prewarm all three sizes after the catalog transaction commits; portrait and Library Completion downloads use the same bounded background queue. If the queue is full, images are generated on demand. Thumbnail generation has file, dimension, and allocation limits and is serialized to keep image memory bounded. Original archived artwork and MP3 files are unchanged. The Mac archive-root mapping remains supported; browser preview continues to use its sample images. No new setting or reimport is required. The `thumbs` folder is disposable and regenerated as needed.

## External provider requests

The backend uses one lazy HTTP connection pool with a versioned `MusicLibrary/<version>` User-Agent and the project's contact URL. All MusicBrainz lookups share one process-wide request gate, including retries, so concurrent workspaces cannot multiply the request rate. This follows the [MusicBrainz rate-limit and identification guidance](https://musicbrainz.org/doc/MusicBrainz_API/Rate_Limiting); other applications and other Music Library processes on the same public IP still have their own traffic.

Provider reads use host-specific pacing, exponential backoff with jitter for HTTP 429/503, and both forms of `Retry-After` (seconds or an HTTP date). Discogs response quota headers adjust its pacing. Backoff and a short circuit breaker are shared by host, so one provider's outage does not delay other providers. Long server-requested waits fail promptly and defer later requests instead of occupying a worker for the entire delay. Existing response-size limits, metadata caches, and offline fallbacks remain in their feature modules.

MusicBrainz starts are spaced at least 1.1 seconds apart with no accumulated burst. Reads make at most three attempts; after repeated failures the circuit pauses that provider for 20 seconds and allows one recovery probe. GETs have a default 30-second queue/retry/response budget, with existing feature-specific overrides. The retained ureq 2 transport has a separate 10-second connection timeout. Proxy discovery is centralized through ureq's environment-proxy support.

AI requests and NZB downloads share the connection pool without automatic replay. Deezer account validation and authenticated audio downloads retain private agents to isolate session cookies and preserve download-specific settings.

## Album reviews

Selecting an album in **Albums** resolves its CritiqueBrainz release group from an app-owned MusicBrainz decision when one exists, otherwise by an exact MusicBrainz album-title and artist match. The review panel loads the strongest available community review, preferring English and then Norwegian text, and shows the contributor, optional one-to-five rating, language, exact Creative Commons license, and a direct CritiqueBrainz link. Long reviews expand in place and **Refresh** bypasses the local cache.

SQLite schema version 51 caches available reviews for 30 days and unavailable results for seven days; a failed refresh keeps the last usable text visible. Review text and its attribution are stored together so cached display retains the original author and license. No provider key is required. These are openly licensed CritiqueBrainz community reviews.

## Artist imagery

**Artists → Overview** and selected **Career Peaks** cards automatically load MBID-keyed fanart.tv portraits, HD logos, and backgrounds. If no fanart.tv portrait is available, the app resolves the linked artist's Wikidata `P18` image through Wikimedia Commons. Each Commons image includes its author, per-file license, license link when supplied, and original file page; source credits are available under the artwork. Album covers and artist initials remain the fallback when no portrait is available.

Configure **Settings → Providers → Artist imagery · fanart.tv** with a **project API key** and an optional **personal API key**, then choose **Save & test**. Replacing keys replaces the pair; leave the personal field blank to store only the project key. Keys live in Windows Credential Manager, outside SQLite, browser storage, logs, and backups. Installed builds use stored credentials. Development builds can read `FANART_TV` (or `FANART_TV_API_KEY`) and optional `FANART_TV_PERSONAL_KEY` from the ignored `.env`; the development source is shown explicitly. Removing stored keys does not remove a development environment key.

**Refresh artwork** checks the selected artist. **Sync 50 artists** processes the next 50 uncached or expired catalog artists, prioritizing those with the most albums, through Activity Center with cancellation between artists. Commons works without any key. The cache refreshes after seven days (one hour after a provider failure), keeps previous images during temporary outages, and checks artist identity before publishing a result. A changed MusicBrainz link or provider configuration triggers a new lookup. Artists without a saved identity use only an unambiguous exact MusicBrainz match; ambiguous artists keep their cover fallback. Explicitly ignored or unlinked MusicBrainz artists are not searched again.

Downloaded images stay under app data `artist-images`, while schema 65 stores the attribution and cache state in the catalog. Portraits appear throughout Artists, Artist Index, Timelines, Discovery, and similar-artist views using local 96/300/600 px thumbnails; hover a portrait for its cached credit. Logos preserve transparency; logos and backgrounds also use ID-only local thumbnail URLs. Database backups include credits and cache metadata; downloaded artwork and derived thumbnails can be retrieved again when unavailable on another computer.

## Artist biographies

Opening an artist's **Overview** resolves its saved MusicBrainz MBID to a Wikidata item and then an English Wikipedia article, with Norwegian Wikipedia as the fallback. If the saved identity is missing or produces no usable biography, the app searches MusicBrainz by the library artist name and accepts only one exact, case-insensitive, score-100 match before following the same verified Wikidata/Wikipedia path. This covers display variants such as `KISS` and `Kiss` without guessing from a loose Wikipedia title; ambiguous names remain unavailable until linked from **Artist info**. The biography loads automatically, can be refreshed explicitly, expands in place when long, and always shows the Wikipedia article link plus CC BY-SA 4.0 attribution.

SQLite schema version 50 caches the biography text, MusicBrainz MBID, Wikidata ID, Wikipedia language/title, source URL, state, and refresh times by normalized local artist key. Available text is refreshed after 30 days, unavailable results after seven days, and a failed refresh keeps displaying the last usable cached biography. No provider credential is required; only public MusicBrainz, Wikidata, and Wikipedia requests leave the device.

## Last.fm popularity, similar artists, and related albums

**Settings → Providers → Last.fm metadata** stores a read-only API key in Windows Credential Manager; the Last.fm shared secret is not used. Opening an artist's **Overview** loads `artist.getTopTracks`, matches the result against tracks that are actually in the local library, and shows the first five Popular Tracks with visible Last.fm attribution. **Show more** expands the list to as many as ten owned matches, while **Refresh** explicitly requests a new artist snapshot. Artist lookups prefer a saved MusicBrainz ID and fall back to the library artist name with Last.fm autocorrection when the ID result fails, is empty, or does not match an owned track; Last.fm's canonical spelling is retained in the cached provider rows.

The same Overview also loads `artist.getSimilar` and presents up to 12 listener-related artists in **In your library** and **Explore** groups. Local matches prefer MusicBrainz MBIDs and fall back to normalized artist names; owned cards reuse local portraits or representative album covers and open the local Artist page, while missing artists and the complete result link open Last.fm. Missing cards can also be added directly to the Wish List: an exact MusicBrainz match is retained when available, normalized duplicates are suppressed, the source artist remains visible as provenance, and the wish automatically completes when a later import adds that artist locally. Match percentages are Last.fm relationship scores, not local play counts. An optional accessible **Artist constellation** preserves that shelf and visualizes its first eight results; selecting a first-hop artist can explicitly expand up to six second-hop connections, with at most three branches per root artist and no third hop. Expansion is serialized, reuses the schema-52 relationship cache, and keeps stale cached branches usable offline. Solid nodes are owned locally, dashed nodes are missing, arrow keys traverse the graph, and the equivalent list view provides direct local or Last.fm navigation. Discovery reuses these cached relationships for its **Because You Played / Loved** shelf and falls back to canonical genre links when an anchor has not been enriched yet.

Album pages derive up to 12 **Related Albums** from documented Last.fm API data: `album.getTopTags`, `tag.getTopAlbums`, and the existing `artist.getSimilar` relationship signal. Results are ranked by shared album tags with a similar-artist boost, then split into **In your library** and **Explore**. Each card shows the tags and artist relationship that support it; owned albums open locally and missing albums retain their Last.fm link plus a direct Wish List action. The action uses an exact normalized MusicBrainz release-group match when available, prevents duplicate artist/title or MBID wishes, records the recommending source album, and hands off to local Album navigation after import. This is an API-derived recommendation, not a copy of Last.fm's private website ranking.

Opening an album track list reuses that artist snapshot and requests `track.getInfo` only for album tracks whose popularity is missing or stale. Tracks with positive listener evidence are ranked by listeners, then play count and track order; the leading three receive a 🔥 marker in both Albums and the Artist Cover view. A track without usable listening evidence is not given a flame.

SQLite schema version 49 stores artist refresh state and normalized track popularity independently of transient imported track IDs. Schema version 52 stores directed similar-artist snapshots and their ranked relationship scores. Schema version 53 stores API-derived related-album snapshots and local album matches. Successful responses honor provider cache headers with a seven-day fallback, unavailable tracks are retained for 30 days, and stale cached data remains usable when a refresh fails. Text is cached; Last.fm credentials are never stored in SQLite, logs, browser storage, or backups.

## Album singles

**Settings → Providers → Album singles** (**Find singles for 25 artists**, or **Find singles for all artists** for one long background job) marks album tracks that MusicBrainz lists as official singles. It checks artists you linked to MusicBrainz first, then artists the shared MusicBrainz artist cache matched by name only; those unconfirmed matches are shown only when one of your albums is in that artist's MusicBrainz discography (or two of your tracks match singles), otherwise the result is kept but hidden. It spends one rate-limited request per distinct MusicBrainz artist (plus one per album whose MusicBrainz release group is already cached, at most 25 per artist), and skips artists whose result is up to date, so run the 25-artist button repeatedly, or use the all-artists button, to cover a large library. An artist is checked again when you add or remove albums for them, when you link them to a different MusicBrainz artist, or after 90 days; **Recheck every artist** forces one more pass over everyone. Artists you link for the first time are picked up the next time you start or continue a run. The panel shows how many artists are checked (and how many are matched by name only), the confirmed singles, a progress bar with a time estimate while a run is active, and **Pause**, **Continue** and **Cancel**; finished artists are always saved, so a paused or interrupted run carries on where it stopped. The job only touches the catalog in short bursts, never while waiting on MusicBrainz. A `single from` link in MusicBrainz is trusted. A title match is **confirmed** only when the single was first released from one year before to three years after the album's **Year** (never its Release Year, which is often a reissue; an album with no Year cannot be confirmed this way); other matches are saved as **possible** and never displayed. Live, remix, demo, DJ-mix and compilation groups are ignored, and version tags like "(Single Version)" are ignored when matching. Results are stored in the `track_singles` table (schema versions 68 to 71), which Aurora (0.53.0 or newer) and Tonehavn read from the shared catalog to show a 💿. Discogs is not used yet, and MusicBrainz coverage is incomplete, so a missing 💿 does not prove a track was never a single.

## Fully rated album history

Open **Statistics → Rated albums** to browse albums whose tracks have all been rated. The history updates automatically after Aurora successfully syncs ratings to Music Library. Each row shows the cover, album artist, album title, **album year** (not reissue/release year), genre, artist origin country, number of tracks, album length, Album Rating, Album Score, and date recorded. Open an album by clicking its cover or title.

Search by artist/title and combine genre, country, album-year ranges, inclusive local date ranges, and date evidence. Sort by newest/oldest date, highest/lowest score, highest rating, artist, album, or year. Results are paginated; filters and sorting stay selected when opening an album and returning.

Each album appears once at its **first recorded completion**. Later edits or reimports do not move that date. The recorded date is the successful library-sync time, which may be later than the original Aurora rating when sync was delayed. An album that was already fully rated when first recorded is labeled **First seen fully rated**; its original completion date is unknown. Older complete albums with no dated evidence show **Date unknown** and are excluded by date filters. Metadata, ratings, and scores reflect the current catalog. Historical entries remain if ratings are later cleared or an album is removed, with explicit status labels and only the details available from the journal. The history is local and reads the existing rating journal without changing MP3 tags.

## Year, month, and week in review

Open **Statistics → In Review** for a calendar **Year**, **Month**, Monday–Sunday **Week**, or **Rolling 12 months** ending on a chosen date. Use the date field or previous/next controls to revisit earlier periods; your selection stays when opening an album or artist and returning. Calendar boundaries use your computer's time zone and account for daylight-saving changes. Current periods are marked in progress and stop at the report time; comparisons use the full preceding period.

The review shows first-recorded album additions and new artists, recorded album ratings given, newly rated tracks on existing albums, completion gained in percentage points, plays, and the previous period's values. It includes most-played artists, albums, and tracks; the most-played album first heard during the period; genres of added albums; and the largest net album-rating changes. Album and artist links open their existing library views, preserving reviewed same-name artist identities. Unmatched plays count toward total plays but stay out of library rankings.

**Taste drift** reconstructs the latest recorded 4★+ album ratings at each UTC year end, carrying earlier ratings forward. Its last year stops at the selected review period, and up to twelve years appear. Stacked bars show genre shares; **Show exact genre shares** provides counts and percentages for every genre. Genre labels come from the current catalog because historical labels were not snapshotted. Missing/removed albums have an explicit unknown group.

**Export Markdown** saves the full report, comparisons, genre shares, and calculation notes. **Share PNG card** creates a 1200 × 1000 summary with collection totals and listening highlights. Desktop exports go to the app-data `exports` folder with a copyable path; browser preview downloads illustrative sample exports. Reports are calculated locally without an AI or provider request.

History coverage is shown on the page. First-recorded introductions include the initial library import; re-adding the same album does not count as a new introduction. “Album ratings given” counts non-empty album-rating changes, while “Newly rated tracks” sums positive rated-track gains on existing albums, not individual star clicks. Completion compares saved rated-track shares and is unavailable without a baseline. New artists use current reviewed identities. Discovery means first heard in **imported history**, so missing older plays can make a familiar album look new. The expandable calculation notes and Markdown export retain these limits.

## Listening history

**Settings → Providers → Listening sources** imports what you actually play and matches it to library tracks, while **Statistics → Listening** displays listening summaries and ranked insights. Plays are read-only copies; Music Library never scrobbles or edits a provider account.

- **Last.fm:** enter your Last.fm user name. History is read with `user.getRecentTracks` using the API key saved in **Settings → Providers → Last.fm metadata**.
- **ListenBrainz:** enter your user name and, if your listens are private, an optional user token. The token is kept in the system keychain and is never stored in SQLite.
- **Aurora:** no account is needed. Aurora sends plays through the `recordPlays` bridge operation (see [Aurora batch intake bridge](#aurora-batch-intake-bridge)).

**Import history** reads the whole account the first time; after that, **Sync new plays** reads only plays newer than the last completed sync. A sync runs in the Activity Center and can be cancelled. The sync point only moves forward when a sync finishes, so an interrupted or failed sync is repeated without missing or doubling plays. A play that a second source reports within ten minutes of the first is counted once; repeated plays from the same source are kept. **Remove plays** deletes one source's imported plays so they can be imported again.

Plays are matched by artist and title using the same loose name rules as charts and the Wish List, so case, accents, `&`/`and`, punctuation, and reissue suffixes such as "(2011 Remaster)" do not prevent a match. When a song exists on several albums, an exact Aurora file path wins, then the album named by the play, then the album credited to the song's own artist. Matches follow the current catalog and are refreshed automatically after an import changes it.

The Listening tab shows total and matched plays, plays per month, and these lists:

| List | Shows |
| --- | --- |
| Most played, Top albums, Top artists, Top genres | Ranked by plays for all time or the last 30, 90, or 365 days. Top artists use each track's Artist, not its Album Artist |
| Recent plays | Every imported play with its source |
| Rediscover | 5★ tracks last played more than three years ago |
| Unplayed 5★ | 5★ tracks with no play in the imported history |
| Least played 4★+ | Albums rated 4★ or higher, fewest plays first |
| Not in library | Played songs that match no library track |

Album names open the album in Timelines. SQLite schema version 63 adds the `listening_plays`, `listening_sources`, and `listening_identity_links` tables, so plays travel with the catalog database and its backups.

In **Search → By metadata**, open **Advanced filters → Listening history**. In **Charts**, look under **Advanced chart controls**. Filter by minimum or maximum plays, an inclusive last-played date range, or the number of days since an item last played. Set **Maximum plays** to **0** to find items with no recorded plays. Combine **Minimum plays** of **1** with **No plays in the last N days** to find music you’ve played before. Enable **Plays** and **Last played** in the table columns, or choose either as a Charts ranking for albums, tracks, or artists. Album counts sum plays across linked tracks, and artist charts credit the track artist within the selected scope.

**Smart Playlists → Rules** offers the same filters and can sort by plays or last played. Refresh the playlist to reevaluate it against the latest recorded plays. **Discovery → Rediscover** shows tracks rated 4 stars or higher that you’ve played before and haven’t played in the past year. Open a track, play or queue it in Aurora, or use **See all** to open the matching Search.

## Artist Loved Tracks and Chart Busters

Artist pages include two deferred local-data tabs alongside Overview. **Loved Tracks** lists every local track marked loved, with album, year, rating, duration, and oldest/newest, title, or rating sorting. **Chart Busters** includes matched local songs from every US Published Charts series plus the annual Billboard singles rankings, Official UK Singles, VG-lista, Ti i Skuddet, and Norsktoppen. Opening Chart Busters prepares the bundled US archive automatically if needed; a preparation message remains visible while this runs.

Each chart has its own section with its full name, country badge, and song count. Use **All countries**, **US**, **UK**, or **NO** to narrow the sections. A song appears once in each matching chart, while the headline counts unique songs. Sorting applies within each chart: oldest/newest first, best peak, most weeks, or title.

US weekly sources show first/last archived appearance, distinct archived weeks, and best observed position. Duplicate source rows or overlapping books do not inflate weeks. Archive boundaries are not proof of an original debut or a complete chart run. Annual Billboard rankings remain separate, report their stored entry date and best annual rank, and leave last date/weeks blank. Matching uses normalized complete artist/song credits and the existing singles aliases; unrelated artists, live versions, and remixes are not merged merely because titles resemble each other.

## Background schedules

Rust owns the recurring Music Doctor (five minutes), MusicBrainz overlay, and app-update schedules while the desktop process is open. Only saved interval/path changes reconfigure the corresponding job. Switching artists, changing workspaces, and editing an unsaved path do not reset a deadline. Overlay auto-sync reads the saved shared SQLite path; **Sync now** explicitly saves the current draft before syncing. Jobs do not overlap another run of the same work, and missed timer ticks are skipped instead of replayed in a burst. These schedules stop when the process exits.

Rust also checks the catalog revision through the existing read-only SQLite query every second, then pushes changes to the UI. Notifications remain pending while the window is hidden or a refresh fails; a successful acknowledgement triggers one follow-up refresh. Returning to the window also checks the current revision immediately. Library Completion and Artist Discovery stream queue status after claims, provider transitions, completed checks, and pause/resume/retry actions. The UI subscribes before reading an initial snapshot, so re-entering a workspace catches up without recurring progress polling.

## Music Doctor quality integration

**Settings → Data & Backups → Music Doctor** connects to `%APPDATA%\com.musicdoctor.desktop\music-doctor.db` by default. The source database is opened read-only and is never migrated or modified by Music Library. **Save and check** validates its schema, **Sync now** refreshes the app-owned cache immediately, and **Sync new Music Doctor scans automatically** checks at startup and every five minutes while the app is open. A sync runs only after Music Doctor reports a completed scan; changing the MusicBee import or Music Doctor scan makes the cache stale and eligible for refresh.

The sync matches MusicBee rows to Music Doctor audio by a Unicode-lowercased, normalized full Windows path rather than by transient track IDs. This keeps quality data attached when an import rebuilds the track table and also handles non-ASCII path casing. The app stores only a materialized cache of matched quality, album summaries, unmatched Music Doctor audio, file problems, and aggregate format/bitrate statistics in its own SQLite database (schema version 48).

Albums and Search expose measured format and bitrate, support min/max bitrate filters, mixed-quality-only filtering, and bitrate sorting. Music Tools adds **Audio below 320 kbps**, **Albums with mixed audio quality**, **Music Doctor audio not in library**, and **Music Doctor file problems**. Re-run Music Doctor after adding or upgrading albums; the next background or manual sync replaces the cache with the newest completed scan.

## Updates

The standalone **Updates** workspace is a permanent, searchable audit trail of meaningful library changes detected when an import is applied. Its **Activity** view keeps the chronological event ledger, while **Artists** rolls the complete filtered history up by normalized artist rather than only summarizing the current 50-row event page. Artist rows separate track impact from album impact—for example, `34 tracks removed · 3 albums removed` or `12 tracks added · 1 album added`—and mixed metadata/rating activity is reported as an overall change count. A dedicated **New artists** section shows true first appearances and the date each artist was added; adding another album to an artist that already existed does not classify that artist as new. While the native app is visible, it checks the latest completed catalog revision once per second and immediately when the window regains focus, so Aurora bridge commits refresh Updates and the active catalog view without reopening Music Library.

New albums, removed albums, metadata changes, track-count changes, and track-rating changes receive distinct icons, labels, and colors. Summary cards and controls filter either view by status, date, artist, album, field, value, description, or import source, while selecting an Activity entry opens its exact old value, new value, source import, timestamp, and event ID. Artist names and artist-summary rows open the Artists workspace with that artist searched and selected. Newly recorded album additions and removals preserve the album's track count so artist totals can report exact track impact; older ledger entries created before version `0.112.0` still show their known album count without inventing a missing track total.

SQLite schema version 45 stores these events in the append-only `library_updates` table. Applying another MusicBee export rebuilds the current track and album snapshot without clearing this history. The history is part of the app database, so the rolling SQLite backups remain the disaster-recovery copy if the disk containing the database itself fails.

MusicBee can generate new `<Album Unique Id>` values after a disk recovery or full rescan. During import comparison the app first uses the exact ID, then falls back to a normalized artist, album title, and year identity only when that identity occurs exactly once in the previous library. This preserves continuity instead of reporting an unambiguous 40,000-album rescan as removals and additions. Duplicate editions or otherwise ambiguous identities are never merged by guesswork.

## Timelines

The **Timelines** workspace now groups Charts, Genres, and Artists. The Artists tab presents the chosen **Career Peaks** design: each row combines a circular artist portrait, a year-spanning career line, and album peaks whose height represents either imported chart performance or the user's own Album Score. Every peak carries a small square album marker; hovering it opens the app's 300×300 cover preview with the album title and year. Selecting an artist illuminates that career while gently fading the others, reveals the strongest albums as larger cover markers, and opens a compact summary in a dedicated side rail so late-year peaks remain unobstructed. The artist, genre, year, and display-size filters use the same framed control treatment as the Genre timeline, while the overview strip keeps the complete time range visible.

**Charts** mode gives Billboard and Official UK the greatest and equal influence at 42% each, with VG Lista supplying the remaining 16%. **My Scores** mode normalizes saved Album Scores within the visible cohort. Both modes support artists that can be added or removed, canonical genre include/exclude filters including the `scores` umbrella, exact From/To years, and Top 7/12/20 display sizes.

Optional artist portraits are configured under **Settings → Providers → Last.fm metadata**. Only a Last.fm API key is required; the API secret is not used by the read-only artist lookup. **Sync 50 portraits** deliberately enriches one bounded batch, caches the downloaded images locally and records them in SQLite, and can be repeated until coverage is complete. Career Peaks, Artist Index, and Artist detail reuse the same cache. If enrichment is unavailable, the UI falls back to a representative album cover and then the artist's initial. SQLite schema version 46 stores this shared portrait cache.

## Music Map

Music Map visualizes the local library's app-owned MusicBrainz origin data without using Spotify. At world scale it shows country totals, including artists whose available origin is only a country. As the map zooms in, exact MusicBrainz begin-area IDs appear as a separate clustered area layer; country-only artists are never assigned to a made-up city or region.

Each country and area is colored by its album-weighted biggest canonical genre. Circle size can represent artists, albums, or loved tracks, and the map can be forced to Countries or Areas instead of the automatic zoom-aware layer transition. Search accepts country, area, and genre names. Selecting a location opens its genre share, counts, and representative local artists; selecting an artist continues into the existing Artists workspace.

Music Map includes a collapsed **Luna commands** area scoped to the selected country or precise MusicBrainz area. Country questions use the stored origin-country cohort; area questions use every locally mapped artist for that exact area, not only the 24 representative artists shown in the inspector. Luna receives the place label and can request the same bounded local summaries, groups, or up to 50 names used by current-view questions; paths and the rest of the library remain local.

The first **Enrich places** run resolves exact MusicBrainz area IDs and ISO country codes against Wikidata coordinates and stores the results in the app-owned SQLite map cache (schema version 28). Later map loads use that local cache. Refresh preserves previously resolved coordinates when Wikidata does not return a candidate. The OpenFreeMap basemap and coordinate refresh require internet access; local country/area aggregates and cached coordinates remain in SQLite. Basemap data is attributed to OpenFreeMap and OpenStreetMap contributors.

## Library Completion

Library Completion is the command centre for finding charted albums that are missing from the imported collection. Its local scan compares normalized artist and album keys across Billboard 200, Official UK Albums, and VG Lista data, merges the evidence for albums found in more than one source, and ranks candidates without making any provider requests. Chart evidence only proves that an album is absent locally, so every new row remains explicitly **Unverified** until a provider confirms its album type. The **Workbench** combines the queue with an evidence dossier, persistent **Wanted**, **Needs review**, and **Not for me** decisions, and direct handoffs to the existing Wish List and Deemix search flow. Its **Charts**, **From**, and **To** controls scope the complete local chart dataset before the 5,000-row Workbench cap, so source- or era-specific searches are not limited to whichever candidates happened to rank globally first. Each provider row has its own explicit **Not checked**, **Checking**, **Checked · verified**, **Checked · no exact match**, **Checked · multiple matches**, or **Failed** badge, so MusicBrainz and Discogs outcomes remain visible independently.

The **Artist discovery** view expands that mission across both album and singles charts. It merges artists from Billboard 200, Billboard Hot 100, Official UK Albums, Official UK Singles, VG Lista Albums, VG Lista Singles, Ti i Skuddet, and Norsktoppen, then removes normalized matches found in local album artists, track album artists, or track artists. A trailing Norwegian chart marker such as `[NO]` is discarded before artist matching and display. Dedicated **Show**, **Charts**, **From**, and **To** filters can focus the queue by workflow state—including only rows still marked **Unverified**—or scope the full local candidate set to any individual album or singles chart and overlapping year range before the 5,000-row display cap. The **Unverified** view keeps its original membership and ordering while verification results update row classifications and actions in place; **Scan local charts**, changing the source/year request, or re-entering the view rebuilds the snapshot and removes artists that no longer qualify. Repeated weekly rows and raw artist-key variants are collapsed into one summary per chart, such as `Peak #34 · 44 appearances · 2017–2023`. The resulting queue is entirely local until you select artists for verification. Its slow, persistent background worker resolves an exact MusicBrainz artist, caches only official primary Album release groups without secondary types, and independently asks a configured Discogs provider for an accepted studio-album master. Provider outcomes, chart provenance, progress, ETA, pause/resume, failure retry, and manual MusicBrainz identity review remain visible. Every manual identity candidate includes a direct **MusicBrainz** link to its exact artist page alongside the separate **Check identity** action. The queue preserves both the selected artist and the scroll position when completed verification data refreshes. Nothing is added automatically: **Add artist to Wish List** is enabled only after MusicBrainz confirms official studio albums, and the existing Wish List Artists card receives the cached missing-album summary. SQLite schema version 44 stores artist verification results, decisions, and resumable queue batches without replacing any imported chart table.

The **Coverage Atlas** summarizes owned albums, verified missing albums, and open gaps by chart source and decade. Selecting a cell and choosing **Review candidates** fetches the complete source-and-decade cohort directly from SQLite, outside the global 5,000-row Workbench cap, and opens it as a focused campaign with separate loaded, awaiting-verification, and verified counts. **Verify this cohort**, **Verify selected**, and the dossier's **Verify album** action add work to one persistent provider queue. Explicit selections are resolved against the complete local candidate set even when an album sits outside the globally loaded top 5,000 rows. The queue checks MusicBrainz first; a configured Discogs fallback runs only after MusicBrainz returns no exact match or an ambiguous result. MusicBrainz requests remain spaced by at least 1.1 seconds, while Discogs calls are serialized 1.2 seconds apart. The queue survives app restarts, recovers interrupted checks, and exposes the active provider, progress, ETA, pause, resume, and failed-item retry controls. Results are cached by candidate identity so completed albums are not requested again, while Workbench refreshes preserve the selected album and queue position.

MusicBrainz verification searches with structured album-title and artist fields, accepts only an exact normalized artist/title match, excludes release groups carrying Live, Compilation, or another secondary type, and rechecks the pure Album for at least one Official release. Discogs fallback requires one exact master match whose key release is accepted, preserves the exact artist and title, includes an Album format marker, and carries none of the Compilation, Live, Mixtape, Unofficial Release, Bootleg, DJ Mix, Single, or EP markers. A Discogs ambiguity remains **Manual review** instead of being promoted. Each item ends as **Verified**, **Manual review**, or **Failed** with separate locally stored provider evidence; the dossier states which provider verified it and the queue reports how many confirmations came from Discogs. Verification never adds an album to the Wish List automatically. A completed run offers **Review verified**, every verified dossier provides **Add to Wanted**, and MusicBrainz no-match rows retain both manual MusicBrainz review and **Try fallback** when Discogs is configured.

Phase 2C adds an on-demand **Find cover** action after an album is verified. MusicBrainz-verified albums request the release group's 500-pixel front image from Cover Art Archive; Discogs-verified albums request the primary image attached to the confirmed master. JPEG and PNG responses are limited to 5 MB, accepted only from trusted provider/archive hosts, and cached under the app data directory. Artwork state is stored independently as checking, cached, unavailable, or failed, and **Check again** retries only the image request—an unavailable cover never changes the album's verified status. SQLite schema version 43 adds the persisted cover provider, source, cache, MIME type, message, and check time.

## Requirements

- Node.js 20 or newer
- Rust toolchain compatible with Tauri 2
- Python 3.10 or newer for the optional Music Library Trimmer companion CLI
- A MusicBee TSV export with the columns listed in `SPEC.md`
- Internet access is required to load Music Map tiles, enrich new MusicBrainz area/country coordinates, load or refresh album reviews from MusicBrainz/CritiqueBrainz or artist biographies from Wikidata/Wikipedia, verify Library Completion candidates or Wish List additions through MusicBrainz or Discogs, enrich verified covers, search artist discographies, validate/search a configured Deemix connection, connect/search/download/share through Soulseek, or download articles from a Usenet provider; local Prowlarr access is also required for Usenet searches, while cached reviews and biographies, the Library Completion album and artist chart scans, and Coverage Atlas remain local
- An OpenAI API key is optional and only required for Ask Luna search, chart, current-view and Music Map place questions, Library analyst reports, Playlist Builder recipes, outside-library Discovery recipes, and global Music Research
- A Deezer ARL is optional and only required for the Deemix proof-of-concept connection and Wish List album searches; no Deemix GUI or separate service is required
- A Soulseek username and password are optional and only required for Soulseek Wish List searches, downloads, and sharing; the client runs inside this app, so `soulseek_forever`, Nicotine+, or SoulseekQt does not need to be running
- Prowlarr with an enabled Usenet Audio indexer is optional and required only for Usenet Wish List searches; the default URL is `http://127.0.0.1:9696`
- A Usenet provider account is optional and required only for native NZB downloads; Newsgroup Ninja defaults to `news.newsgroup.ninja` on encrypted port 563, and UnRAR is required to unpack RAR-based releases automatically

## Install

```powershell
npm install
```

## Development

Commit reusable source, scripts, and project documentation. Git ignores local assistant files in `.codex/`, browser diagnostics in `.playwright-mcp/`, the optional `.github/hooks/impeccable.json` hook, Python bytecode caches, and the root-level library-trimmer manifests, apply journals, backups, and review CSVs. Keep trimming journals and backups until any recovery work is complete; ignoring them leaves the files on disk. Other CSV/JSON files and shared GitHub hooks remain eligible for version control.

Run the web UI only:

```powershell
npm run dev
```

The web-only Vite view uses a mock runtime state for layout work. Start the Tauri desktop app to import local TSV files, access SQLite, save searches and settings, and write exports.

Run the full desktop app:

```powershell
npm run tauri:dev
```

The desktop dev shell loads Vite from `http://127.0.0.1:1420/`, matching the loopback host used by `npm run dev`. Vite ignores the local `musicbee-library.tsv` export, `AlbumCovers/` archive, US, UK, and Norwegian chart folders, and `MusicBrainz/` cache folder during development so large library data cannot stall the dev server watcher. If the Tauri window opens but stays blank, make sure port `1420` is free and restart `npm run tauri:dev`.

## Music Library Trimmer

The companion CLI uses only Python's standard library. Validate the real app database and configured MusicBrainz cache without making any changes:

```powershell
py Tools\library_trimmer\library_trimmer.py --json doctor
```

Preview the candidate count for the intended cleanup scope without calling Discogs:

```powershell
py Tools\library_trimmer\library_trimmer.py --json candidates `
  --library-root "D:\MUSIC" `
  --exclude-genre scores `
  --exclude-genre soundtrack `
  --exclude-genre synthwave
```

Run or resume the first 500-candidate Discogs batch with the same scope:

```powershell
py Tools\library_trimmer\library_trimmer.py scan `
  --library-root "D:\MUSIC" `
  --exclude-genre scores `
  --exclude-genre soundtrack `
  --exclude-genre synthwave `
  --out trim-manifest.json

py Tools\library_trimmer\library_trimmer.py scan `
  --library-root "D:\MUSIC" `
  --exclude-genre scores `
  --exclude-genre soundtrack `
  --exclude-genre synthwave `
  --out trim-manifest.json `
  --resume
```

Public Discogs reads work without credentials. For authenticated limits, set `DISCOGS_TOKEN`, or set both `DISCOGS_CONSUMER_KEY` and `DISCOGS_CONSUMER_SECRET`; credentials remain in environment variables and are never saved in repository files, manifests, caches, CSV files, journals, or output. The personal token takes precedence when both methods are present.

Every trimmer command reports what it is currently doing to stderr. Long stages show live counts, percentage, processing rate, and ETA; Discogs rows also identify cache versus network work, and file operations identify preflight, hashing, move, verification, journal, and undo stages. Interactive terminals reuse one live status line where practical, while redirected logs receive periodic checkpoints. `--json` remains clean on stdout. Review imports automatically accept UTF-8, Excel UTF-16/UTF-32, and Excel Windows-1252 files with comma, semicolon, or tab delimiters.

The complete review, apply, undo, credential, JSON-output, and raw read-only request workflow is documented in [Tools/library_trimmer/README.md](Tools/library_trimmer/README.md). `apply` previews by default; moving files additionally requires imported CSV approvals, `--execute`, and `--confirm MOVE_APPROVED`. The quarantine must be outside the selected library root. After accepting the result, rescan in MusicBee, export a fresh TSV, and use the app's normal import preview/apply workflow.

## New-release radar

**Discovery → New Releases** follows every album artist available in **Artists**, plus artists on your Wish List. **Coming soon** shows dated announcements from today through one calendar month ahead; **Recently released** covers the previous 30 days; **Weekly digest** shows today through the next seven days. Filter by artist/title or release type (albums, EPs, singles, and other releases), hide albums already owned, open the MusicBrainz source, and **Add to Wish List** with the release-group identity preserved. Discovery also has a **New & upcoming** shelf beside the Daily Edition. These are live radar views, including when you browse an archived Daily Edition; they do not rewrite the saved edition.

Select any artist and open **Artists → New Releases** for that artist's announcements. Discovery's artist links open the same local Artists page. The radar uses the sitewide [ListenBrainz fresh releases API](https://listenbrainz.readthedocs.io/en/latest/users/api/misc.html#explore-api), so your library is matched locally and is not uploaded to a listening account. Matching prefers verified MusicBrainz links, imported artist information, and unambiguous exact names in your configured local MusicBrainz cache. Exact single-artist feed candidates without a local identity are checked with MusicBrainz in batches of at most 20 per refresh. Names with multiple possible identities stay unresolved; link them in **Artists → Artist info**. Coverage and last-check time appear beneath the complete radar.

The feed is saved in SQLite schema 64 and refreshed on opening after 24 hours or when the local date changes. **Refresh** checks immediately. Provider failures keep saved releases visible with an explicit stale warning; an incomplete or oversized response never replaces the saved feed. Dates depend on MusicBrainz announcements, and undated or partially dated releases are omitted. A one-month horizon uses the corresponding date next month, clamped to month end. The radar reuses the optional ListenBrainz token saved in **Settings → Listening history**; anonymous access works where the endpoint permits it. Web preview labels its illustrative releases as sample data.

## Luna Search, Charts, Current-view Questions, Library Analyst, Playlists, Discovery, and Music Research

Table columns in **Search**, **Charts**, **Albums** (including album tracks), **Artists** (including artist albums), and **Genres** (including genre albums) can be resized with the mouse. Drag the divider at the right edge of a column heading to widen or narrow it; the other columns keep their widths and the table scrolls horizontally when needed. Widths are remembered on this device separately for each table and album/track mode, including optional columns that are hidden and later shown again. Double-click a divider to restore that column's default width. You can also focus a divider and press **Left/Right** to resize, hold **Shift** for larger steps, press **Home** to reset, or **Escape** to cancel a drag. Click the heading text to sort as before.

Search is organized as a progressive, results-first workflow. Its global text search, Album/Track switch, title, artist, included/excluded genres, and library year range stay visible while the result table begins in the first screen. Text criteria support **Contains**, **Does not contain**, **Equals**, and **Starts with**, including Display Artist exclusion in both album and track results. The **Album artist** and **Display/Track artist** fields in Search, Charts and Albums take several comma-separated names (`Genesis, Phil Collins`) and match any of them, or with **Does not contain** exclude all of them. The full text is also tried as one name, so `Earth, Wind & Fire` still works, and double quotes keep a comma-containing name together (`"Earth, Wind & Fire", Chicago`). Rating, lifecycle, MusicBrainz, metadata, file, scoring, sort, row-limit, and table-column controls remain available in a collapsed **Advanced filters** drawer, whose summary reports active hidden filter groups. A nested **Chart filters** disclosure groups source-specific Billboard, Official UK, VG Lista, and track-only Ti i Skuddet and Norsktoppen rank/debut controls so future charts can be added without lengthening the main form. The two track-only source cards remain visible in Albums mode and provide a one-click switch to Tracks, where their rank and debut fields become available. Optional album and track columns distinguish each source's peak rank and debut; every chart column can be removed from the table. The right sidebar's **Make a Playlist** action immediately creates a local draft from every track matching the current Search filters and ordering, resets pagination, and opens the populated review surface without calling Luna. Search's filter-building and current-result Luna tasks share one collapsed **Luna commands** area with **Find and filter** and **Ask these results** modes.

Charts follows the same progressive pattern. Search, Table/List/Grid, ranking, direction, included and excluded genres, and library year stay visible while the current ranking begins in the first screen. Result limit, built-in presets, lifecycle, MusicBrainz, scoring, completeness, source-specific columns, cover size, and export controls live in a collapsed **Advanced chart controls** drawer with an active hidden-control count. Its nested **Chart filters** disclosure groups Billboard, Official UK, VG Lista, and track-only Ti i Skuddet and Norsktoppen ranges; in Albums mode the two singles-only cards stay visible with a one-click switch to Tracks. Charts can rank albums or tracks by Official UK or VG Lista peak rank/debut, and tracks by Ti i Skuddet or Norsktoppen peak rank/debut. Chart-building and current-ranking Luna tasks share one collapsed **Luna commands** area with **Build a chart** and **Ask this chart** modes. Choosing **Artists** next to Albums and Tracks turns Charts into an artist ranking: most albums, tracks, 5 star tracks, loved tracks, charted albums, charted tracks, 100% rated albums, or highest average album score. Albums count for their Album Artist and tracks for the track's own Artist. Click any column header to rank by it, and click the active header again to flip the direction. Set **Rated album threshold (%)** (default 100, for example 85) to change what counts as a rated album, and **Minimum rated albums** to hide artists with fewer of them. Tick **Avg score from 100% rated albums only** (which tracks the active rated album threshold) to calculate **Avg score** using only albums meeting that threshold, excluding explicit album ratings on less-rated albums. Tick **Separate artists** to split collaborating artist credits (separated by `&`, `and`, `,`, `;`, or spaced `/` and `+`) so each individual artist receives the credit's albums, tracks, chart hits, and scores—for example merging **Brian Tyler & Breton Vivian** into **Brian Tyler** and **Breton Vivian**, while keeping known bands (such as **Earth, Wind & Fire**, **Simon & Garfunkel**, and **Florence + The Machine**) and matched MusicBrainz groups intact. **Minimum/Maximum albums** and **Maximum rated albums** bound the counts from the other side. It filters by included and excluded genres, years and origin countries, and by artist type, gender, and born, died, founded and dissolved years. A year range or **Exclude years** normally limits which albums and tracks are counted, so with 1980–1989 an artist's 1960s albums are left out of every column. Tick **Use years to pick artists, count their whole career** to use the years only to choose artists (an album or track in those years) while all their albums and tracks count. With it, 1980–1989 and **Maximum rated albums** 0 lists artists active in the 1980s who have no fully rated album from any decade. Charted counts use Billboard, UK and VG Lista for albums and those plus Ti i Skuddet and Norsktoppen for tracks by default; each source can be switched on or off under **Advanced chart controls**. The **Lesser charts (Published Charts)** list there can also count tracks that reached any Published Charts series, such as Mainstream Rock Tracks, with one **Include all lesser charts** button. The Chart Library saves the open tab: clicking a saved chart switches to Albums, Tracks or Artists and restores its ranking and filters, and each saved chart shows which tab it belongs to. The Chart Library export buttons (CSV, TSV, XLSX, JSON, TXT) export whichever tab is open: the Albums or Tracks list, or the full Artists ranking with the current sort and filters.

Discovery, Playlist Builder, and Statistics use the same collapsed **Luna commands** treatment for outside-library discovery, playlist planning, and Library analyst controls. Reopening a saved discovery or analyst report, or launching Playlist Builder from a Luna/cohort action, expands the relevant command area automatically; the page's results and dashboards remain visible while the large input surface stays out of the way by default.

Timelines is a dedicated dark workspace with **Charts**, **Genres**, and an **Artists** placeholder for the next timeline. Charts opens **Albums through the years** and **Tracks through the years**. A source switch chooses **US · Billboard**, **UK · Official Charts**, or **NO · VG Lista** in either mode, plus track-only **NO · Ti i Skuddet** and **NO · Norsktoppen**; the selected source drives the available years, dated cohort, rank ordering, badges, and playlist handoff. It lets you move among chart years and Spring, Summer, Fall, Winter, Christmas, New Year, and full-year presets, or build a custom period from one month or a month range that can wrap across December. Every item in the chosen period appears as an artwork card with its title and artist always visible; track cards also name the chosen source album, so missing artwork remains identifiable. A newly selected period starts in an explicit **All weeks** view; choosing a week filters the artwork, counts, selected item, custom-order scope, and playlist handoff to that week, while choosing **All weeks** or another period restores the complete snapshot. The strip defaults to chronological first chart appearance and can instead be ordered in either direction by score/rating, selected-source rank, title, or artist. Track mode shows one canonical library copy per charted song. **Custom order** starts from the visible order and lets you select a card, move it earlier or later, and reset it. The visible order is handed to Playlist Builder with the exact period or selected-week cohort. You can also select individual cards, open the chosen item, jump to Search, and enter true fullscreen mode with 300×300 hover artwork. The cinematic decade ribbon uses luminous decade nodes, long cover connectors, and a subtly animated selected-year light stage; reduced-motion preferences keep the lighting static. Narrow windows switch to a compact focus view with scrollable artwork and responsive period and order controls. Chart appearance is used as the historical marker and is not presented as a verified retail release date.

Genres opens the **Genre constellation**, where each horizontal cloud is built from real album dots and smoothed density contours. **Dots** keeps individual albums prominent, while **Density** emphasizes the overall shape of each genre through time. Selecting a cloud or its left-hand label illuminates that genre, gently fades the others, and opens a compact card with its observed span, peak year, and album count; selecting an album dot opens the album itself. The overview strip preserves the complete temporal silhouette, while the filter drawer provides include and exclude tokens, the **Scores** umbrella (film, TV, animation, anime, and video-game scores), editable year bounds, and Top 7/12/20 controls. Large result sets evenly sample album dots for legibility without changing the density counts.

Search and Charts include Ask Luna query controls powered by the exact `gpt-6-luna` model. A filter request such as `Top AOR albums from 1984 under 45 minutes` is translated into the app's existing typed filters (`Genres: AOR`, `Year: 1984`, `Minutes max: 45`) and Album Score descending sort. The desktop app validates that structured plan and runs the resulting query against local SQLite. Filter compilation sends no album or track rows to OpenAI.

Ask Luna also recognizes direct questions. For example, `How many Billboard No. 1 albums have I rated with 100% completeness, and how many do I have left to rate?` applies only the Billboard-rank cohort filter, then automatically uses the same bounded local inspection as Ask about this view. The exact answer opens after that one submission; `left to rate` combines partially rated and unrated albums instead of filtering them away. Multi-part count and comparison questions do not need to be split into separate prompts.

Chart-source wording stays source-specific. For example, `Give me all the nr. 3 albums in the VG Lista charts from 1980 to 1989` applies VG Lista rank 3 rather than Billboard rank 3, while `Find albums that were on VG Lista but not Billboard` combines a VG Lista presence filter with missing Billboard data. Track requests such as `Find Norsktoppen number-one singles that debuted in summer 1989` use Norsktoppen rank and ISO debut-week fields without substituting Ti i Skuddet, VG Lista, or Billboard. Luna supports source-specific presence/missing checks, ranges, sorting, chart ranking, and Playlist Builder recipes, and rejects Ti i Skuddet and Norsktoppen fields in album view because both lists are singles-only.

Bounded numeric requests are supported as typed ranges. For example, `Albums from artists who died between 1985 and 1989` activates the artist-death filter and applies `Died year: 1985–1989` before searching locally.

Billboard debut-time requests compile to the same local ISO-week range used by Search, Charts, and Playlist Builder. For example, `Relive the summer of 1989` covers June through August 1989 using album chart-debut weeks; this is first Billboard appearance data, not an asserted retail release date.

Unrated and random requests are also explicit local operations. For example, `10 random albums from 1989 that I haven't rated yet` applies `Missing: Album rating`, `Year: 1989`, and the Random sort; SQLite selects the random sample locally.

Search and Charts also include **Ask about this view**. Questions such as `Which artists appear most often?`, `How many are unrated?`, or `What stands out about these albums?` operate on a snapshot of the active filters. Search questions inspect all filtered matches unless the question explicitly asks for the top/first N in the active ordering. Chart questions stay inside the displayed ranked result limit, and an explicit smaller top/first N narrows every overview, group, and named-list inspection to those same leading rows. Luna must call one strict `inspect_current_view` tool; the desktop app then executes only validated local SQLite operations. A question can request one to three compact inspections: an exact overview, up to 20 grouped values, and/or up to 50 named albums or tracks. File paths, filenames, database files, covers, saved objects, the complete result set, and arbitrary SQL are never sent. Album, track, and artist names are sent only when the user explicitly asks a question whose answer needs a bounded named list.

After Ask Luna answers a Search or Chart question, the same field becomes a follow-up prompt. References such as `Can you list the albums I haven't rated 100% yet?` inherit the previous query scope; the app sends Luna only the preceding question, its concise query summary, and its bounded answer. Luna returns a new standalone filter plan, SQLite applies it locally, and the resulting one-to-five-turn conversation is stored in the local snapshot and included in Markdown exports. A dedicated **Not fully rated** filter includes both partially rated and unrated albums without rounding the condition to 100%.

Each current-view answer reports the number of matching rows, local analyses, names shared, and combined token usage. Questions are stateless rather than an accumulating chat history, which keeps context and cost bounded. The two-step tool flow normally makes two paid API requests: one to choose the local inspection and one to answer from its compact result.

Statistics includes **Library analyst** for collection-wide insight without using the library as a prompt. Choose Overview, Rating backlog, Taste profile, Catalog balance, or Metadata health, then optionally add a focus question. Luna must call one strict `inspect_library_profile` tool and can request no more than four compact sections from overview, rating progress, catalog shape, taste signals, metadata health, and recent change. SQLite calculates those sections locally by reusing the Statistics aggregates.

The Statistics page also includes **Countries in your library**, a scrollable horizontal bar chart over every stored MusicBrainz origin country. **Artists** ranks current-library album artists by country, while **Albums** ranks their local albums; both views sort descending and keep the exact count, full country name, and flag visible on every row, resolving code-only stored names such as `RO` to their canonical English country names.

**Statistics → Rating progress** opens the Year Ledger. Select one or several canonical genres (combined as OR), optionally exclude genres, then enter an exact **album Year** range or choose a decade. Year is separate from Release year. Commit year inputs with Enter or by leaving the field. Every year in the inclusive range appears in chronological order, including years with no matching albums; scroll the ledger for long ranges. Albums without a Year are excluded. Green represents fully rated albums (all tracks rated), amber represents partial albums, and red represents unrated albums. **Left to finish** is partial plus unrated. Every bar uses a fixed 0–100% scale: green, amber, and red show the fully rated, partial, and unrated shares of that year’s albums. The green share matches **Complete %**; years with no albums have an empty bar. Album counts remain in the adjacent columns, and segment tooltips show both counts and percentages. Click a year for its summary, or a colored segment/count to open those albums in Search. **Browse remaining albums** includes every album below 100% completeness. The selected genres, year range, and year remain when returning from Search. Existing dashboards remain under **Overview**.

Statistics and the in-library Discovery dashboards are operational rather than read-only. Select an actionable mission, heatmap cell, artist, genre, album, decade, year, rating band, metadata gap, loved-density group, duration/track-count group, catalog leader, outlier, or rating event to activate one consistent dock. The dock labels its result count explicitly as albums or tracks; a genre row in **Loved density** opens the individual loved tracks while retaining the contributing album count and total track count as aggregate context. **Open in Search** carries the exact typed cohort request into Search, **Save view** stores it immediately with the saved searches, and **Build playlist** opens Playlist Builder with the same request locked as its local source. Luna can plan targets and sequencing but cannot widen that source unless **Clear cohort source** is used.

Library analyst context contains bounded counts, percentages, rating buckets, timestamps, genre labels, and decade groups only. It never contains raw album or track rows, album/track/artist names, paths, filenames, covers, saved objects, source paths, or arbitrary SQL results. The structured report shows one to five evidence-backed findings, up to three useful next questions, the profile-section and aggregate-point counts, and combined token usage. Selecting a useful next question runs that follow-up analysis immediately. The Focus question clears when any analysis starts, while the submitted question is retained in the request and saved snapshot. It is stateless and normally makes two paid API requests: one to choose aggregate sections and one to produce the strict report.

The fixed sparkle button beside the global top-right controls opens one contextual **Luna** command center from every workspace. Its six explicit modes are Plan & filter, Ask this view, Analyze library, Build playlist, Discover outside, and Research music. The selected mode always shows an **Attached context** badge and a mode-specific **Privacy boundary** before the user continues. Plan/Ask launches the appropriate Search or Chart command area, analysis opens Library Analyst, playlist/discovery modes open their workspaces, and Music Research runs inside the shared panel.

Successful Ask Luna Search/Chart queries, Ask about this view answers, Library analyst reports, and Music Research conversations are saved automatically to one local **Snapshot history** in the Luna panel. Explicitly saved playlists and outside-library discoveries appear in the same chronological timeline without becoming automatic saves. Each AI entry stores the original prompt, exact typed AI output, creation time, and the current library import/count state in SQLite schema version 21; a direct Search/Chart question stores its exact answer with the compiled local request, current-view answer snapshots retain the filtered request they were based on, and research snapshots retain their selected page context, citations, usage, and latest five exchanges. Reopening costs no tokens and makes no OpenAI request. Search and Chart query snapshots reapply their saved filters to the current library, so result rows can reflect later imports, and open a readable saved-snapshot document with the original request, direct answer when present, Luna interpretation, active filters, view/sort limits, chart setup, and recorded library state. Current-view answers, Library analyst reports, Music Research conversations, saved playlists, and saved discovery lists reopen in their owning workflow. Individual history items can be deleted, and they are included in normal SQLite database backups. The OpenAI key is never stored with them.

**Playlist Builder** turns a natural-language request such as `A 45-minute AOR mix from the 1980s with no artist repeated` into one strict track-filter recipe. Only the request is sent to Luna. SQLite searches at most 500 matching local candidates and selects at most 200 tracks using the requested ranked, variety, discovery, or random strategy plus bounded per-artist and per-album repeat caps. A request such as `Discover unrated deep cuts from highly rated albums` combines a missing track-rating filter with album-rating ordering and local discovery selection. Launching it from an insight carries the exact typed cohort request locally and displays a removable source badge; that source is never sent to Luna. Search's **Make a Playlist** path is separate: the matching local tracks are loaded directly in Search order and no OpenAI request is made. Track, album, artist, path, and filename rows are never sent to OpenAI.

The result is a reviewable draft: every track row shows its year, numeric rating when present, and a heart when loved; rename the draft, reorder or remove tracks, then explicitly save the exact ordered playlist for later use. Luna-planned drafts remain capped at 200 selected tracks, while direct Search drafts save and export every matching track and reveal large review lists in 500-track batches. Saved playlists reopen without an OpenAI call or token cost, record the source library import/count state, participate in normal database backups, and can be updated or deleted. Export writes a UTF-8 `.m3u8` file containing the selected local paths. SQLite schema version 22 adds this saved-playlist storage.

Discovery includes **Find what your library is missing** for requests such as `Find me 5 artists with releases from 1992 that I don't have`, `Show me 8 AOR albums from the 80s missing from my library`, or `Find 10 synthpop songs from 1984 I don't own`. Luna receives only the request and returns a strict recipe containing the entity, count, exact year or inclusive year range, year interpretation, and explicit genre/country/keyword filters. Decade wording such as `1980s`, `80s`, `'80s`, and `’80s` becomes the inclusive 1980–1989 range; bounded wording such as `from 1982 through 1987` is also supported. For a request such as `artists from 1992`, the default interpretation is artists with a verified 1992 release; `formed in 1992` is treated separately.

The desktop backend makes one bounded MusicBrainz search, spaces request starts by at least 1.1 seconds, keeps the source and evidence visible, enforces the exact year or inclusive year range against every returned item, and excludes owned candidates against local SQLite using MusicBrainz IDs where available plus normalized artist, album, and song identities. No library rows, owned-name lists, paths, filenames, covers, or database files are sent to Luna or MusicBrainz. MusicBrainz may return fewer unowned results than requested, which the UI reports rather than inventing candidates. Result links are limited to HTTPS MusicBrainz artist, release-group, and recording pages.

Outside-library lists are saved explicitly rather than automatically. A saved list retains the exact verified result order, Luna recipe, MusicBrainz evidence, creation time, and source library import/count state. **Add missing items to Wish List** stores every still-unlisted artist or album in the verified cohort in one action; songs remain outside the artist/album Wish List model. Reopening does not call Luna or MusicBrainz, saved lists can be updated or deleted, and they participate in normal SQLite backups. SQLite schema version 23 adds this storage.

## Wish List

Use **Wish List** to keep wanted artists and albums separate from the music already in your collection. **Add artist or album** searches MusicBrainz directly from this workspace and lets you choose the correct catalog match before anything is saved. Artist additions request only Album release groups, then verify the selected artist's official pure Album releases—primary type Album with no Compilation, Live, Remix, DJ-mix, Soundtrack, or other secondary type—against imported albums and completed downloads; EP and other release-group categories are not required, and an artist with no missing official albums—or no official albums at all—is explained and not added. Album additions re-confirm that the selected MusicBrainz release group still exists, is a pure primary Album with no secondary type, and has at least one Official release before saving it. You can also add an album from a selected artist's **MusicBrainz Discography**, add an artist/album from a **Find what your library is missing** result, or save missing Similar Artist and Related Album recommendations in place. Duplicate MusicBrainz and normalized name identities are ignored, recommendation provenance is shown on each item, each item can be removed manually, and MusicBrainz artist/release-group links remain available from the list.

The list is local SQLite data included in normal database backups. Whenever Wish List opens—and immediately after a successful MusicBee import—the app compares album wishes against the current library and removes albums you have acquired. Artist wishes created as general MusicBrainz discography trackers remain after the artist enters the library; Similar Artist recommendation wishes complete once that artist appears locally. Each persistent artist card shows its current missing official-album count, and an eye control reveals the missing album titles and years on hover or keyboard focus. This viewport-aware panel opens above or below the control as space permits, escapes card clipping, and scrolls internally for long discographies. The count includes normalized albums already imported into the library plus completed Deemix receipts. Completed Deemix downloads also retain local receipts so album wishes and artist-discography rows can show a persistent **Downloaded** badge. SQLite schema version 24 adds Wish List storage, while schema version 31 adds the download receipts.

Configure Deemix under **Settings → Providers** by choosing a download folder and pasting the ARL from your own Deezer session. The folder is selected through the bundled native Windows picker and stored as the ordinary `deemixDownloadPath` app preference; it can be cleared at any time. Choose FLAC lossless, MP3 320 kbps, or MP3 128 kbps as the preferred output and one of two album-folder layouts: flat `Artist - Album (Year)` folders (the default) or nested `Artist/Album (Year)` folders. **Quality fallback** is enabled by default and accepts the best available format per track in the order FLAC → MP3 320 → MP3 128; choose **Exact quality only** to reject lower-quality substitutions. The Rust backend validates the account before storing the ARL as a generic credential in Windows Credential Manager. The frontend receives only configured status, account name, Deezer user ID, country, and reported high-quality/lossless capability; the ARL is not written to SQLite, settings JSON, browser storage, logs, exports, or backups and cannot be revealed by the UI. SQLite schema version 29 adds the folder preference, schema version 30 adds the quality and organization preferences, and schema version 32 adds the fallback preference.

Configure Soulseek in the same **Settings → Providers** section. Enter a username, password, and download folder, then choose **Save & connect**. Soulseek has no separate sign-up form: the network creates an account when an unused username connects with its password for the first time. The app connects directly from its Rust backend, automatically reconnects when enabled, persists download state across restarts, and keeps the password in Windows Credential Manager. Account settings contain only the username, server, download path, and connection preferences.

Configure Usenet under **Settings → Providers**. Keep the Prowlarr URL at `http://127.0.0.1:9696` when it runs on the same PC, then copy the API key from **Prowlarr → Settings → General → Security**. Enter the username and password issued by the Usenet provider, choose a download folder, and select the connection count; Newsgroup Ninja is prefilled as `news.newsgroup.ninja`, encrypted port 563, with eight of the provider's available connections. **Save & test** checks both the Prowlarr system API and NNTP authentication before reporting the setup ready. The Prowlarr API key and news password are stored separately in Windows Credential Manager and are never returned to the frontend, written to SQLite or JSON settings, logged, exported, or included in backups.

Album wishes expose a separate **Search with Usenet** action. The backend asks Prowlarr only for Audio-category results, keeps NZB/Usenet rows, and ranks them against the wanted artist, album, and year. Results show their indexer, age, size, grab count, category, and title-match score. **Download NZB** retrieves the NZB through the authenticated local Prowlarr proxy, connects directly to the configured news server over TLS, downloads article segments across the selected number of connections, decodes yEnc data, verifies advertised per-segment CRCs, and reports live NZB, article, verification, extraction, completion, and failure states in the persistent Wish List transfer queue.

Usenet work happens in an app-owned hidden staging folder beneath the selected download directory. Install `par2cmdline-turbo` and make `par2.exe` available on `PATH`; the app also detects `C:\Tools\par2cmdline-turbo\par2.exe` and the corresponding Program Files location directly. For an NZB with PAR2 data, the downloader separates the payload, optional metadata, base PAR2 index, and recovery volumes. It downloads the small index with the payload, verifies the staged release, and only when recovery is needed downloads PAR2 volumes from smallest to largest, retrying repair after each volume and stopping as soon as the release is complete. Missing `.nfo`, playlist, artwork, or other optional metadata is not by itself treated as a failed audio download when the NZB has no usable recovery set.

A completed direct-file release is moved into `Artist - Album (Year)` after verification; a RAR release is extracted only after the PAR2 stage succeeds, using an installed UnRAR executable such as `C:\Tools\UnRAR\UnRAR.exe` or a standard WinRAR location. Existing album folders are never overwritten and completed copies receive numbered sibling folders. Missing articles and yEnc checksum failures preserve their sparse partial files and downloaded recovery data in stable staging, so retrying the same Prowlarr result can verify or repair that work before downloading again. **Clear finished** removes the history rows and any retained recovery staging for those releases; completed downloads are unaffected.

Soulseek sharing is opt-in. **Add folder** opens the native directory picker and indexes only that selected root; each root can be disabled without removing it, removed completely, or rescanned after the files change. The app advertises the enabled directory/file counts, answers bounded search and folder-list requests, and serves exact indexed files through one to three configurable upload slots. Nothing outside an enabled root is exposed, hidden/temporary files are skipped, changed files are rejected until the next rescan, and local share paths remain in the app's private Soulseek settings rather than SQLite or database backups. Sharing at least one useful music folder can make additional peers willing to return results or permit downloads.

Configure Discogs under **Settings → Providers** with the Consumer Key and Consumer Secret from your Discogs application. **Save & test** makes one authenticated database request before saving both values as a single generic credential in Windows Credential Manager; **Test connection** checks the stored credential and reports the current Discogs request allowance, while **Remove** deletes it. The key and secret are never returned to the frontend after saving and are not written to SQLite, browser storage, logs, exports, or backups. Consumer credentials are used only for public database verification; this phase does not request access to a Discogs user account or collection.

Album wishes expose **Search with Deemix**. Each search revalidates the stored ARL, queries Deezer directly over HTTPS, ranks album candidates against the wish's artist, title, and year, and labels them Exact, Likely, or Possible. Candidate links are constructed from numeric Deezer album IDs. **Download album** authorizes the selected release through the connected Deezer account, keeps Deezer-issued session cookies in an ephemeral in-memory cookie jar, refreshes a rejected CSRF/API token once, renews expiring track tokens, follows Deezer's alternate regional track source when the catalog entry cannot provide media, requests each track in the configured preferred format with the saved fallback policy, decrypts each media stream locally, and reports live metadata/artwork/download/tagging progress. The Deemix queue remains active for the app session, so leaving Wish List and returning restores the current album, track progress, queued jobs, completions, and failures. Alternate track sources still honor **Exact quality only**; a lower bitrate is accepted only when **Quality fallback** is enabled. Deezer artwork is optional: when no image is supplied or its image request fails, the audio still downloads with all available non-picture tags, the job completes, and the queue reports **Downloaded without artwork** as a warning rather than a failure.

Album wishes also expose **Search with Soulseek**. A 15-second live network search collects public audio results and groups them by peer and remote folder so a release appears as one source instead of a loose track list. Sources show format, file count, total size, free-slot or queue state, reported speed, sample rate, and bit depth. **Download release** queues every audio file in the folder into an app-owned album directory, retains the queue across restarts, resumes partial files where the peer supports it, validates the completed file size and audio contents, and streams live state back into Wish List. The selected source remains visibly attached to that transfer and distinguishes **Queued locally**, **Requesting peer**, **Peer queue #…**, **Connecting**, **Retrying automatically**, **Downloading**, **Paused**, **Downloaded**, and **Download failed**. Its progress panel shows completed files, aggregate bytes, percentage, current speed, ETA, and local transfer-slot use, while the detailed queue gives readable activity for each file. Newly searched **Albums found** stay above the global transfer history, and **Clear completed** removes finished Soulseek releases from that persistent history without affecting their downloaded files.

Before a download starts, the app checks its local receipt and expected destination folder. An existing album produces an inline warning with the exact path; **Download another copy** remains available and creates a numbered sibling folder without overwriting files. Artist wishes with a MusicBrainz ID expose one official-album search: the backend keeps only pure primary Album release groups with no secondary type and at least one Official MusicBrainz release, persists that verified snapshot for fast Wish List summaries, and matches each bounded result with Deemix. The initial artist search makes no Soulseek or Usenet requests. Once **Albums found** appears, every release has separate **Search Soulseek** and **Search Usenet** actions that run only when selected and show that provider's sources inline beneath the release. Each missing album also offers **Download with Deemix** when a Deezer match exists, while **Download all with Deemix** keeps the sequential bulk workflow.

Deemix depends on Deezer's unauthenticated public API (`api.deezer.com`) for album searches and the album details each download starts from. Deezer has announced that this API closes in January 2027. Once it answers like a closed API (a 401, 403, 404, 410 or 451 status, a body that is not JSON, or a Deezer OAuth or quota error), the Deemix actions fail gracefully:
- The Wish List shows a notice and disables its Deemix search and download buttons.
- Artist searches still list the official MusicBrainz albums, with their Soulseek and Usenet actions. Rows show **Deezer search unavailable**.
- Library Completion disables **Check Deemix**.
- The Deemix settings panel says why.

Artist searches also keep listing those albums when the stored ARL is missing or rejected. The backend remembers a closure for an hour before trying Deezer again, and `get_deemix_public_api_status` caches its probe (one small album search) for ten minutes. The ARL itself is only sent to Deezer's private gateway and media hosts, which are not part of the announced closure.

Downloads are built in an app-owned staging folder beneath the configured destination. Generated artist, album, and track names are sanitized for Windows; existing destination album folders are never overwritten; and the finished album folder appears only after every track is complete. Single-disc files use `01 Title.mp3` or `01 Title.flac`; multi-disc files use `1-01 Title.mp3` or `1-01 Title.flac`. MP3 files receive ID3v2.4 metadata and FLAC files receive equivalent Vorbis comments for title, artist, album artist, album, publisher, genre, release date/year, disc/track number and total, ISRC, copyright, composer/production credits when Deezer supplies them, barcode, explicit status, and Deezer source tags. The verified front cover is embedded in every track and also saved in the album folder as `cover.jpg` or `cover.png` according to its actual image format. Exact FLAC and MP3 320 kbps require the corresponding Deezer account capability. When Deezer supplies no full audio file at any accepted quality, the failure names every quality checked and explains why the incomplete album was not downloaded.

The Luna command center stays visible whether the right details sidebar is open or hidden. In **Research music** mode on Albums, Artists, and Genres, the panel attaches the currently selected album, artist, or genre as a context clue and shows that attachment before anything is sent. The selection guides the question without restricting it: a question can be directly about the selection, use it as a starting point, compare it with something else, or move into wider music research. Other workspaces deliberately open in General music research mode and do not silently inherit their filters, chart rows, or current-view analysis state.

Music Research uses the Responses web-search tool for factual history, discography, credits, chronology, reception, influence, comparisons, niche claims, and current facts. Cited HTTPS sources are shown under the answer and open in the system browser. If a question needs the user's collection, Luna may call one strict `inspect_selected_library_context` function. SQLite then returns exact summary counts plus at most 20 track names for a selected album or 20 album names for a selected artist/genre, ordered by chronology, rating, Album Score, or loved-track count. Paths, filenames, covers, saved objects, raw SQL, unrelated rows, and the database never leave the machine.

The compact conversation retains at most five completed exchanges and sends no more than the latest eight validated turns. Changing the workspace or selected entity clears the active conversation so facts from one selection cannot bleed into another. Every successful answer automatically saves the exact bounded conversation and page context in local Snapshot history. Reopening restores that context, Markdown answer, citations, and usage without calling Luna; entries can be deleted individually. Luna answers render safe GitHub-flavored Markdown, including headings, emphasis, lists, tables, quotations, and code. Raw HTML is ignored, remote images are not loaded, and only HTTPS answer links can be opened.

Every AI result surface includes **Export Markdown**: Ask Luna Search/Charts, Ask about this view, Library analyst, Music Research, Playlist Builder, and outside-library Discovery. The export includes the prompt, answer/report/plan, visible evidence and citations, relevant typed local request metadata, model/token metadata, and recorded library state when exporting a reopened snapshot or saved item. Reopened snapshots and saved playlists/discovery lists can be exported without another AI or catalog call. UTF-8 `.md` files are written to the app data `exports` folder; local audio paths and the OpenAI key are never included.

After any successful export—AI Markdown, Search/Chart data, album/artist/genre rows, Music Tools issues, MusicBrainz releases, or an M3U8 playlist—the app automatically copies the absolute output path to the Windows clipboard and confirms **Path copied** beside the readable filename. Paste it into File Explorer or another Windows dialog to reach the file directly. If clipboard writing is unavailable, the export still succeeds and the same confirmation provides a **Copy path** retry button. The desktop capability is write-only: the app cannot read clipboard contents.

Configure the OpenAI key in **Settings → Luna & OpenAI**. The desktop backend stores it as a generic credential in Windows Credential Manager and returns only configured/source status to the frontend. The key is not part of `AppSettings`, SQLite, browser storage, logs, exports, or database backups. Settings can test the connection and remove or replace the stored credential without displaying the existing key.

For temporary local development, a repo-root `.env` file containing `OPENAI_API_KEY=...` is supported by debug builds only. Secure Settings storage takes precedence over that fallback. `.env` and `.env.*` are gitignored, while `.env.example` remains allowed; `npm run security:check` enforces those rules. Production builds do not load the project `.env` file.

Each Ask Luna result shows input, cached-input, and output token usage when the API returns it. Requests use strict schemas, low reasoning effort, bounded outputs, and `store: false` instead of passing the database as context. Filter compilation, Playlist Builder planning, outside-library recipe planning, and Settings connection tests each make one small paid API request. A direct answer in the Search/Chart Ask Luna panel uses three paid requests total: one to compile the cohort and two for the bounded local tool-and-answer flow. Current-view questions and Library analyst reports use the bounded two-request tool flows described above. Music Research makes one API request when it can answer with web/general context and two when Luna first requests the bounded local selection; web-search tool calls add their separate tool charge. The panel reports whether web and local-library tools were used. Outside-library discovery additionally makes one MusicBrainz catalog request, which does not use the OpenAI key.

### Tagged album folder sync

On **Imports**, choose one complete album folder after you have tagged, renamed, and placed it in its final library location. Music Library reads MP3 ID3 fields directly: title, artist, `DISPLAY ARTIST`, album artist, album, track/disc number, genre, publisher, year, native or legacy `TDRL` release year, `LOVE RATING`, MusicBee-owned POPM half-star rating, verified legacy `Default`-owned POPM whole-star rating, and duration. A populated MusicBee `DISPLAY ARTIST` satisfies the track-artist requirement even when the underlying `TPE1` performer tag is missing or blank, matching Aurora's Artist editor and Inbox. Otherwise the scanner uses `TPE1`; tracks with neither value are rejected. Album Artist still prefers `TPE2`, then `TPE1`, then the display artist. This applies to folder imports, Aurora intake previews, and existing-folder synchronization without rewriting source tags. An explicit MusicBee rating takes precedence over the legacy fallback, and duplicate or unsupported rating frames fail closed. It does not search MusicBrainz or Discogs and it does not rename or move files.

The selected folder may contain disc subfolders but must resolve to one album and album artist. Linked path ancestors, mixed albums, duplicate MusicBee rating frames, and files other than MP3s or recognized artwork, playlist, checksum, and liner-note sidecars are rejected instead of being imported partially. Existing catalog identity is retained when the folder is already known; new albums receive an app-owned stable identity. Album Rating is calculated as the floored mean of the rated tracks, matching the observed MusicBee behavior for partially rated albums.

This first MusicBee-free bridge is deliberately a whole-catalog operation, not a direct incremental database writer. Music Library generates a compatibility snapshot from the active normalized tracks outside the selected folder plus the newly scanned MP3 rows, so app-owned catalog repairs are not reverted, then runs the existing staged delta preview. The active database remains live during preparation; suspicious removals are visible before apply. Before apply, Music Library rechecks the exact folder paths, ID3 bytes, and active catalog content; after acquiring the atomic write transaction it rechecks the folder and verifies that no catalog commit raced with that preflight. A stale preview is refused, and a rollback backup already exists before replacement starts. Embedded cover art remains a separate cover-import step. The legacy MusicBee TSV route remains available by entering a `.tsv` path.

### Aurora batch intake bridge

Version `0.145.16` also refreshes audio-file fingerprints during guarded album or exact-file sync. Repeating sync repairs older stale fingerprints even when the tags already match, allowing Tonehavn to import the corrected file identity without relaxing its media checks.

Automatic existing-folder synchronization accepts genre, rating, Love, and release-year edits without a whole-catalog import. Genre changes update the affected album and track search entries in the same transaction. Equivalent track-number formatting (`01` versus `1`) and blank/zero versus first-disc tags do not block sync; a conflicting embedded duration is checked against the audio stream. Changed file identities and unsupported metadata still require reviewed reconciliation.

Aurora can invoke the same executable without opening the Music Library window:

```powershell
music-library.exe --aurora-bridge <request.json> <response.json>
```

Protocol version 1 uses file-based JSON operations: `capabilities`, `previewBatch`, `previewMoveToInbox`, `applyBatch`, `syncExistingFolders`, and `recordPlays`. An intake preview receives one already-tagged album folder or a parent whose immediate children are album folders, plus one category id. `general` resolves to `D:\MUSIC`, `scores` resolves to `G:\_BACKUP\SCORES` and is labeled **Movie / TV / game music**, and `synthwave` resolves to `H:\Synthwave`. The bridge never looks up metadata, edits source MP3 tags, or renames album folders. A single nested `Disc 1`/`CD1`-style child is treated as part of the selected album; a non-disc child beneath an inbox is treated as the album folder, so its actual album-folder name becomes the destination name.

Preview validates every album and produces one scoped whole-catalog delta. An unoccupied canonical destination is an add. A same-named occupied destination becomes a replacement only when normalized Album Artist, Album, and Year match the Inbox tags; the preview reports old/new track counts, matched tracks, and existing rated/loved counts. `previewMoveToInbox` resolves one stable catalog album ID to its exact top-level library folder and requires an unoccupied monitored Inbox destination. Empty batches, unsupported files, linked/reparse paths, unrelated catalog changes, ambiguous identities, and source/destination overlap fail closed.

Apply revalidates the plan, catalog, source bytes, and destinations, then copies every album to an owned hidden staging folder on the destination volume. For replacements it atomically moves the verified original to a hidden recovery path before publishing the new folder; any pre-commit failure removes the owned new copy and restores that original. The commit guard validates the unchanged source, published copy, preserved recovery folder, and catalog state without comparing the newly published destination to the original release fingerprint. For move-back, the verified Inbox copy is published before the normal importer commits the album removal. Sources are isolated and deleted only after commit. Completed replacement receipts return the recovery path; cleanup uncertainty is reported without deleting unverifiable data.

`syncExistingFolders` accepts 1–32 canonical folders already present in the active catalog and synchronizes tag changes without moving files. Aurora may also supply an exact changed MP3 path: Music Library validates that it is a regular, unlinked, cataloged file inside the requested album and scans only that track for the common one-file path. Missing, multiple, ambiguous, stale, or unsupported targets retain the complete-folder safety path. Every scanner path uses the same MusicBee-first, verified legacy-`Default` POPM fallback, and the bridge advertises `defaultPopmRatingFallback` so Aurora can refuse an older unsafe helper while keeping its durable sync queue pending. Service callers can require `serviceExistingFolderSync`: existing-folder sync treats each configured absolute root as a containment boundary without separately enumerating that parent directory, avoiding false root-unavailable failures under a Windows service while still canonicalizing and link-checking the exact album folder and MP3. Ordinary and Windows verbatim drive prefixes are equivalent for that boundary match, so `D:\...` and `\\?\D:\...` resolve to the same configured volume. The bridge rejects paths outside configured library roots, linked/reparse paths, unsupported files, additions or removals, identity-set changes, and mutations outside the selected scope. When the exact catalog identity is unchanged and the edit is limited to rating, Love/Ban, or Release Year, Music Library updates only that album's existing raw track, normalized track, and aggregate rows in one guarded transaction, preserves track IDs, stored duration, and chart metadata, and records the completed import, Updates history, rating event, and whole-library rating snapshot without a whole-catalog stage or backup. It returns as soon as that transaction commits: wish-list membership cannot change during this scoped edit, and smart playlists already reevaluate current catalog rows when opened or refreshed. A scanner duration within one second of the stored value is treated as harmless rounding and does not rewrite catalog time. Blank catalog disc numbers and zero-valued MP3 disc tags are also equivalent for this guard, so legacy `disc=0/0` tags do not force a full-catalog fallback or alter the stored disc metadata. Any other metadata change or uncertain precondition returns a reviewed-reconciliation error without staging the catalog or creating a backup. Aurora 0.24.35 blocks that queued edit without retrying each overlay track, retaining the file edits and local overlays until reconciliation and a later retry. Broader changes require the reviewed Music Library import flow. Schema 57 first repairs canonical legacy half-star rows and their album aggregates so unrelated historical data cannot invalidate a correctly scoped edit. Discarded full-catalog staging is checkpointed promptly, and exact deprecated `music-library-aurora-sync-<24 hex characters>-before-import.sqlite3` backups are pruned to the newest safety copy without touching ordinary backups. Exact Aurora-owned `.<MP3 filename>.aurora-<positive operation id>.original.backup` recovery files are ignored during scanning; other `.backup` files still fail closed.

The bridge derives `%APPDATA%\com.local.musiclibrary\music-library.sqlite3` itself and does not require a Tauri window or `AppHandle`. For isolated development and tests only, `MUSIC_LIBRARY_BRIDGE_APP_DATA_DIR` can point bridge mode at an absolute temporary app-data directory; when it is set, `MUSIC_LIBRARY_BRIDGE_GENERAL_ROOT`, `MUSIC_LIBRARY_BRIDGE_SCORES_ROOT`, and `MUSIC_LIBRARY_BRIDGE_SYNTHWAVE_ROOT` are also required so an isolated test cannot fall through to a live category destination. `recordPlays` stores Aurora plays for [listening history](#listening-history). Its payload is `{ "plays": [{ "artist", "title", "album"?, "playedAt", "filePath"?, "recordingMbid"? }] }` with at most 5,000 plays per request. `playedAt` is Unix seconds or an RFC 3339 time, and `filePath` is the full path of the played MP3, which gives the most exact track match. The result is `{ "inserted", "duplicates", "skipped" }`: repeating a request is safe because plays already stored, or already reported by Last.fm or ListenBrainz within ten minutes, count as duplicates. Plays without an artist, title, or valid time are skipped. The operation does not take the album intake lock, so plays can be recorded while an intake runs. `capabilities` reports `recordPlays: true`.

Requests and responses use unique files; the response envelope is always `{ "protocolVersion": 1, "ok": true, "result": ... }` or `{ "protocolVersion": 1, "ok": false, "error": { "code": ..., "message": ... } }`.

The import screen also manages `AlbumCovers`, US `CSV_ALBUMS` and `CSV_SINGLES`, UK `CSV_ALBUMS_UK` and `CSV_SINGLES_UK`, and Norwegian `CSV_ALBUMS_NO`, `CSV_SINGLES_NO`, `CSV_TIISKUDDET_NO`, and `CSV_NORSKTOPPEN_NO`. When a US chart source is a full path and a country-specific source still has its bare default name, the corresponding UK and Norwegian sources expand to sibling paths automatically—for example, `C:\Music\CSV_SINGLES` produces `C:\Music\CSV_SINGLES_UK`, `C:\Music\CSV_SINGLES_NO`, `C:\Music\CSV_TIISKUDDET_NO`, and `C:\Music\CSV_NORSKTOPPEN_NO`. Editing any Imports source path saves it automatically after a short pause; **Save paths** remains available to save immediately or retry a failed write. The saved-state indicator reflects the last path values confirmed by the backend, and exact Windows paths—including a trailing backslash such as `C:\Music\AlbumCovers\`—are restored across app restarts. Existing settings that still contain the old exact `CSV` default migrate automatically to `CSV_ALBUMS`. SQLite schema version 20 stores the original Imports workspace paths, app-owned MusicBrainz artist origin-country and artist-info tables, the Origin Country flag/name display preference, and the portable unconfigured overlay-sync default; schema version 33 adds Billboard album first-appearance month/week data and indexed canonical ISO-week keys; schema version 34 adds Billboard single chart-entry dates, calendar parts, ISO weeks, source-date quality, and lookup indexes; schema version 35 adds Billboard single source-album provenance and normalized album matching keys; schema version 36 adds the two VG Lista paths, dedicated Norwegian weekly album and single tables, and indexed summary fields on matched library rows; schema version 37 adds the Ti i Skuddet path, dedicated weekly singles table, and indexed track summary fields; schema version 38 adds the Norsktoppen path, dedicated weekly singles table, and indexed track summary fields; schema version 39 adds the Official UK paths, dedicated weekly album and singles tables, matched-row summaries, and indexes; schema version 40 adds persistent Library Completion decisions and provider links; schema version 41 adds persistent Library Completion verification outcomes, resumable batches, and queue items; schema version 42 adds provider-specific MusicBrainz and Discogs evidence; schema version 43 adds independent Library Completion cover-enrichment state and cache metadata; schema version 44 adds persisted missing-chart-artist verification, decisions, and resumable batches. Relative paths are resolved from the app process directory and its parent, so repo-root source folders work during local development. MusicBee TSV quote characters are treated as literal tag text during preparation, matching plain TSV exports where titles can contain unpaired quotes. Date-like MusicBee `Year` and `Release Year` values such as `2019-06-28` are normalized to `2019`. Preparation writes resumable checkpoint rows into the app database but does not replace the active `tracks`, `albums`, or `raw_tracks` snapshot, so the SQLite file can temporarily grow by roughly the staged snapshot size. Cancel interrupts staging or the final delta analysis and keeps the last durable checkpoint for resume. Apply creates the rollback backup immediately before its atomic replacement transaction; Apply removes its checkpoint rows inside the same atomic transaction as the catalog update, then compacts substantial freed staging space after success. Version `0.145.17` also removes older completed-import staging leftovers at desktop startup, preserving incomplete/resumable sessions and import history. Startup cleanup and Aurora intake leave freed pages available for reuse rather than rewriting the entire database on every launch or small edit. A cancelled TSV preparation can resume only while the source path, size, and modification time still match the saved checkpoint; changed sources must be prepared again. The final Apply phase cannot be cancelled because it is one short SQLite transaction: success replaces the active snapshot, while any error rolls the whole transaction back. Generated folder snapshots, the legacy TSV, local `AlbumCovers/` archive, all eight local chart source folders, and local `MusicBrainz/` cache folder are intentionally ignored by git.

## Build

```powershell
npm run build
npm run tauri:build
```

### TypeScript bindings

Every Tauri command is typed from Rust with `tauri-specta`. Commands are listed once in `specta_commands!` in `src-tauri/src/bindings.rs`, and their TypeScript signatures are exported to `src/bindings.ts`. After changing a command or a type it uses, run:

```powershell
npm run bindings
```

`npm run check` runs `npm run check:bindings`, which fails when the committed file is out of date. `tauri dev` also refreshes the file on startup (debug builds only), rewriting it only when it changed. To add a command, annotate it with `#[tauri::command]` and `#[specta::specta]`, derive `specta::Type` on its argument and result types, add it to `specta_commands!` (commands in other modules are listed as `module::command`), and call `commands.<name>()` from `src/bindings.ts`. A command without `#[specta::specta]` will not compile into the list. Commands that run as jobs return `jobs::JobOutput<T>` so the result is typed; never return a raw `serde_json::Value`, because exporting it overflows the stack. Optional request fields that callers may omit need `#[serde(default)]` so the generated type marks them optional. A `String` field that only carries a fixed set of values gets its exact TypeScript union by pointing `#[specta(type = crate::wire_enums::Name)]` at an enum in `src-tauri/src/wire_enums.rs` (one variant per value, with `#[serde(rename = "value")]`); the field stays a `String` in Rust. Import the union from `src/types.ts` or `src/bindings.ts` instead of rewriting it by hand. App code imports backend data types from `src/types.ts`, which re-exports the generated ones; add new backend types in Rust, not in `types.ts`. Every exported function in `src/backend.ts` declares its return type (lint enforces it), which is what checks the web-preview mock branch against the generated Rust contract; wrap a command result with `completed()` from `src/backend/complete.ts` where the generated type nests request structs with optional fields. Events the backend pushes to the UI are declared in `src-tauri/src/events.rs` (payload type plus wire name, one macro entry each); emit with `crate::events::Name(payload).emit(&app)` and listen with `events.name.listen(...)` from `src/bindings.ts`, never with a raw `emit("name", ...)` or `listen("name", ...)`. Specta exports Rust `f64` as `number | null` (non-finite floats serialize as `null`), so default floats with `?? 0` where a number is required. Unions that include template literals (such as `published:${string}`) cannot be generated and stay `string`.

Run the full release gate, including security checks, frontend build, Rust tests, and Tauri packaging:

```powershell
npm run release:check
```

## Release Automation

GitHub Actions runs the CI workflow on pushes to `master`, pull requests, and manual dispatches. CI installs Node and Rust on `windows-latest`, restores dependency caches, and runs `npm run check`. Its Rust cache is shared with the Release workflow's Windows verify job.

The Release workflow runs on pushes to `master` and detects whether `package.json` changed to a new semantic version compared with the previous pushed revision. When the version changes, it runs `npm run check` on Windows and macOS in verify jobs while separate jobs build the Tauri Windows and universal macOS bundles. The publish job waits for all of them, so a failing check blocks the release. It then extracts the matching `CHANGELOG.md` section, creates a `v<version>` GitHub Release, and uploads installer assets, updater signature assets, and `latest.json` updater metadata from `src-tauri/target/release/bundle`. Release asset filenames are normalized before upload so the updater manifest points at the exact published GitHub asset URL.

To publish a release, keep `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, and `src-tauri/Cargo.lock` on the same version, add a matching `CHANGELOG.md` entry, and push to `master`. Updater-enabled builds require the `TAURI_SIGNING_PRIVATE_KEY` repository secret; `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` is optional when the signing key has a password. For local packaging, set `TAURI_SIGNING_PRIVATE_KEY` before running `npm run tauri:build` or `npm run release:check`; set `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` to the key password or an empty string for a no-password key.

## Test

Run the frontend unit/component tests:

```powershell
npm run test:run
```

Windows folder-sync fixtures canonicalize their temporary album paths before inserting catalog rows, matching the production resolver and avoiding short-name/long-name alias differences on hosted runners.

Use `npm test` for Vitest watch mode during frontend development.

Search and Charts table navigation tests cover each album, artist, and genre destination independently, including returning to the source results, under Vitest's default per-test timeout.

Artist detail tab coverage includes the ViewTransition slide-direction helper alongside the existing selection and keyboard-navigation checks.

Run the Rust backend unit tests:

```powershell
cd src-tauri
cargo test
```

Run the standalone Music Library Trimmer tests:

```powershell
npm run test:tools
```

Run the full local verification gate without packaging:

```powershell
npm run check
```

Run only the release/security guardrails:

```powershell
npm run security:check
```

## Architecture Safety Net

- The frontend uses React 19.3 and React DOM 19.3 with matching TypeScript types and the modern JSX transform. React `ViewTransition` animates Artist detail tabs, selected Album details and independent tracks/reviews/popularity/related albums, Timeline tabs and discrete selections, Charts configurations/results, and Statistics tabs/selected details. Content cross-fades last 180 ms and respect reduced-motion preferences. Effect-based data requests retain their independent loading/error handling; `useDeferredValue` transitions their rendered content without remounting it or delaying chart inputs. Artist lazy tabs retain their own Suspense boundaries.
- Vitest, React Testing Library, jest-dom, and jsdom cover browse request serialization, saved search/chart compatibility normalization, settings defaults, workspace shortcuts/top reset, and MusicBrainz review-state rendering.
- `App.tsx` is a small entry point. Workspace state lives in typed React reducer/context stores, and domain hooks own effects and workflows beside their views. Stores stay mounted across navigation and view recovery, preserving queries, selections, Year Ledger filters, chart configuration, import previews, progress, and settings drafts. The shell coordinates catalog refresh and cross-workspace launches without an additional state library. See [Frontend architecture](docs/frontend-architecture.md).
- Workspace views, details, and Luna have error boundaries. **Reload this view** retries the affected panel tree while retaining workspace state and backend jobs. **Copy error details** includes the app version, workspace, timestamp, error stack, and component stack; details remain selectable if clipboard access fails. The latest 20 bounded failures are available in session memory for diagnostics.
- Workspace and shared component-family CSS is co-located, with common controls/layout in `src/styles/shared.css` and palette/spacing/radius tokens in `src/styles/tokens.css`. `src/styles.css` loads the stylesheet manifest. `npm run lint` warns when a TypeScript module exceeds 1,500 nonblank, noncomment lines and runs in `npm run check`; existing oversized adapters and independent workspaces remain visible as warnings.
- `backend.ts` dispatches through separate Tauri-client, web-preview, and normalization modules.
- `src-tauri/src/ai.rs` owns OpenAI calls, strict query-plan/current-view/library-profile/playlist/external-discovery/music-research validation, bounded web-search and selected-context tool orchestration, typed reports and recipes, debug-only environment fallback, and Windows Credential Manager access; the frontend never receives the key.
- `src-tauri/src/deemix.rs` owns ARL validation and Windows Credential Manager access, authenticated Deezer account checks, bounded album catalog searches, candidate parsing, and artist/title/year match scoring; the frontend never receives the ARL.
- `src-tauri/src/soulseek/` owns the embedded Soulseek protocol, account lifecycle, peer/distributed search handling, persistent downloads, explicit local share indexing, and bounded uploads; the frontend never receives the Soulseek password.
- `src-tauri/src/usenet.rs` owns secure Prowlarr/Newsgroup Ninja configuration, Audio NZB search, TLS NNTP sessions, parallel article retrieval, yEnc validation, persistent transfers, staging, and UnRAR extraction; the frontend never receives either provider secret.
- `src-tauri/src/external_discovery.rs` owns MusicBrainz artist/release-group/recording search, local ownership exclusion, source evidence, and exact saved Discovery list persistence.
- `src-tauri/src/wishlist.rs` owns persistent artist/album wishes, MusicBrainz references, duplicate prevention, and local-library reconciliation.
- `src-tauri/src/db.rs` is a small facade over feature modules in `src-tauri/src/db/` (search, statistics, charts, discovery, Music Tools, playlists, exports, provider caches, settings, backups). Schema changes are one ordered, versioned list in `db/migrations.rs`; see [Backend database architecture](docs/backend-architecture.md).
- Remaining large modules include `src/backend.ts`, `src/backend/webPreview.ts`, `src/types.ts`, `src/workspaces/WishListWorkspace.tsx`, and `src-tauri/src/musicbrainz.rs`. Measured subscription/render optimization remains separate follow-up work.

## Roadmap and Spec

`SPEC.md` is the living product spec and roadmap. It tracks the current implementation, data contracts, architecture map, open decisions, and the Now/Next/Later roadmap. The current next focus is deeper backend and frontend modularization plus import safety work.

## Phase 31 MusicBrainz Artist Information Features

- Settings includes a MusicBrainz Artist Information panel with status, preview, import, and cancel actions plus live progress and a recent activity log.
- Artist Information preview renders a searchable report for needs-attention, eligible, imported, people, groups, and all artist rows.
- Artists shows a selected-artist MusicBrainz Artist Info box above Discography with MBID review, manual MBID entry, Origin Country editing, type, gender, sort name, life-span dates, and begin/end areas.
- Search and Charts can filter album artists by MusicBrainz type, gender, born/founded year ranges, dead/dissolved status, and died/dissolved year ranges.
- The selected-artist Update action now stores MusicBrainz artist information from the live artist payload as well as refreshed release groups and Origin Country.
- SQLite schema version 19 adds app-owned `musicbrainz_artist_infos` and `musicbrainz_artist_info_import_runs` tables for MusicBrainz artist type, gender, life-span dates/years, ended state, and begin/end/current area details.
- The importer reuses verified/unverified MusicBrainz artist links and local cache matches, skips rows that already have usable artist information, and leaves unresolved rows eligible for retry on the next run.
- Web-only preview mode includes mock David Bowie, The Chordettes, Def Leppard, and Madonna artist-information rows for Settings layout work.

## Phase 30 MusicBrainz Artist Origin Country Features

- Settings includes a MusicBrainz Origin Countries panel with status, preview, import, and cancel actions plus live progress and a recent activity log.
- Origin Countries preview now renders a filterable coverage report for skipped, unresolved, eligible, imported, and all artist rows.
- SQLite schema version 17 adds app-owned origin-country reference rows, one local album-artist origin row per normalized artist key, and import-run logging; schema version 18 adds the persisted Origin Country display preference.
- Origin-country import trusts verified or unverified attached MusicBrainz MBIDs first, then cache MBIDs; duplicate-heavy cache mappings are imported and can be corrected later from the Artist page.
- The Artist MusicBrainz Artist Info box refreshes selected-artist Origin Country from MusicBrainz and includes manual Origin Country code/name saves. Manual saves commit the country reference and artist row together and retry temporary database locks up to three times; persistent failures include the underlying cause and leave previous stored values intact. Manual values remain authoritative during later MusicBrainz updates.
- Search and Charts support Origin Country include/exclude and missing-origin filters using local SQLite joins, token-aware live country suggestions for comma-separated lists, code-and-name labels such as `RO - Romania`, plus optional Origin Country exports and chart columns.
- Artists, Albums, Search results, Charts, MusicBrainz review panels, filter chips, country suggestions, and web-preview mocks show country-level imported, reviewed/manual, skipped, unresolved, and missing origin states without appending town/raw-area parentheticals to the country label.
- Settings can render Origin Country values as bundled SVG flag plus country name, country name only, or flag only.
- Reviewed/manual origin-country overlay sync is not included yet; local import, display, filtering, and exports are complete.

## Phase 29 MusicBrainz Collection Missing Album Tool Features

- Tools includes High-confidence missing MusicBrainz albums, a collection-wide report of pure official MusicBrainz albums missing from the local library.
- Tools also includes Albums not on MusicBrainz official list, the inverse report of local database albums absent from a comparable artist's pure official MusicBrainz album list.
- Tools includes **Owned MusicBrainz special releases**, which positively matches local albums to `Album + Compilation`, `Album + Compilation + Live`, `Album + Interview`, `Album + Live`, `EP`, `EP + Compilation`, `EP + Compilation + Live`, or `EP + Live`, then excludes titles that also match a pure Album release group.
- The special-release report shows one local row with a **MusicBrainz type** value, combines multiple matching special types, includes the type in CSV/TSV/XLSX/JSON/TXT exports, prefers refreshed data independently for Album and EP, and falls back to the configured cache when a refreshed type is unavailable.
- The report trusts verified artist links and non-suspect exact/normalized cache-name matches, skipping broad or ambiguous cache mappings.
- The inverse report requires a usable official-album snapshot before comparing an artist, matches normalized album titles, and includes album genre plus representative filename/path data in the existing searchable, sortable, exportable issue list.
- Missing album rows respect app-owned MusicBrainz not-in-scope decisions, cached non-official release status rows, and refreshed release-group overlays before falling back to the local cache.
- Selected-artist MusicBrainz refreshes now fetch both Album and EP release groups; web-only preview mode includes mock rows for both collection-comparison directions and the owned special-release report.

## Phase 28 MusicBrainz Artist Coverage Tool Features

- Tools includes Artists without MusicBrainz data, which compares distinct local album artists against the saved MusicBrainz cache path and app-owned verified/refreshed overlay rows.
- The tool flags artists with no cache/verified MBID match or a matched MBID with no cached/refreshed release groups, with search, sort, and export support through the existing Music Tools issue lists. Its CSV, TSV, XLSX, JSON, and TXT exports include the artist-level **Top Genre** used by Artist index.
- MusicBrainz collection preparation reports its current database stage, live elapsed time, animated activity, and scaled progress. Artist top genres are calculated in one grouped album pass so large libraries do not stall on repeated per-artist scans.
- Web-only preview mode includes a mock missing MusicBrainz artist row for Tools layout work.

## Phase 18 MusicBrainz Overlay Sync Features

- Settings includes a MusicBrainz Overlay Sync panel with a shared sync database path, a manual Sync now action, an autosync interval in minutes, and recent sync log entries.
- Overlay sync starts unconfigured. Choose a shared `.sqlite3` path that is safe for the current machine before using manual or automatic sync.
- MusicBrainz artist verify, ignore, unlink, release not-in-scope/include decisions, refreshed release-group overlays, and official-release status cache rows are merged into the shared overlay database.
- Artist unlinks and cleared release decisions use app-owned tombstone rows so deletion-style choices sync between machines.
- The main app database remains local; only app-owned MusicBrainz overlay rows are copied to the shared sync database.
- SQLite schema version 14 adds MusicBrainz overlay sync settings, tombstone tables, and a local sync log.

## Phase 26 Release Operations Features

- GitHub Actions CI runs `npm run check` on Windows for pushes to `master`, pull requests, and manual dispatches.
- GitHub Actions Release detects package version changes on `master`, runs the full release gate, builds Tauri Windows installers, creates a `v<version>` GitHub Release, and uploads `.exe`, `.msi`, `.sig`, and `latest.json` updater metadata files.
- Release notes are extracted from the matching `CHANGELOG.md` version section so published releases stay tied to the local changelog.
- Windows release builds launch as a desktop GUI app without opening a persistent terminal window.

## Phase 27 App Update Features

- The desktop app checks for GitHub Release updates on startup and shows an in-app update banner when a signed newer version is available.
- Settings includes Check now, Update now, last-check status, installed/available versions, and a configurable Auto minutes interval for recurring update checks.
- Windows shows an amber download overlay on the taskbar icon and app system tray icon while an update is available; the tray tooltip includes the version, and its left-click restores/focuses the app.
- Update now downloads and installs the signed updater artifact, then relaunches the app through Tauri's process plugin.
- SQLite schema version 15 adds persisted app update auto-check settings.

## Phase 17 MusicBrainz Artist Features

- Artists includes a MusicBrainz Discography panel for the selected album artist.
- The desktop backend matches the selected local artist to the local MusicBrainz cache by verified link, exact cache name, then normalized cache name.
- The Artist page shows the current cached MusicBrainz artist match, MBID link, match method, and verification state in the MusicBrainz Artist Info box.
- The MBID link opens the matched artist page in the system default web browser from the Tauri desktop app.
- Artist matches can be verified, ignored, unlinked, or corrected by pasting a MusicBrainz artist MBID. Unlink also works for unverified cache matches and suppresses the rejected automatic match until a replacement MBID is saved.
- Unmatched and suspect artist matches show local-cache candidate rows that can be reviewed and saved as verified MusicBrainz links; fuzzy artist candidates are gated at about 85/100 confidence to keep review lists focused.
- Verified artist links override raw cache lookup, while ignored artist links suppress MusicBrainz album rows for that artist.
- The artist comparison lists pure official MusicBrainz album release groups as owned or missing based on deterministic normalized-title matching against local albums.
- The app verifies which cached release groups have official MusicBrainz releases when the app-owned status cache is missing, then caches that status locally so bootleg-only groups are excluded automatically on later visits.
- Missing MusicBrainz rows can be marked not in scope, and filtered rows are hidden from the main owned/missing album list.
- The Artist page can explicitly update MusicBrainz info for the selected MBID; refreshed artist information and release groups are stored in the app database overlay, with release groups shown ahead of stale `musicbrainz_cache.db` rows.
- Visible selected-artist MusicBrainz rows can be exported to CSV or XLSX with owned/missing status, MusicBrainz/local match data, MBID links, match method, and artist-link trust state.
- Suspect artist cache mappings are shown as warnings when a matched MBID has multiple cached names or unusually high release-group counts.
- Web-only preview mode includes mock owned/missing MusicBrainz rows for Artists layout work.

## Phase 16 MusicBrainz Cache Features

- Settings includes a MusicBrainz Cache panel for saving and checking a local cache path, defaulting to `MusicBrainz/musicbrainz_cache.db`.
- The desktop backend opens the MusicBrainz cache read-only, validates the expected `artist_cache` and `release_groups` tables, and reports file size, artist counts, MBID counts, release counts, pure official album counts, release-year range, cache-date range, and mapping warnings.
- SQLite schema version 11 adds the persisted MusicBrainz cache path plus app-owned artist-link and release-decision tables for future verified/ignored MusicBrainz matching; schema version 12 adds app-owned MusicBrainz release-status caching; schema version 13 adds app-owned refreshed artist release-group overlays; schema version 14 adds MusicBrainz overlay sync settings, tombstones, and sync logs.
- Web-only preview mode includes a mock MusicBrainz cache warning state for layout work without a local cache.
- `npm run security:check` now verifies that `MusicBrainz/` remains ignored by git.

## Phase 15 Release/Security Features

- Production Tauri builds now use an explicit CSP that disallows inline scripts/styles, object sources, embedding, base URI injection, and form submissions.
- Development builds use a separate dev CSP that permits the local Vite server and HMR websocket.
- The Tauri config explicitly selects the default capability file, and the capability description documents the local-only main-window intent.
- `npm run security:check` verifies CSP invariants, no inline HTML script/style blocks, explicit Tauri capabilities, ignored local library/cache data, and version sync across package, Tauri, and Cargo metadata.
- `npm run check` runs the release/security guard, frontend build, and Rust tests; `npm run release:check` adds Tauri packaging.
- The startup theme bootstrap now runs through the bundled TypeScript entrypoint instead of inline HTML.

## Phase 14 Performance Proof Features

- Settings includes an on-demand Performance Proof panel for the active local database.
- The probe records timings, returned rows, and total counts for representative Search, Charts, Music Tools, Statistics, and Discovery operations.
- Sampled text searches use existing album and track titles from the database so the timings reflect real query work.
- Web-only preview mode returns mock timing rows for layout work; desktop mode runs against SQLite.

## Phase 13 Music Tools Fix Features

- Whitespace Anomalies is a three-step guided repair: choose the visible issue rows, preview exact field-level before/after changes, then apply the reviewed set.
- Every proposed row carries a high-confidence label and an explicit source-vs-local warning. The repair changes app-local SQLite only; MusicBee TSV rows and audio tags remain unchanged, so re-importing the same source can reintroduce the issue.
- Applying the cleanup compacts repeated whitespace in selected track metadata fields and affected album display fields, rebuilds search indexes, and creates a pre-fix SQLite backup.
- SQLite schema version 26 records repair counts, timestamps, status, backup path, and the exact field diffs in Fix history.
- One-click Undo creates a pre-undo safety backup and restores only the recorded fields. Undo stops with a conflict instead of overwriting a field changed after the repair.
- Validators without a deterministic safe fix remain report-only and guide the user back to MusicBee or audio-tag sources.

## Phase 12 Restore Features

- Settings lists available local SQLite backups from the app backup folder, including operation, timestamp, row counts, album counts, file size, and schema version when available.
- Restore is available only for readable backup files from the app backup folder with a supported schema version.
- Restoring asks for confirmation, creates a pre-restore safety backup of the active database, replaces the active SQLite database, refreshes app data, and reports restored track/album counts plus the safety-copy path.
- The restore path removes stale SQLite WAL sidecar files and reopens/migrates the restored database before returning success.

## Phase 11 US, UK, and Norwegian Chart Features

- **Published Charts** bundles the US and UK chart inventory (158 compressed `all_charts.csv` books: 86 US and 72 UK, 4.07 million entries), and their validation reports as desktop resources. The UK books add the NME and Melody Maker singles charts and about 18 other British charts to the US ones; the chart picker groups them by country. The view lists every chart and year immediately and prepares the local SQLite search copy automatically on first use or when bundled source data changes. Row counts, week counts, date ranges, and zero-problem validation summaries are checked per year. Select a chart, from/to years, and optional actual week-ending dates. Song rankings group by artist/title identity (see [Chart identity](#chart-identity)), counting distinct weeks at position 1, followed by weeks charted, peak, and name. Every song appears, including songs with zero number-one weeks. Range dates stay separate from full-archive history, available by selecting a song. History deduplicates weekly appearances and preserves raw source entry dates/statuses without guessing re-entries from gaps. Selecting one exact week also shows paged song positions and raw source details. Weekly Published Charts rows stay separate from library matches; annual US singles CSVs can be regenerated using the workflow below. The Official UK singles CSVs and the Norwegian imports stay separate sources. SQLite schema version 58 stores the weekly rows separately from library matches; `published_chart_import_books` records each yearly book (US or UK) that was imported. To regenerate the shipped data from the local, Git-ignored `Charts/` sources (copy the UK `<year>_uk_singles` folders there first), run `python scripts/build_published_charts_bundle.py`; `python scripts/build_published_charts_bundle.py --check` verifies the committed resources without those sources.
- Billboard year-end chart import in the Imports workspace from yearly CSV files such as `CSV_ALBUMS/1987.csv`.
- CSV matching requires `EOY Rank`, `Artist`, `Title`, `First Appearance`, and `First Appearance Week`; normalizes case/punctuation; resolves January/December ISO-year crossings; stores every imported chart row; links matched rows to library albums; and stores both the best rank and earliest chart debut when an album appears in multiple chart years.
- Billboard year-end singles import in the Imports workspace from yearly CSV files such as `CSV_SINGLES/1987.csv`.
- **Archive-derived annual US singles rankings:** run `python scripts/rebuild_billboard_singles.py` to preview coverage and hashes, then add `--apply` to replace **CSV_SINGLES**, not CSV_ALBUMS. The generator uses 1940–2025 weekly sources in `Charts/`, preserving all pre-1940 files and the existing 1953 file (its Best Sellers archive covers only six weeks). Best Sellers is used through November 5, 1955; Top 100 starts November 12, 1955; Hot 100 starts August 4, 1958. The validated 1961 archive has 51 weeks, January 9–December 25. Rankings use the Published Charts ordering: distinct weeks at #1, distinct weeks charted, best position, then printed artist/title. Unlike the Published Charts view, the generator still ranks exact printed artist/title identities. They are calculated archive rankings, **not official Billboard year-end lists**. Printed identities remain separate even when their library aliases overlap. Plausible printed entry dates are retained; the first archived week is never substituted for a missing debut. Unambiguous legacy album hints are retained to support canonical album selection. Originals and a per-year replacement report are saved under `chart-ranking-backups/<timestamp>/`; backups are verified before replacement, and write failures restore originals. Local CSVs and backups remain Git-ignored. The generator can also use shipped resources with `--source src-tauri/resources/published-charts`. After replacing files, run the Billboard singles import in the Imports workspace to refresh database rankings; replacing CSV files alone does not modify the active catalog.
- Singles matching recognizes `(LP)`, `(LP Version)`, `(Album Version)`, `(Album Walk)` and the equivalent punctuation-folded suffixes, `Jade [USA]` → `Jade`, and `A Whole New World (Aladdin's Theme)` → `A Whole New World`. These aliases apply during import and subsequent library reconciliation while retaining printed source names. Artist identity must still match; arbitrary parenthetical subtitles, live versions, and remixes are not discarded.
- Official UK weekly album and singles imports from `CSV_ALBUMS_UK/` and `CSV_SINGLES_UK/` with `Year,ISO Week,Chart Date,Chart End Date,Rank,Last Week,Movement,Peak,Artist,Title,Weeks on Chart,Source URL,Item URL` headers. The 1952–2022 singles files are generated from the Official UK Singles Chart in the chart books with `python scripts/rebuild_official_uk_singles.py` (preview) and `--apply` (saves a verified copy under `chart-ranking-backups/` first); they keep the earlier week dates and ISO week keys, print full titles, and hold the top 200 for 1994–2017. 2023 and later come from the earlier scrape. The importer retains every complete row from the 1952–2026 singles and 1956–2026 album datasets, matches normalized artist/title keys, and enriches the library with peak rank and earliest exact chart appearance.
- VG Lista weekly album and single imports from CSV files in `CSV_ALBUMS_NO/` and `CSV_SINGLES_NO/` with `Year,Week,Rank,Last Week,Movement,Artist,Title,Weeks on Chart,Source URL` headers. The combined album and single import controls select US, UK, and Norway by default.
- Ti i Skuddet weekly single imports from `CSV_TIISKUDDET_NO/` with `Year,ISO Week,Chart Date,Rank,Title,Artist,Score / Votes,Note,Chart Details,Source URL` headers. Ranged positions such as `11-14` retain their original text and use the leading position for matching, filters, and ordering.
- Norsktoppen weekly single imports from `CSV_NORSKTOPPEN_NO/` with `Year,ISO Week,Chart Date,Rank,Title,Artist,Points,Note,Chart Details,Source URL` headers. Raw ranged positions, points, exact dates, notes, details, and links are retained; 24 incomplete rows are reported and skipped, and declared year-boundary weeks are preserved.
- Singles CSV matching uses `Yearly Rank`, `Artist`, optional `Featured`, `Track`, and optional `Date Entered`; matches against library track `Display Artist` and `Title`; stores the best rank and earliest plausible chart-entry date independently across repeated chart years; accepts ISO and US slash dates plus historically qualified trailing-`+` dates; and reports malformed or missing source dates without inventing release dates.
- Album rows now carry Billboard ranks such as `#103 1987` plus first-appearance labels such as `Sep 1987 · Week 36` in Search, Charts, album details, and exports.
- Track rows carry compact Billboard singles badges and exact chart-entry dates in Search, Charts, Timeline, and exports, with separate Album Billboard, Single Billboard, and Single Billboard Debut columns for track exports.
- Matched album and track rows also carry Official UK and VG Lista peak ranks and first chart ISO weeks; every raw weekly UK and Norwegian row remains in a dedicated country-and-chart-type table so future weekly analysis does not depend on the summary fields.
- Search and Charts support Billboard, Official UK, VG Lista, and track-only Ti i Skuddet and Norsktoppen rank/debut ranges, sorting, columns, and ranking metrics. A nested **Chart filters** disclosure keeps every source inside the existing advanced drawer; optional columns label each chart explicitly.
- The standalone **Timeline** workspace provides **Albums through the years** and **Tracks through the years** with Billboard, Official UK, and VG Lista sources plus track-only Ti i Skuddet and Norsktoppen, built-in seasons, Christmas, New Year, full-year, custom month periods, fullscreen presentation, titled artwork cards, metric/custom ordering, canonical single-copy track selection, and exact playlist handoff. Luna Search, Chart, and Playlist Builder recipes understand all source-specific rank/debut fields, including prompts such as `Official UK singles that debuted in summer 1995`.
- The Tools workspace includes High-confidence missing MusicBrainz albums, Artists without MusicBrainz data, Missing Chart Albums, and Missing Chart Singles. Missing Chart Albums checks Billboard, Official UK, and VG Lista; Missing Chart Singles checks those sources plus Ti i Skuddet and Norsktoppen. Matching normalized artist/title appearances merge into one missing item while retaining a separate rank/year value for every source. Albums keep the earliest source year and singles keep the best source rank. CSV, TSV, XLSX, JSON, and text exports add explicit chart columns—Billboard, Official UK, VG Lista, Ti i Skuddet, and Norsktoppen as applicable—and an empty chart-entry table is prepared from its configured import folder when the tool is selected.
- SQLite schema version 10 adds persisted Billboard singles chart entries alongside nullable Billboard singles rank/year track fields; schema version 34 adds normalized `Date Entered` values, calendar/ISO-week fields, quality markers, and indexed track debut fields; schema version 35 adds raw and normalized source-album fields for canonical track matching; schema version 36 adds country-specific VG Lista weekly chart tables, match summaries, indexes, and saved source paths; schema version 37 adds Ti i Skuddet weekly entries, match summaries, indexes, and its saved source path; schema version 38 adds the equivalent Norsktoppen weekly entries, track summaries, indexes, and saved source path; schema version 39 adds Official UK weekly album and singles entries, matched-library summaries, indexes, and both saved UK source paths.

## Phase 10 Discovery Features

- **Sonic Discovery:** **Because You Played / Loved** blends local album sound with cached Last.fm relationships and genre fallback. Independent sound/provider agreement ranks first, and sound neighbors get regular places among the mixed suggestions. **Similar unrated albums** uses high-score or loved anchors and only suggests albums with **zero rated tracks**; Played/Loved retain the existing under-50%-rated rule. Every sonic result names its source album and analyzed MP3 count. **See all → Connection → Sonic similarity** isolates sound-linked results while retaining search, sorting and pagination. Analysis must cover at least 50% of each album's MP3s and at least three tracks (all tracks for one- or two-track albums); banned tracks and stale file bindings contribute no sound evidence. Analyze favorites and more of your library in **Tools → Audio analysis**, then refresh recommendations as coverage grows. Today's saved edition stays stable until explicit refresh; archived editions retain their original evidence. Discovery works offline with completed analysis and continues using existing Last.fm/genre suggestions when analysis is missing or unavailable.

- **Your Daily Edition** turns Discovery into an editorial story front page sourced only from local evidence: 10-to-100-year owned-album anniversaries with up to five chart-ranked stories, synchronized ten-second cover rotation that restarts after era or thumbnail selection, exact MusicBrainz artist birthdays and memorials, an interactive owned-album chart shelf with Billboard year-end plus Official UK/VG-lista weekly source, year, week, and random snapshot controls, randomized Deep Cuts with one unrated, unloved, non-single track per highly rated album plus exact year, decade, genre, and refresh controls, and a randomized **Complete the Collection** shelf with Artists and Albums modes, exact year/decade/genre filters, MusicBrainz album gaps using the same cached per-release official-status verification as the main Artist discography, and owned albums that still contain unrated tracks. **Because You Played / Loved** mixes up to eight recent-rating or high-score/loved album anchors into six refreshable recommendations, prioritizes cached Last.fm related-album and similar-artist evidence, excludes every recent album and anchor artist, and only suggests albums with less than 50% of their tracks rated. Rating a track means it was played here, so conventional play counts are not required.
- The separate **Recommendation Mixer** combines two to eight user-selected local artists or albums without changing the single-page Similar Artists or Related Albums panels. Its Familiar-to-Explore control ranks locally owned albums using rating completeness, album score, and loved tracks; every result names the contributing seeds and relationship evidence. Results are deterministic, diversify seed coverage and artists, exclude every seed album and seed artist, collapse normalized duplicates, open directly in Albums, and read only the existing Last.fm caches plus canonical-genre fallback, so generating a mix is offline-safe and makes no provider request.
- Daily Editions are stored as dated SQLite snapshots: date controls revisit retained editions without reshuffling them, today can still be explicitly regenerated, and an inclusive rolling 90-day archive is pruned automatically. Upgrades create the snapshot store without inventing historical editions; the first post-upgrade visit saves that day's edition. Archived shelf controls and live **See all** explorers are locked so later library or chart imports cannot silently rewrite their evidence.
- **Source health** audits every Daily Edition input live: rating coverage and recent rating changes; Billboard, Official UK, and VG-lista album links; MusicBrainz artist identities and official release groups; Last.fm related-album and similar-artist caches; normalized genres; exact artist life dates; and cached cover art. Each source reports coverage, freshness, its exact last successful update, affected shelves, and concrete reasons a shelf may be sparse. Chart links can be safely rebuilt in place; other actions open the existing guarded Imports, MusicBrainz, Last.fm, or cover workflows. Archived editions stay unchanged and cannot be rebuilt from this view.
- Album-chart links are reconciled automatically after every MusicBee snapshot import and during the schema 55 upgrade, so the retained Billboard, Official UK, and VG-lista corpora remain connected to rebuilt local album rows. Chart Random only chooses populated owned periods; disabled selectors use a normal cursor rather than implying that the app is busy.
- Every compact shelf opens its underlying album, track, or artist and exposes concise evidence. Each shelf also has a paginated **See all** explorer that preserves the shelf's selection rules and explanation evidence: anniversary milestone and chart-source evidence filters; birthday/memorial filters; chart source/year/week controls; Deep Cuts and completion period/genre filters; Artist/Album completion modes; Played/Loved and Last.fm/genre connection filters; shelf-specific sorting; and local search. Returning restores the original Daily Edition scroll position and keyboard focus. The previous analytical Discovery tools and outside-library Luna workflow remain available under **More discovery tools**.
- Discovery workspace for exploration-oriented library views separate from Statistics.
- Completion heatmap with Top 12, 25, 50, and 100 genre-row presets; all-year and decade jumps; an exact dual-ended year range; genre include/exclude filters; and horizontally scrollable year columns. Rows are ranked by album population inside the selected range, and each populated cell opens its matching albums. The special `scores` genre group matches the same film, TV, animation, anime, and video-game score genres available in Search and Charts.
- Backlog quest board for high-score partial albums, neglected decades, high-potential genre pockets, loved-track backlogs, artist deep dives, and unfinished high-TMOE albums.
- Smart missions for generated shortcuts such as high-score partial decades, loved incomplete genres, unrated high-potential genres, loved decade cleanup, artist score sprints, and loved outliers.
- Love-vs-rating scatter, Genre universe bubble chart, and Artist constellation bubble chart, with clickable points opening album result sets.
- Web-only preview mock data covers Discovery alongside Search, Charts, Statistics, Albums, Artists, Genres, Tools, and Imports.

## Phase 9 Cover Art Features

- Cover art import in the Imports workspace with live album scan progress, percentage complete, new-cover counts, imported counts, skipped-existing counts, and missing-cover counts.
- Folder-named cover archive matching from `AlbumCovers`, using each album's `<File Path>` folder name and supported image files such as JPG, PNG, GIF, and BMP.
- Archive matches are linked directly to the source image path instead of duplicated into app data.
- Optional embedded MP3 artwork fallback using `<File Path>` plus `<Filename>` when no archive image is found; extracted embedded artwork is written into `AlbumCovers` as `<File Path>` folder name plus the detected image extension.
- Re-running cover import relinks older cache-copy entries back to source archive files and removes stale app-cache copies for those albums.
- Real artwork replaces album cover placeholders in search results, album indexes, album detail, artist/genre album lists, and chart table/list/grid views while preserving initials placeholders for missing artwork.

## Phase 8 Music Tools Features

- Tools workspace with query-backed validation issue counts and affected album/track rows.
- Tool catalog renders immediately; selected validator counts show live percentage progress while affected rows load on demand.
- Initial validation suite for duplicate albums, albums without embedded cover image records, imported Billboard albums missing from the library, duplicates within an album, invalid times, non-numeric ratings, missing tags, non-MP3 files, year anomalies, ratings outside accepted values, track/disc numbering issues, inconsistent album metadata, whitespace anomalies, genre normalization issues, conflicting album artists, and multiple years per album.
- Tool-level severity, issue counts, affected album counts, affected track counts, filterable issue rows, pagination, sorting, and direct issue-result exports to CSV, TSV, XLSX, JSON, and TXT that preserve the active filter and sort.
- Whitespace Anomalies includes guided preview/apply repair with exact diffs, confidence and source warnings, persistent fix history, and conflict-aware undo.
- Web-only preview mock data covers Tools alongside Search, Charts, Statistics, Albums, Artists, Genres, and Imports.

## Phase 7 Genres Features

- Genres workspace with a searchable, sortable, paginated canonical-genre index.
- Genre Timeline below the index with first/last release years observed in the local library, earliest/latest/longest-span summaries, genre search, exact year-window matching modes, minimum-album filtering, sorting, row limits, optional album/completeness/loved-track color encoding, and direct selection into the existing genre albums and detail views. Observed ranges are explicitly presented as library coverage rather than historical genre origins or endings.
- Genre-level summary stats for album counts, rating progress, year span, top artist, track totals, loved tracks, TMOE, average completeness, average album rating, and average Album Score.
- Selected genre album lists backed by normalized canonical-genre filtering.
- Genre album-list export to CSV, TSV, XLSX, JSON, and TXT with optional calculated columns.
- Web-only preview mock data covers Genres alongside Search, Charts, Statistics, Albums, Artists, and Imports.

## Phase 6 Artists Features

- **Artists → Split artist** separates artists that share a name. Select the albums belonging to another artist, add descriptions to distinguish the profiles, and optionally enter that artist's MusicBrainz ID. You can also move albums to an existing same-name profile, including moving a mistaken assignment back. The dialog loads every album for the selected profile, independently of the current browse page. Splits change catalog assignments only; source files and Track Artist/Album Artist tags remain intact. Assignments survive reimports and are published to compatible Aurora and Tonehavn versions. Newly imported albums with an ambiguous name remain under **Unassigned albums** until reviewed; provider name fallback is suppressed for these profiles.
- Artists workspace with a searchable, sortable, paginated album-artist index.
- **Artists → Unresolved artists** is a dedicated Artist info completion page. Filter missing MusicBrainz ID, Origin country, artist type, sort name, born/founded date, begin area, or end date/status. **Only this field missing** restricts results to profiles whose other core fields are complete; optional gender and end area are not required, and active groups/living people do not need an end date. Select an artist to edit its MBID or country or use the existing **Artist info → Update** action. Successful saves refresh the results and remove profiles that no longer match.
- Unresolved artists can be searched by name, sorted **A–Z**, **Z–A**, or **Recently added**, and filtered by **Year from / Year to**. Years match at least one local album's **Year** field within the inclusive range; artist statistics still describe the full collection. Recently added uses the saved artist profile creation timestamp, not metadata-update time. Profiles that predate identity tracking share their migration date, so older historical ordering may be unavailable. Filters and pagination remain in place when returning from another workspace; **Clear artist filters** keeps the Unresolved artists page open.
- **Auto-resolve & update** on Unresolved artists tries artists without an MBID using the current filters and sort order, starting at the first match across all pages. **Artists to try** defaults to **10** and accepts any whole number from **1 to 1,000**. The batch freezes its target list before processing artists sequentially through the shared MusicBrainz request limiter. A unique exact-name search match is saved as **unverified**, then artist info, origin country and album/EP discography are refreshed together. Ambiguous results offer candidate links for manual review; existing MBIDs, unlinked/ignored artists, and same-name split profiles are skipped. Manual origin-country overrides are preserved.
- Follow batch progress and use **Stop** to finish the current artist without starting another. Results include direct **MusicBrainz** links and individual update, review, skip or failure messages, even after completed artists leave the filtered list. The batch and results survive workspace navigation during the app session; closing the app stops further attempts, while completed updates remain saved. Check the links and use the existing Artist info MBID editor to correct or verify a match. Provider errors leave that artist unchanged and processing continues with the next one.
- Artist Overview with five initially visible Last.fm Popular Tracks, Show more/Show less expansion to as many as ten locally owned matches, and a Similar Artists shelf split between locally owned artists and missing artists to explore, all with cached provider attribution and explicit refresh. The shelf also offers a bounded, keyboard-accessible one- or two-hop artist constellation with an equivalent list fallback and direct local or Last.fm navigation.
- Artist-level summary stats for album counts, rating progress, year span, top genre, track totals, loved tracks, TMOE, average completeness, average album rating, and average Album Score.
- Selected artist album lists backed by normalized artist-key filtering so casing differences do not split album lists.
- Selected-artist details are grouped into Overview, Loved Tracks, Chart Busters, Local albums, Artist info, MusicBrainz discography, and Cover view tabs; Overview opens automatically, while MusicBrainz and cover/track data wait until their relevant tab is selected. Switching tabs animates the panel with React 19 `<ViewTransition>`, sliding forward or backward to match the tab order, and each tab renders inside its own `<Suspense>` boundary so the heavier Overview and track-highlight panels load independently with a skeleton fallback.
- **Artist info → Update** fetches the linked MusicBrainz artist's information, origin country, and album/EP release groups, then saves them together. Temporary database locks receive up to three local save attempts without repeating the download; if saving still fails, the previous snapshot remains intact and the error includes the underlying cause. If the library remains busy, wait for the current import or sync to finish and try Update again.
- The Cover view tab provides a clickable artist album cover board with inline track detail showing ratings, loved status, clock time, and Last.fm-backed 🔥 markers for the album's three most-listened tracks when evidence is available.
- Artist album-list export to CSV, TSV, XLSX, JSON, and TXT with optional calculated columns.
- Web-only preview mock data covers Artists alongside Search, Charts, Statistics, Albums, and Imports.

## Phase 5 Albums Features

- Albums workspace with a dedicated filterable, sortable, paginated album index and min/max rating-completeness range filtering.
- Selected albums load an attributed, refreshable CritiqueBrainz community review through exact MusicBrainz release-group identity, with durable positive/unavailable caching and stale-text fallback.
- Album pages show refreshable Last.fm Related Albums, split into locally owned albums and missing releases to explore, with visible tag and artist-relationship evidence.
- Album include/exclude genre filters use the same five-result in-place genre suggestions as Search and Charts.
- Album detail drill-down with cover placeholders, album metadata, rating completeness, TMOE, AE, loved tracks, and Album Score.
- Ordered album track lists with disc/track positions, track durations, ratings, love markers, filenames, and paths.
- Album-level track-list export to CSV, TSV, XLSX, JSON, and TXT with optional calculated columns.
- Exact album-id filtering for detail/export flows, keeping alternate album versions separate.

## Phase 4 Settings Features

- Settings workspace for app preferences.
- Configurable rolling database backup retention, defaulting to 3 backups.
- Persisted dark mode for the desktop app and web-only preview.
- Persisted layout defaults for full, icon-only, or hidden left navigation and shown or hidden right detail panels.
- SQLite schema version 7 with persisted app settings.

## Phase 4 Features

- Statistics workspace with an aggregate-only Luna Library analyst plus library overview, health score, rating completion burndown, library shape by time, loved density, catalog concentration, duration analytics, aggregate outlier stats, decade progress timeline, genre portfolio matrix, a full origin-country Artists/Albums ranking with flags, metadata coverage, rating progress, genre progress, rating distributions, loved-track stats, import delta timeline, import history, and rating history dashboards. Year progress includes an exact dual-ended year range, decade jumps, canonical genre include/exclude filters with the `scores` group, oldest-first auto-growing results, and a fully rated album percentage for every year. Genre progress adds the same exact year and oldest-first decade controls, canonical include/exclude filters with `scores`, Top 12/25/50/100/all display counts, popularity/name sorting, an auto-growing result table, and the fully rated album percentage for every genre.
- SQLite schema version 4 with import delta counters, rating snapshots, and rating events recorded during imports.
- Import history now tracks added, changed, and removed tracks and albums for each import.
- Rating history captures completed, changed, added, and removed rated albums as import-time events.
- Web-only preview mock data covers Statistics alongside Search, Charts, and Imports.

## Phase 3 Features

- Charts workspace with built-in templates for year, decade, genre, scores, album artist, loved albums, AE, and TMOE rankings.
- Custom chart builder for album filters, include/exclude genre lists with five-result in-place suggestions, MusicBrainz artist type/gender/lifecycle filters, album rating min/max, loved-track min/max, ranking metric, display-only sortable table headers, sort direction, result limit, rating completeness min/max range, visible metric columns, and chart view mode.
- Ranked table, compact list, and resizable square cover-grid chart result views, with table headers preserving the current ranked result set and original rank numbers.
- Saved chart configurations stored in SQLite.
- XLSX export for Search and Charts, alongside CSV, TSV, JSON, and TXT.

## Phase 2 Features

- Search workspace with album and track table views with clickable sortable column headers.
- SQLite FTS5 indexes over album, artist, title, genre, publisher, path, and filename fields.
- Composable query builder for inclusive and exclusive text filters, comma-separated genre and exclude-genre lists with five-result in-place suggestions loaded from the canonical genre index and matched anywhere in genre names, MusicBrainz artist type/gender/lifecycle filters, years, release years, album duration in album views, track duration in track views, track count, rated-track count, album rating, track rating, rating completeness min/max ranges, loved-track min/max count in album views, exact track `Love = "L"` min/max filtering in track views, publisher, file path, filename, and view-specific missing metadata flags.
- Genre and exclude-genre lists expand `scores` to Action, Animation, Comedy, Documentary, Drama, Fantasy, Horror, Sci-Fi, Thriller, TV, Video Game, Western, and Anime.
- Active filter chips with one-click removal.
- Saved searches stored in SQLite.
- CSV, TSV, XLSX, JSON, and TXT exports for the current filtered result set, with optional calculated columns and Search export controls for adding IDs, cover metadata, and representative album filename/path columns.

## Phase 1 Features

- Tauri 2 desktop shell with React and TypeScript.
- Desktop launches restore the last saved main-window position, size, and maximized state.
- SQLite database in the app data directory with WAL mode enabled.
- Initial migrations for import runs, backups, raw tracks, normalized tracks, and album aggregates.
- Streaming TSV import with required MusicBee header validation.
- Database backup before each import, retaining the configured rolling backup count.
- Album calculations for total time, rated-track count, rating completeness, loved tracks, TMOE, AE, effective album rating, and Album Score.
- Import progress events surfaced in the UI.

## Album Calculation Rules

- `Year` is the canonical year; MusicBee date-like values such as `2019-06-28` are stored as `2019`.
- `Release Year` is stored as secondary metadata and uses the same date-like year normalization.
- `Album Artist (display)` identifies albums.
- If an album has no `Album Artist (display)` but all tracks share one normalized `Display Artist`, that display artist is used as the album artist; mixed-display-artist albums stay blank.
- Artist grouping treats common Unicode dash variants as a normal hyphen so visually identical artist names stay together.
- `Display Artist` identifies tracks.
- Only exact `Love = "L"` counts as loved.
- Track ratings must be whole-number values from `0` to `5`, including whole-number decimals such as `5.0`.
- Track ratings are normalized to the `0-100` album-rating scale.
- Album Score uses `((effective_album_rating * 0.5) + (ae_ratio * 100) + (tmoe_minutes * 0.3)) / 10 + sqrt(loved_tracks / total_tracks) * ln(1 + loved_tracks) * 15` whenever an effective album rating is present.
- If MusicBee `Album Rating` is missing or `-1`, fully rated albums get a calculated album rating from normalized track ratings.

Albums sidebar **Remove Album** moves the complete album folder to `D:\MUSIC_NOT_ALBUMS\`, verifies the copy, removes the album through Music Library’s transactional importer, and cleans the source only after commit. The current Albums view immediately removes the row and refreshes. A confirmation shows the destination; collisions and changed sources are rejected, and cleanup warnings retain recovery information. The destination outside D:\MUSIC requires Music Library 0.150.7 or newer. Aurora 0.26.7 also exposes Remove Album in expanded album details and rejects old-destination previews.

Album moves now retain their preview, confirmation, progress, and errors when navigating away. Music Library 0.145.10 fixes ordinary/verbatim Windows path resolution for both Remove Album and Move to Inbox. Aurora 0.24.30 keeps the original target and preserves any newly selected album when the move completes.

Aurora automatic folder sync never falls back to a whole-catalog import. If the bounded metadata update cannot safely apply, it returns a reviewed-reconciliation error. Aurora 0.24.35 retains the edits as blocked work; use Music Library’s reviewed import flow to reconcile broader changes before retrying. Supported metadata sync continues normally, without generating whole-library snapshots or backups.

The macOS release gate verifies both architectures with `xcrun lipo "$executable" -verify_arch arm64` and `xcrun lipo "$executable" -verify_arch x86_64`, followed by signature and notarization validation.

Release-note comparisons normalize Windows and Unix line endings; version, note content, artifact and signature checks remain required.


## Report-only library baseline inventory

Run the standard-library Python checker with a new output directory outside your music roots:

```powershell
python Tools/library_inventory/library_inventory.py --database "$env:APPDATA/com.local.musiclibrary/music-library.sqlite3" --root D:/MUSIC --root G:/_BACKUP/SCORES --root H:/Synthwave --output C:/LibraryReports/baseline-2026-09-11
```

The catalog is opened read-only in a consistent read transaction, released before the directory walk. All regular files are inventoried sequentially; audio extensions determine the uncataloged-audio report. The output contains `REPORT.md`, `summary.json`, detailed CSVs, and a separate `inventory.sqlite3` with paths, sizes and timestamps. Existing output directories are refused. A default 2 ms pause per directory reduces pressure; adjust with `--pause-ms`. SQLite caches and row processing are bounded; no media contents are read.

`catalog_not_observed.csv` lists candidates, not confirmed deletions. Unavailable roots, permission errors and skipped reparse points make coverage incomplete. Filesystem changes during the walk can also create transient differences. No tags, hashes, decoding, timestamp comparison, repairs or scheduling are performed. Interrupted runs leave a partial evidence database without a completed summary; use a new output directory to retry. Reports contain local paths and remain local unless explicitly shared.

Verify the checker with `python -m unittest discover -s Tools/library_inventory -v`.

### Verified Aurora track deletions

Aurora sends saved, still-missing MP3 identities to Music Library. Music Library verifies the complete surviving album and commits catalog removals, album metrics, search cleanup, and Updates history atomically. Restored files, unavailable folders, unknown tracks, and changed catalog data prevent deletion sync. Older identity-set failures receive a fresh guarded retry after upgrading Aurora; Music Library must also support verified deletion sync. Empty albums still require the reviewed album-removal workflow.

Aurora intake now discovers albums inside nested artist/category folders while preserving multi-disc album roots and rejecting mixed album tags.

### Chart song title matching

Chart song matching tries the full artist/title first, then existing title aliases, then a fallback that removes balanced parenthetical groups from either the chart title or the library title. For example, `In And Out Of Love (Edit)` can match `In And Out Of Love` by Bon Jovi, and `We Don't Need Another Hero (Thunderdome)` can match the shorter Tina Turner title. Artist matching remains required; printed chart titles and audio-file tags are unchanged.

An exact title always takes priority. Different parenthetical versions are not matched to each other by stripping both titles; a bare title that could select several different versions stays unmatched. Duplicate copies of the same title retain the usual album preference. Empty or malformed parenthetical titles do not gain fallback matches.

These rules apply to singles imports, subsequent catalog reconciliation, and published artist chart histories. To update existing stored singles links without reimporting CSV files, use the chart-match rebuild action in source health.

### Chart identity

Published Charts groups printed chart spellings into one artist or song identity. The identity ignores capitalization, punctuation, accents (`Beyoncé` = `BEYONCE`), "&" versus "and" and "/" or "+" joins (`Daryl Hall & John Oates` = `Daryl Hall John Oates` = `Daryl Hall / John Oates`; `Queen & David Bowie` = `Queen + David Bowie`), and a leading "The" (`The Clovers` = `Clovers`). Song and artist rankings count each distinct week once per identity and show the most printed spelling; other printed spellings appear under the song and in its history. Opening a song's history with any printed spelling returns every week for that identity.

Titles fold case, punctuation, and accents only. Different recordings, such as `Song` and `Song (Live)`, stay separate. Names that differ in more than spelling stay separate too: `ELO` and `Electric Light Orchestra`, `Pink` and `P!nk`, or a lead artist and the same artist "featuring" someone else. Printed chart text is never rewritten.

When no full-credit, title-alias, or parenthetical match exists, chart song matching compares performers: a song matches when the titles match and the chart's lead artist is one of the library track's main performers. `JOHN LENNON – WOMAN` matches `John Lennon & Yoko Ono – Woman`, and `DAVE STEWART WITH BARBARA GASKIN` matches `Dave Stewart & Barbara Gaskin`. Main performers are joined by "&", "and", "/", "+", or commas; guests after "feat."/"featuring"/"ft.", "with", "vs", "x", or in parentheses are ignored, because remakes often feature the original artist (`N-Trance feat. Rod Stewart – Do Ya Think I'm Sexy?` is not Rod Stewart's recording). A library artist who is only a co-credit on the chart does not match (`Kygo & Tina Turner` is not Tina Turner's original), and performer matches to different titles stay unresolved. This applies to singles reconciliation for every chart source and to Chart Busters; run the chart-match rebuild action in source health to update stored links.

The weekly archive stores `artist_group_key` and `title_key` for every row. Archives prepared by earlier versions are keyed automatically the next time Published Charts or Chart Busters prepares the bundled data. This one-time step rewrites all 3.28 million weekly rows and takes about a minute or two; the view shows its preparation message meanwhile. The normalization lives in `src-tauri/src/identity/loose.rs`; Aurora ships an identical copy (as `chart_identity.rs`) and uses the stored keys for track chart peaks, so keep both copies aligned.

### Name matching across features

Charts, the Wish List, Library and Artist Completion, outside-library Discovery, Discogs and Deemix lookups, and album reviews all use the same loose name rules (`src-tauri/src/identity/`). Besides the folding described above, Nordic and ligature letters fold too, so `Røyksopp`, `Röyksopp`, and `Royksopp` are one artist everywhere, and `Ágætis byrjun` matches `Agaetis byrjun`. Version 0.177.0 rebuilt the stored Wish List and Artist Completion keys once to these rules; an entry whose new key was already used by another entry keeps its old key, so nothing is removed.

Owned-album checks (Wish List "in library" and outside-library Discovery) also ignore reissue decorations: a library copy of `OK Computer (Remastered)`, `Rumours (Expanded Edition)`, or `Wish You Were Here [2011 Remaster]` owns the plain title. Live, demo, remix, and new-mix versions stay separate recordings.

The Artists view, artist filters, and the MusicBrainz overlay keep the stricter catalog artist key (case, spacing, and dash variants only), so `Björk` and `Bjork` remain two library artists. See [Backend architecture: Name identity](docs/backend-architecture.md#name-identity).


## Activity Center

Open the **Activity** icon in the top-right corner beside Luna. Its badge counts queued/running work, including jobs waiting for a pause or cancellation to settle; an amber dot flags paused or failed work when nothing is running. The drawer shows progress, estimated time where available, errors, and the latest finished jobs. Filter by **Active**, **Needs attention**, or **Finished**. You can switch workspaces while work continues. Escape closes the drawer and returns focus to its button.

The shared Rust pool has two worker slots and allows one active job per kind. It covers Library Completion album verification, Artist discovery verification, Wish List MusicBrainz searches and verification, Origin Country and Artist Info imports, cover import, Last.fm portrait sync, fanart.tv/Commons artist artwork sync, Music Doctor sync, and MusicBrainz overlay sync. Automatic Doctor and overlay runs use the same pool as manual work. All provider calls retain the shared HTTP/MusicBrainz rate gate.

Album and artist verification can **Pause**, **Resume**, **Retry**, and **Cancel**. Pause settles the current provider check before releasing its worker slot; resume uses the existing persistent item checkpoints. Retry reruns failed checks, or remaining checks after an interrupted/cancelled run, preserving successful checks. Cancel abandons the remaining queue after the current check. The original workspace receives the same state changes immediately.

Origin Country/Artist Info imports, covers and portraits support cancellation at safe item boundaries. Their successful writes remain available; cancelling covers rolls back its current catalog transaction, while artwork already written to the archive may remain. Operations without a resumable checkpoint offer an explicit retry using the saved request. Doctor, overlay and Wish List operations finish their current transaction/request and do not offer running cancellation. Any queued job can be cancelled before it starts. Review partial outcomes in the original workspace before retrying; an import that returned a summary with failed items appears under **Needs attention**.

Jobs persist in the app-data **jobs.sqlite3** database, separate from **music-library.sqlite3**, so progress and controls remain responsive during catalog transactions. Payloads and results stay local and are not exposed in Activity events. Running verification resumes from its checkpoints after restart, paused work stays paused, and cancelling work remains cancelled. Interrupted work without checkpoints is marked failed for review instead of automatically replaying writes. Recent finished history is bounded in the drawer; this machine-local database is not copied with the music catalog. In browser preview, verification uses in-memory demo jobs; durable recovery belongs to the desktop backend.

Catalog restore/rollback requires active jobs to finish or cancel first. A successful catalog replacement invalidates waiting requests and attaches the restored catalog's verification checkpoints, preventing an old queued import from running against the replacement catalog. Reviewed intake preparation/apply, downloads and updater installation retain their existing safety workflows.

### A journey that fits your time

In **Playlist Builder > Sonic journey**, choose **Fit my time**. Set a time budget
(1-720 minutes) and optional source-audio limit, then choose beginning, middle and
ending tracks. An interior stop can expand to its complete album. Review actual
time, unused time, audio size and the final track before saving. Identical MP3
audio payloads do not repeat. Aurora 0.44.0 previews and plays the same plan;
Tonehavn 0.52.0 carries a published linked playlist through Trip Tape. See
[Timed sonic journeys](docs/timed-sonic-journeys.md) for workflow and limits.


### Blind tasting

Listen to a familiar seed and two concealed acoustic neighbors in Aurora or Tonehavn, then reveal, save a discovery or hear its album. Choices do not become ratings. Tonehavn iPhone can retain and download one round for offline play; new rounds and playlist saves need a connection. See [Blind tasting](docs/blind-tasting.md) for entry points, level handling and verification limits.
