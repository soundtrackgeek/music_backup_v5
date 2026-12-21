# Local sonic analysis

**Discovery → Hidden favorites** reuses completed analysis for a shared shelf
with Aurora, a ratings-based ranking prior, favorite anchors and recent-play
exclusions. See [Hidden favorites](hidden-favorites.md) for setup, evidence and limits.

Music Library owns analysis and Aurora reads completed results. MP3 files and
the music catalog are never rewritten by analysis. Start with an album's
**Analyze this album** button, or **Tools → Audio analysis → Analyze favorites**.
Favorites means loved tracks or tracks rated at least four stars. **Analyze
library** queues every cataloged MP3. An unfinished job of the same scope is
continued with its original job/batch identity. After a scan completes, starting
analysis again creates a fresh batch to pick up new imports and changed files.

**Continue analysis** in this panel resumes the saved paused, failed or cancelled
job directly. Its progress, current message and failure reason remain visible;
**Pause analysis** stops at a safe checkpoint. These controls load independently
of coverage, so a slow coverage read does not hide continuation. Unchanged tracks
reuse completed results. Edited scheduling settings are saved before continuing.
Activity Center offers the same controls and stays synchronized with this panel.

## Per-second timelines

Since 0.208.0, analysis also saves a **per-second timeline** for each track: one
row of 29 measurements per second of audio. Tracks that were analyzed before
0.208.0 get theirs the next time analysis runs over them: **Continue analysis**
on a saved queue, **Analyze library**, **Analyze favorites** or **Analyze this
album**. Their existing sound features are kept unchanged.

Since 0.208.1, a saved queue that was checked before timelines existed reopens
its checked entries once, so its progress starts again from zero. Entries that
already have a timeline finish in milliseconds; the rest get only the missing
timeline. This happens once per timeline format, not on every resume. **Tools → Audio analysis** shows how many analyzed tracks have a
timeline and how much space they use.

Each row holds pitch-class energy (12 values), brightness, level, stereo width,
left/right correlation and 13 timbre coefficients, stored as half-precision
numbers. The analyzer decodes the file a second time with both channels kept,
so the Bliss sound features, the similarity index and every saved result stay
exactly as before. See [`timeline.rs`](../Tools/sonic-analyzer/src/timeline.rs)
for the exact columns.

Timelines are kept in `music-timelines.sqlite3` beside the analysis database,
about 58 bytes per second of audio: roughly 11 KB for an average track and
about 12.6 GB for a 1.1-million-track library. Identical files share one
timeline. Timelines are not part of analysis backups; they can always be
rebuilt from the MP3s. Audio longer than three hours keeps its first three hours.

Adding a timeline to an already analyzed track takes about 0.35 seconds for a
four-minute song, and analyzing a new track takes about 1.8 times as long as
before. If a timeline cannot be decoded, the error is saved with the timeline,
the track's analysis is kept, and the track is not listed as failed. A
**Verify reused results** scan never decodes audio, so it does not add timelines.

Since 0.209.0 an album page's **Sound timeline** panel draws a track's timeline:
level, brightness, stereo width, left/right correlation and pitch classes, with a
readout for any second. It reads through the read-only catalog connection with the
analysis and timeline files attached (`sonic_timeline_view.rs`), checks that the file
is unchanged since analysis, and averages tracks longer than 600 seconds into at most
600 points. Level is averaged as power, so loud seconds are not hidden by quiet ones.
Later features such as sections inside a track and a stereo health check use the same
data; see [What Songstress could add](songstress-stereo-and-timeline-2026-10.md).

## Sound search

Open **Search → By sound** and describe what you want to hear, such as “rainy
Sunday jazz” or “aggressive metal with distorted guitars”. Year and track rating
filters apply before ranking. Results show artwork, year, rating, and the sound
similarity score. Use the track title to open its album or click the artist name.
**Save as playlist** saves the displayed matches in order.

In **Playlists → Create Smart playlist**, enable **Describe a sound** to keep the description
and metadata rules together and rerun them on refresh. A description and sound
examples are separate rule options. Both sound searches exclude banned tracks,
deduplicate recordings, and include at most three tracks per artist.

It uses the LAION CLAP model `larger_clap_music_and_speech` (Apache-2.0), through the
ONNX export `Xenova/larger_clap_music_and_speech` at a pinned revision. The model
files download on the first analysis run into
`<app data>/clap-model/larger_clap_music_and_speech-e9fd5ac/` (about 475 MB on
Windows, 330 MB on macOS). Each file is checked against its SHA-256 before use, and an
interrupted download resumes.

An analysis job runs step 2 after step 1. For each checked track it reads the
track's timeline, skips stretches more than 10 dB quieter than the track's median
(intros, fades, hidden-track silence), and embeds up to three ten-second windows
spread through the rest. A track's embedding is the mean of its windows. Tracks
without a timeline get evenly spread windows. A file that changed since its
Bliss analysis is skipped until the next run re-analyzes it. Files that cannot be
decoded are recorded and not retried.

The model runs in a separate program, `music-clap-worker`. On Windows it uses the GPU
through DirectML (`DirectML.dll` ships beside it) and falls back to the CPU when no
usable GPU is found. The panel shows which one the last run used. Set
`MUSIC_CLAP_DEVICE=cpu` to force the CPU. If the worker crashes, the job restarts it
and retries the affected tracks one at a time. A track that crashes it on its own is
recorded as failed once the restarted worker has handled another track. Three crashes
in a row stop the job with the worker's message; results so far stay saved.

Progress is saved after every eight tracks. Pause, a crash or closing the app keeps
everything embedded so far. The schedule (idle time and hours) applies to step 2 too.
Embeddings are stored by audio hash in `music-clap.sqlite3`, 1 KB each (about 1.3 GB
per million tracks). Queries are cached there too. Search scores the available
embeddings or the subset selected by your filters.

Intel Macs cannot run sound search: ONNX Runtime has no build for them.

## Idle time and scheduling

Windows defaults to starting new files only after five minutes without keyboard
or mouse input. Save a different threshold (1–120 minutes) or disable idle-only
analysis. Optionally restrict work to local hours, for example 22:00–08:00;
midnight-spanning windows are supported and the ending hour is exclusive.
Both conditions must be satisfied when both are enabled. Starting album,
favorites, or library analysis saves the settings shown on screen before
queueing the job. Use **Save schedule** to apply changes to an existing job.
If saving fails, analysis is not queued. Settings are durable and a running job
checks them before its next file; Activity Center changes from **Waiting** to
**Analyzing** before processing that file. A file already being
analyzed can finish when you return to the computer.

Keep Music Library running (minimized is fine) and the computer awake. This
release does not install a Windows service, wake sleeping computers, or change
power settings. Windows idle detection measures keyboard/mouse input; watching
a video without input can count as idle. On macOS, use the time window or manual
Activity Center controls; automatic input-idle detection is Windows-only.

One file runs at a time in an isolated analyzer process; its DSP stages can use
multiple cores. Windows gives that process below-normal priority. Music Library
continues to handle other Activity Center jobs while analysis waits. Pause,
resume, cancel, and retry in Activity Center. Completed files survive pauses,
restarts, cancellation, and failed batches; retry retains completed checkpoints.

Since 0.192.1, analyzer results and diagnostics travel through pipes, with both
streams read concurrently. Since 0.208.0 results may use up to 1 MiB, for
per-second timelines; diagnostics stay limited to 64 KiB. Analysis no longer creates
or reopens temporary output files for each track. This fixes Windows **Access is
denied** failures when a random `.tmp...` filename collides with an existing Temp
directory, including names differing only by letter case. After updating, choose
**Continue analysis** to retry failed entries and resume pending work. Completed
analysis and the saved queue are retained; no Temp-folder cleanup is needed.
Excessive analyzer output is treated as a fatal process/protocol error, with
completed checkpoints saved. Pause/cancel and the per-track timeout still stop
the child process.

### Queue storage

`sonic-work.sqlite3` stores file queues and checkpoints, while
`music-analysis.sqlite3` stores the actual reusable audio results. Older versions
retained a separate full-library queue for every new analysis job, including
cancelled runs; those repeated paths and their indexes could occupy many GB.

Before processing more tracks, Music Library 0.190.2 reclaims older superseded
queues. It keeps every live/paused queue and the newest queue for each scope and
album. Completed analysis, unresolved failures, schedule settings and job history
are retained. Retry on an older reclaimed job rebuilds its queue against the
current catalog and reuses saved results for unchanged files. Its progress can
restart while cached tracks are checked; no completed audio analysis is discarded.

Cleanup reports its progress in the panel and Activity Center, deletes in durable
chunks and resumes safely after interruption. Large amounts of free space are
compacted; subsequent reclamation uses incremental vacuum. The first cleanup of
a large database can take several minutes. Existing readers can defer physical
compaction, and freed pages remain reusable until it can finish. MP3 files and
the catalog are not changed by this maintenance.
If another reader deferred compaction, pausing and continuing analysis retries it.

### Remaining time and failures

The estimate measures successful new analysis in the current run. Cached skips,
failed files and previous checkpoints do not increase the measured processing
rate. It appears after three successful samples and clears while waiting for
idle/scheduled hours or after a failure. Resume starts a fresh measurement.
The estimate describes active processing time; it does not predict when the
computer will next be idle. Remaining queued files are conservatively treated
as needing analysis until checked, so more cached results can shorten the run.

Music Library 0.186.3 saves individual file failures and continues the queue,
including consecutive failures within an album. Missing, unreadable, corrupt,
unsupported or timed-out files remain in **Failed tracks** for later retry.
An analyzer launch failure, unexpected process exit, invalid response or database
fault stops the job immediately with the last error in Activity Center. Completed
results and remaining checkpoints remain saved. Fix the reported problem, then
**Retry** the same job. A completed scan with failed tracks still needs attention.

The decoder supports MPEG layers I, II and III inside cataloged `.mp3` files and
ID3/APE metadata, including large covers. For a finite file without a readable
header duration, it decodes audio packets to EOF using the same mono conversion
and resampling as the normal decoder. The fallback bounds PCM input to 256 MiB
and fails rather than silently analyzing a truncated prefix. The host retains
its three-minute per-track timeout. No source files are converted or rewritten.
The existing feature profile stays compatible; completed work is reused.

## Failed tracks and coverage check

Music Library 0.186.0 adds **Tools → Audio analysis → Failed tracks**. It lists
unresolved filenames, folders, the latest saved failure reason and time, with
50 tracks per page. Older errors are imported on upgrade; their original failure
time was not recorded. The failed count covers all runs, including cancelled jobs.
Starting a new library batch does not hide these errors.

**Retry failed tracks** creates a separate queue containing only the current
unresolved failures. It saves your visible schedule before queueing and supports
Activity Center pause, resume, cancel and retry. Finish or cancel an existing
audio analysis job first, including a paused job, before creating another one.
Pending tracks in the original library queue are preserved. Completed features
are reused. A failure's reason stays visible while queued or paused and is
replaced on another failure; successful analysis or verified reuse removes it.
The list stores the latest unresolved outcome, not an attempt-by-attempt history.

**Export failed tracks CSV** opens a Save dialog and exports the complete current
list, including pages not visible on screen. The UTF-8 CSV includes filename,
folder, reason, last failed UTC timestamp and track key. Quoted/multiline errors
are preserved and spreadsheet formula prefixes are escaped. Cancelling the
dialog does nothing. Export never retries tracks or changes music files.

Run **Analysis coverage check → Check analysis coverage** after your full scan,
or whenever you want to check progress against the master catalog. The reference
is Music Library's active `music-library.sqlite3`, not just the last job's queue.
Every cataloged MP3 is compared by folder and filename with completed results
and audio features for the current profile. The report shows analyzed and
missing totals, separating recorded failures from tracks needing analysis:
no saved result, an older analysis profile, or missing saved audio features.
Failures for tracks no longer in the master catalog remain in Failed tracks but
are excluded from catalog coverage. Non-MP3 tracks are excluded.

The check reads catalog and analysis databases without decoding or opening each
music file. It reports saved coverage, not a filesystem-integrity or corruption
audit. A check can run while analysis is working; recheck to see later results.
**Export missing analysis CSV** exports all current gaps with their status,
reason and catalog track ID. Use **Retry failed tracks** for recorded failures;
**Analyze library** picks up other gaps while reusing completed work.

## Results you can use immediately

In Music Library's **Discovery → Because You Played / Loved**, sound neighbors
blend with cached Last.fm and genre evidence. The **Similar unrated albums** tab
uses high-score or loved albums as anchors and requires zero rated tracks on
every suggestion. Played/Loved continue to accept albums under 50% rated.
Recommendations exclude recent albums and every anchor artist, and rotate across
anchors and candidate artists. Agreements between sound and Last.fm rank first;
every third mixed suggestion slot starting with the second prefers a sound link
when the current anchor has one. **See all → Connection → Sonic similarity**
filters sound links, including recommendations also supported by Last.fm.

Sound evidence requires the current analysis profile, current local files, at
least 50% MP3 coverage and at least three analyzed tracks (all tracks for smaller
albums). Imported fingerprints alone are insufficient until local paths have
been verified. Up to eight anchors share one analyzed-path scan, with 12 nearest
eligible neighbors each and a maximum 48-album verification shortlist per anchor;
overlapping shortlists share file verification. Distances are used for ordering,
not presented as similarity percentages. These are a bounded discovery pool,
not an exhaustive list of all analyzed albums.

The shelf reports coverage or an unavailable-cache explanation. Start or resume
analysis in Tools, then refresh suggestions to use newly completed work. Today's
Daily Edition stays saved until explicit refresh; older snapshot formats upgrade
once for today, while archived editions keep their original evidence.

Each successful file is published to `music-analysis.sqlite3` beside the Music
Library catalog. `sonic-work.sqlite3` keeps batches, per-file errors, and schedule
settings. `sonic-worker.lock` enforces one writer across GUI and headless bridge
processes; its OS lock is automatically released after a crash.

**Sounds like** lists recently analyzed seeds, finds similar current library
tracks, and saves a playlist in the existing Playlists workspace. Album Artist
and Track Artist stay distinct. Aurora's Track sidebar has **More like this**,
rating/genre filters, and **Start sonic radio**. Radio excludes Ban tracks and
current Aurora pending rating/Love edits, limits each refill to three tracks per
artist and two per album, and refills before the queue runs out. The seed,
filters, and queued identities persist across restarts. Start a new station after
the bounded 1,900-track session. Starting another playback queue ends the station.

In Aurora Songs search, `sonic:yes` selects tracks with saved results for the
current profile; `sonic:no` selects tracks without them. They combine with other
search fields and boolean operators. Albums/Artists qualify through matching
tracks; `sonic:no` includes albums with any unanalyzed track. Counts and searches
describe saved coverage, rather than scanning every music file for freshness.
Similarity checks seed and shortlisted candidate file size/time observations
and excludes missing or changed files until they are reanalyzed.

## Album similarity

In **Albums**, select an album and use **Sounds like this album → Find similar
albums**. Open a result to inspect it. Music Library 0.179.0 and Aurora 0.30.0
reuse the existing compatible MP3 features: no reanalysis is needed for this
feature. Every usable track has equal weight in the album's mean feature vector,
and the same profile-specific distance matrix ranks albums by that mean.

Choose at least **50%**, **80%**, or **Complete albums only**. Both seed and
matches must meet the chosen threshold and have at least three usable analyzed
tracks, or every track for one- and two-track releases. Counts are relative to
all cataloged MP3 tracks in the album. Banned, missing, changed, malformed, and
incompatible results do not contribute; results clearly label partial coverage.
Album IDs keep editions and identically named albums separate, including multi-disc
albums whose tracks share one catalog album ID. Album Artist supplies the label.

Rollups use a consistent read snapshot of the current catalog and saved results;
they are rebuilt on each request and become available as checkpoints accumulate.
Ranking streams one album at a time and retains a bounded shortlist. The seed
and every contributing file in shortlisted albums are checked for freshness,
and those album means are recalculated before final ranking. The displayed pool
count describes albums with enough saved analysis before these freshness checks.

Aurora's Album sidebar adds **More like this album**, with open/play actions and
**Start album sonic radio** after finding matches. Radio ranks individual tracks
against the seed album's mean, excludes the seed album's tracks, retains the
existing rating/genre/Ban filters and diversity limits, and persists the album
seed and coverage threshold. A running station refreshes its mean when it refills,
so further analysis of a partial seed is included. It remains anchored to that
album. Pending Aurora Ban edits also apply to album comparisons.

## Sonic journey playlists

Music Library **Playlist Builder → Sonic journey** and Aurora **Track sidebar →
Sonic journey** connect **2–10 ordered track stops**. Search analyzed tracks by
artist/title; Aurora can also add the currently selected track while you browse.
Add, remove, or reorder stops, then choose **1–10 connecting tracks between each
pair**. Five stops and three connectors per leg produce 17 tracks. Every chosen
stop remains in its original position relative to the other stops; tracks never
repeat across the journey. The maximum is 100 tracks.

Minimum rating and **first stop's genre** apply to connecting tracks. Explicitly
chosen stops can have other ratings/genres, but every stop and connector must
have compatible current MP3 analysis and must not be banned. Partial-library
analysis is enough; missing stop analysis and insufficient eligible connectors
are reported separately. The builder returns a complete journey or no playlist,
so it never silently drops a stop or reduces the requested length.

The shared math interpolates sound-feature waypoints between each stop, streams
analyzed candidates into bounded shortlists, and uses a bounded beam search to
balance adjacent sound changes and waypoint proximity. It is an approximation,
not a global shortest path or a promise of matched BPM/key or seamless mixing.
Only stops and shortlisted files are checked for freshness, keeping memory and
filesystem work bounded as the library grows. No decoding or full reanalysis is
required. Browser previews use sample analysis rather than real music files.

Review the complete numbered playlist, name it, and choose **Save journey
playlist**. The exact reviewed sequence is revalidated and saved as an ordinary
Music Library playlist, not regenerated at save time. Changed/missing/banned
tracks require a new preview. Aurora honors pending Ban/rating edits when
building and revalidating; the companion also checks its catalog on save, so
pending changes may need to finish syncing first. Aurora can **Play journey**
with shuffle disabled and radio stopped. Its draft survives track selection
changes in the running app. Music Library 0.180.0 is required for Aurora's save
bridge; Aurora 0.31.0 adds the journey controls.

## Reuse and reproducibility

Saved journeys keep their reviewed order. Smart refresh is unavailable for these
playlists because rebuilding from ordinary catalog filters would lose their
chosen stops and sonic connections.

Audio identity is SHA-256 over the MP3 payload, excluding leading ID3v2 and
trailing ID3v1/APE tags. Retagging does not require decoding again. Current file
observations avoid even hashing unchanged paths. Changed paths are hashed again;
identical audio can reuse saved features. Numeric catalog IDs are resolved at
query time, so reimporting does not bind results to another track. A moved file
can reuse its audio after it is queued at its new cataloged path.

The fixed profile is `bliss-0.13.0-symphonia-0.6.1-v2-full-mp3`: full-file
Symphonia 0.6.1 decoding and Bliss 0.13.0 feature version 2 (23 values), with
Bliss's profile-specific weight matrix stored alongside results. Profile
mismatches are excluded. This is musical similarity, not an acoustic duplicate
fingerprint. MP3s over 512 MiB and analyses exceeding three minutes per file are
reported as failures; failed files do not stop the remaining batch.

Nearest-track ranking currently streams analyzed vectors and keeps a bounded
candidate list. It does not load the million-track catalog into memory. This
release loads track display metadata only for final matches, counts album
coverage only in albums with analyzed paths, and clones journey metadata only
when shortlisted. All MP3s in a candidate album still count toward its coverage.
See [the native performance proof](sonic-performance.md) for measurements and
repeatable snapshot checks. This
release does not yet implement an approximate nearest-neighbor index.

## Backup and cross-PC reuse

Music Library 0.181.0 adds **Tools → Audio analysis → Backup and cross-PC reuse**.
The default destination is **OneDrive\\_musicbackup\\sonic-analysis**, beside the
other shared backups. OneDrive's configured Windows root is detected; if it is
unavailable, or on macOS, choose your synced folder using **Choose backup folder**.
You can also choose another drive or a share. Each backup has a unique name;
earlier backups and backups made by another computer are preserved.

1. On the source computer, select **Back up analysis**. The analyzer may remain
   running: the SQLite backup API pins one read view including committed WAL
   data. A self-contained `.sonic-backup` file is published only after snapshot
   validation and checksum calculation. Wait for OneDrive to finish uploading.
2. On the receiving computer, install Music Library 0.181.0 or newer and make
   your catalog and MP3s available at the cataloged paths. Download the archive
   in OneDrive (make it available offline). Choose **Choose backup to restore**
   and review its date, size and reusable audio count.
3. Pause any running analysis in Activity Center, then select **Merge this
   backup**. Restore checks the full archive again, including the reviewed
   checksum. Existing feature results are preserved, identical results are
   skipped, and conflicting features/weights abort and roll back the merge.
   Existing compatible features get a safety archive under the local app-data
   `backups/sonic-analysis` folder before merging.
4. Select **Verify reused analysis**. It saves the visible idle/hours settings
   and scans cataloged MP3s using the same pause/resume/cancel/retry controls as
   analysis. It fingerprints files and binds matching cached features to the
   current local path, catalog identity, size and timestamp. Each completed
   checkpoint immediately supports `sonic:yes`, similarity, radio and journeys
   in Aurora. Refresh coverage or rerun an Aurora search to see new results.

Verification has its own Activity Center entry, so an extraction job can remain
paused. The two jobs share one writer slot; resuming extraction while verification
runs queues it safely until verification finishes. Coverage reports the active
batch when an older extraction job resumes. Verification refuses an empty cache
before preparing a large queue.

Archives contain only compatible audio hashes, feature vectors and weights:
no music, catalog, device paths, numeric IDs, schedule, queues or credentials.
The format has an explicit archive/schema/profile version, 23 dimensions,
SHA-256, row/size bounds and integrity checks; unsupported, unsafe, truncated or
corrupt archives are rejected before merge. Hashing uses the MP3 audio payload,
so tag-only differences and different catalog IDs/root paths can reuse results.
Imported paths/timestamps are never trusted as proof of local analysis.

Backing up, checking an archive (including the check automatic retention makes
before deleting an older archive) and merging all work on local copies in the
`sonic-backup-staging` folder inside the app data folder. A backup needs free
space for a full snapshot of `music-analysis.sqlite3` plus the smaller portable
database. The copies are removed when each step finishes. If Music Library quits
or restarts partway (for example to install an update), they are removed the next
time it starts, before any backup can begin.

Verification still reads local audio, so a large library can require substantial
disk/network I/O. It never decodes or analyzes files missing from the restored
cache. Those remain unanalyzed; use normal favorites/album/library analysis when
ready. Normal analysis also uses the cache, so an existing paused job can simply
resume after restore. Cancel leaves merged features and verified checkpoints
intact. A cloud upload or real second-computer transfer is not confirmed merely
by successful local export. Use these archives instead of copying live SQLite
or WAL files.

### Automatic backups (0.182.0)

In the same panel, enable **Automatic backups**, set **Backup every (hours)**
(1–168, default **6**) and **Backups to keep** (1–1000, default **7**), and
select **Save automatic backup settings**. They use the folder shown above,
normally **OneDrive\\_musicbackup\\sonic-analysis**. Save again after choosing
a different folder. Automatic backup is initially off until you enable it.

Music Library must be open. The native scheduler checks once a minute;
enabling it or changing its folder/interval makes the first backup due immediately.
After a successful backup, the next deadline is the configured number of hours
after that run started. Deadlines survive restarts and sleep: an overdue backup
runs once when the app is available, rather than replaying every missed interval.
There is no Windows scheduled task or background service while the app is closed.
The analyzer can continue running during export, independently of its idle/hours
settings. Export failures (including no completed results or an unavailable
destination) keep existing archives and retry after five minutes; last/next backup
and errors are visible here. Disabling automatic backups stops future runs;
an export already in progress may finish.

After a new archive succeeds, retention keeps the newest configured number of
**this computer's automatic archives in the saved folder**. Ownership receipts
and full checksum/schema validation are required before pruning. Changed,
manual and other computers' archives are preserved, as are backups in previous
folders. Lowering retention takes effect after the next successful backup.
Modified or unreadable archives are released from automatic management and
preserved; the panel reports this so they do not block future retention.
Settings, deadlines and ownership records live in device-local
`sonic-backup-state.sqlite3`, excluded from portable archives. Manual backups
remain available and do not reset the automatic deadline. OneDrive's own client
performs upload; a locally saved backup still does not confirm cloud upload.

## Development and licensing

Similarity requests in Music Library 0.184.0 and Aurora 0.32.0 use a local
persistent index of completed vectors and album means. The first request builds
it in the background; recent checkpoints remain usable through a bounded delta
and full-scan fallback. Portable backups omit this disposable cache and receiving
PCs rebuild it. See [index operation and scale proof](sonic-index-performance.md).

`npm run sonic:prepare` builds the standalone `Tools/sonic-analyzer` executable
and copies a target-suffixed binary into `src-tauri/binaries` for Tauri bundling.
Universal macOS builds prepare both Apple Silicon and Intel sidecars as well as
the combined universal binary: Tauri validates the architecture-specific
sidecar during each Cargo build before packaging the universal app.
`npm run sonic:test` checks the independent MIT result/math contract against
Bliss's weighted distance and verifies analyzer packaging for macOS and Windows.
The applications use that small contract without
linking Bliss. The analyzer is GPL-3.0-only; its license and source notice ship
with Music Library. Its corresponding source, exact dependency lock, and build
script are available in the same release's GitHub source archive. See
[the analyzer notice](../Tools/sonic-analyzer/NOTICE.md). The process boundary is
an architectural choice, not a claim that it removes license obligations.

A 16-file pilot on the Ryzen 5 7600X computer averaged 0.454 seconds per file
(average catalog duration approximately 178 seconds) with compilation idle:
about 5.8 days of raw extraction for 1.1 million MP3s. Allow roughly 7–10 days of
continuous work, or 2–3 weeks at eight hours daily. This small, warm-cache sample
does not measure the full job's hashing/checkpoint overhead or the duration
distribution of the whole library; it is a planning estimate.

### Timed journeys

The **Fit my time** mode extends Sonic journeys with time and optional source-audio
byte budgets, required stops and one complete album block. The shared planner
never truncates tracks or repeats identical analyzed payloads. See
[timed sonic journeys](timed-sonic-journeys.md) for the versioned contract,
review/save guarantees, publication path and bounded-search limitations.
