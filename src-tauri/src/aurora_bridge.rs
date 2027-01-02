use crate::folder_sync::{self, BatchAlbumAction, BatchAlbumInput};
use crate::soulseek::soundcheck::{self, SoundcheckStatus};
use crate::{covers, db, importer, music_doctor};
use anyhow::{anyhow, bail, Context, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

mod album_relocation;

const PROTOCOL_VERSION: u32 = 1;
const PLAN_FORMAT_VERSION: u32 = 3;
const BRIDGE_DIRECTORY: &str = "aurora-bridge";
const APP_DATA_OVERRIDE: &str = "MUSIC_LIBRARY_BRIDGE_APP_DATA_DIR";
const GENERAL_ROOT_OVERRIDE: &str = "MUSIC_LIBRARY_BRIDGE_GENERAL_ROOT";
const SCORES_ROOT_OVERRIDE: &str = "MUSIC_LIBRARY_BRIDGE_SCORES_ROOT";
const SYNTHWAVE_ROOT_OVERRIDE: &str = "MUSIC_LIBRARY_BRIDGE_SYNTHWAVE_ROOT";
const MAX_TRANSFER_ENTRIES: usize = 50_000;
const MAX_SYNC_FOLDERS: usize = 32;
const MAX_SYNC_TRACKS: usize = 50_000;
const SYNC_SNAPSHOT_PREFIX: &str = "album-folder-aurora-sync-";
const DEPRECATED_SYNC_BACKUP_PREFIX: &str = "music-library-aurora-sync-";
const DEPRECATED_SYNC_BACKUP_SUFFIX: &str = "-before-import.sqlite3";
const STAGING_OWNER_FILE: &str = ".aurora-intake-owner.json";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BridgeProgress {
    operation: String,
    stage: String,
    message: String,
    completed_albums: usize,
    total_albums: usize,
    processed_files: usize,
    total_files: usize,
    processed_bytes: u64,
    total_bytes: u64,
}

struct BridgeProgressReporter {
    path: PathBuf,
    operation: String,
    total_albums: usize,
    total_files: usize,
    total_bytes: u64,
    processed_files: usize,
    processed_bytes: u64,
}

impl BridgeProgressReporter {
    fn new(request_path: &Path, operation: &str) -> Self {
        Self {
            path: request_path.with_extension("progress.json"),
            operation: operation.to_owned(),
            total_albums: 0,
            total_files: 0,
            total_bytes: 0,
            processed_files: 0,
            processed_bytes: 0,
        }
    }

    fn configure_transfer(&mut self, plan: &StoredPlan) {
        self.total_albums = plan.albums.len();
        self.total_files = plan
            .albums
            .iter()
            .map(|album| album.inventory.files.len())
            .sum();
        self.total_bytes = plan
            .albums
            .iter()
            .flat_map(|album| &album.inventory.files)
            .map(|file| file.size_bytes)
            .sum();
        self.processed_files = 0;
        self.processed_bytes = 0;
    }

    fn disabled(operation: &str) -> Self {
        Self {
            path: PathBuf::new(),
            operation: operation.to_owned(),
            total_albums: 0,
            total_files: 0,
            total_bytes: 0,
            processed_files: 0,
            processed_bytes: 0,
        }
    }

    fn report(&self, stage: &str, message: impl Into<String>, completed_albums: usize) {
        if self.path.as_os_str().is_empty() {
            return;
        }
        if let Ok(bytes) = serde_json::to_vec(&BridgeProgress {
            operation: self.operation.clone(),
            stage: stage.to_owned(),
            message: message.into(),
            completed_albums,
            total_albums: self.total_albums,
            processed_files: self.processed_files,
            total_files: self.total_files,
            processed_bytes: self.processed_bytes,
            total_bytes: self.total_bytes,
        }) {
            // Progress is advisory and short-lived. Avoid a disk flush for every copied file;
            // Aurora ignores a partially observed update and reads the next one.
            let _ = fs::write(&self.path, bytes);
        }
    }

    fn transferred_file(&mut self, size_bytes: u64, completed_albums: usize, name: &str) {
        self.processed_files = self.processed_files.saturating_add(1);
        self.processed_bytes = self.processed_bytes.saturating_add(size_bytes);
        self.report(
            "transferring",
            format!("Copied and verified {name}"),
            completed_albums,
        );
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BridgeRequest {
    protocol_version: u32,
    operation: String,
    #[serde(default)]
    payload: Value,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreviewBatchRequest {
    source_path: String,
    category: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SelectionTarget {
    source_path: String,
    category: String,
    #[serde(default)]
    album_only: bool,
}

#[derive(Debug, Deserialize)]
struct PreviewSelectionRequest {
    targets: Vec<SelectionTarget>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreviewMoveToInboxRequest {
    album_id: String,
    inbox_path: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApplyBatchRequest {
    plan_id: String,
    session_id: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SyncExistingFoldersRequest {
    folder_paths: Vec<String>,
    #[serde(default)]
    changed_file_paths: Vec<String>,
    #[serde(default)]
    deleted_file_paths: Vec<String>,
    /// The user reviewed this album edit (Aurora's auto-tagger), so renumbered and removed
    /// tracks may be synced together with album tag changes.
    #[serde(default)]
    reviewed_album: bool,
}

#[derive(Clone, Debug)]
struct ExistingFolderScope {
    folder: PathBuf,
    album_id: String,
    track_count: usize,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
enum SyncedFolderStatus {
    Updated,
    Unchanged,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SyncedFolderReceipt {
    folder_path: String,
    status: SyncedFolderStatus,
    changed_tracks: i64,
    changed_albums: i64,
    import_run_id: Option<i64>,
    backup_path: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SyncExistingFoldersResult {
    synced_folder_count: usize,
    updated_folder_count: usize,
    changed_tracks: i64,
    changed_albums: i64,
    import_run_ids: Vec<i64>,
    backup_paths: Vec<String>,
    folders: Vec<SyncedFolderReceipt>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoryCapability {
    id: String,
    label: String,
    destination_root: String,
    available: bool,
}

#[derive(Clone, Debug)]
struct CategoryDefinition {
    id: &'static str,
    label: &'static str,
    root: PathBuf,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct StoredPlan {
    format_version: u32,
    plan_id: String,
    session_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expected_changed_albums: Option<i64>,
    source_path: String,
    category: String,
    category_label: String,
    destination_root: String,
    snapshot_path: String,
    #[serde(default)]
    destination_roots: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    operation: PlanOperation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    removal_scope: Option<importer::AlbumRemovalScope>,
    albums: Vec<StoredAlbum>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum PlanOperation {
    #[default]
    Intake,
    MoveToInbox,
    RemoveAlbum,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct StoredAlbum {
    source_path: String,
    destination_path: String,
    artist: String,
    album: String,
    year: String,
    track_count: usize,
    #[serde(default)]
    action: BatchAlbumAction,
    #[serde(default)]
    existing_track_count: usize,
    #[serde(default)]
    matched_track_count: usize,
    #[serde(default)]
    existing_rated_track_count: usize,
    #[serde(default)]
    existing_loved_track_count: usize,
    inventory: FolderInventory,
    #[serde(default)]
    existing_inventory: Option<FolderInventory>,
}

impl StoredAlbum {
    fn identical_track_files(&self) -> bool {
        let Some(existing) = &self.existing_inventory else {
            return false;
        };
        let mp3_files = |inventory: &FolderInventory| {
            inventory
                .files
                .iter()
                .filter(|file| {
                    Path::new(&file.relative_path)
                        .extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("mp3"))
                })
                .cloned()
                .collect::<Vec<_>>()
        };
        let incoming = mp3_files(&self.inventory);
        self.action == BatchAlbumAction::Replace
            && !incoming.is_empty()
            && incoming == mp3_files(existing)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct FolderInventory {
    digest: String,
    directories: Vec<String>,
    files: Vec<InventoryFile>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct InventoryFile {
    relative_path: String,
    size_bytes: u64,
    sha256: String,
}

#[derive(Clone, Debug)]
struct PublishedAlbum {
    root: PathBuf,
    destination: PathBuf,
    inventory: FolderInventory,
    plan_id: String,
    index: usize,
    action: BatchAlbumAction,
    recovery: Option<PathBuf>,
    existing_inventory: Option<FolderInventory>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ApplyJournal {
    format_version: u32,
    plan_id: String,
    phase: String,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct PostcommitState {
    quality_cached: bool,
    covers_archived: bool,
    /// Set when retrying can no longer succeed (an album changed after import), so
    /// later previews stop re-reading every album of this import.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    abandoned: Option<String>,
}

impl PostcommitState {
    fn finished(&self) -> bool {
        (self.quality_cached && self.covers_archived) || self.abandoned.is_some()
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct StagingOwner {
    plan_id: String,
    album_index: usize,
}

const MAINTENANCE_FLAG: &str = "--aurora-maintenance";

/// Starts a detached helper for the work an Aurora operation deferred: the chart re-match
/// after an album removal, and the smart playlist refresh after an import. Both search the
/// whole catalog, so running them inside the operation kept Aurora waiting; this way they
/// run whether or not the desktop app is open. Best effort: each marker stays pending if
/// the helper cannot start, and the next bridge operation (or the desktop app, for smart
/// playlists) starts it again.
fn start_deferred_maintenance(app_data_dir: &Path) {
    if !db::smart_playlist_refresh_pending(app_data_dir) && !db::chart_rematch_pending(app_data_dir)
    {
        return;
    }
    let Ok(executable) = std::env::current_exe() else {
        return;
    };
    let mut command = std::process::Command::new(executable);
    command
        .arg(MAINTENANCE_FLAG)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    }
    if let Err(error) = command.spawn() {
        eprintln!("Could not start the deferred smart playlist refresh: {error}");
    }
}

fn run_deferred_maintenance() -> Result<()> {
    let app_data_dir = bridge_app_data_dir()?;
    if !db::smart_playlist_refresh_pending(&app_data_dir) && !db::chart_rematch_pending(&app_data_dir)
    {
        return Ok(());
    }
    // Every write this helper makes (chart re-match, smart playlist refresh, and the closing
    // optimize/checkpoint) happens under the maintenance lock and the bridge workflow lock.
    // Bridge requests that find the maintenance lock held wait (`BridgeProcessLock::acquire`)
    // instead of meeting a busy catalog; an Aurora batch removal starts its next album right
    // after the previous one commits, which is when this helper runs.
    let Some(_maintenance_lock) =
        db::MaintenanceLock::try_acquire(&app_data_dir, db::CHART_REMATCH_LOCK)?
    else {
        // Another helper is running; it rereads both markers before it finishes.
        return Ok(());
    };
    // Declared after the maintenance lock so it is released first: a waiting request then
    // never sees the workflow lock held without the maintenance lock.
    let _bridge_lock = acquire_bridge_lock_for_maintenance(&app_data_dir)?;
    let database = app_data_dir.join("music-library.sqlite3");
    let pool = db::pool_for_path(&database)?;
    let outcome = (|| -> Result<()> {
        // Smart playlists can filter by chart rank, so relink charts first.
        if let Err(error) = run_deferred_chart_rematch(&app_data_dir, &database) {
            eprintln!("Deferred chart re-match failed: {error:#}");
        }
        // A newer import can rewrite the marker while a refresh runs; refresh again for it.
        for _ in 0..3 {
            if !db::smart_playlist_refresh_pending(&app_data_dir) {
                break;
            }
            let conn = open_database(&database)?;
            let ran = db::run_deferred_smart_playlist_refresh(&app_data_dir, &conn)?;
            drop(conn);
            if ran.is_none() {
                // The desktop app holds the refresh; it will see the marker again.
                break;
            }
        }
        Ok(())
    })();
    if let Err(error) = pool.shutdown() {
        eprintln!("Could not optimize/checkpoint the catalog after maintenance: {error:#}");
    }
    outcome
}

/// How long a bridge request waits for running background maintenance (a chart re-match
/// takes 25-40 s on a large catalog) before it reports the workflow as busy.
const CHART_REMATCH_WAIT: Duration = Duration::from_secs(4 * 60);

/// The helper yields to Aurora: it only polls for the workflow lock, so a bridge request
/// that arrives meanwhile can take it first, and the helper runs once the requests stop.
fn acquire_bridge_lock_for_maintenance(app_data_dir: &Path) -> Result<BridgeProcessLock> {
    let deadline = std::time::Instant::now() + Duration::from_secs(60 * 60);
    loop {
        match BridgeProcessLock::try_acquire(app_data_dir) {
            Ok(lock) => return Ok(lock),
            Err(_) if std::time::Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(500));
            }
            Err(error) => return Err(error),
        }
    }
}

/// Runs a deferred chart re-match. The caller holds the maintenance and bridge workflow
/// locks, so it never writes during an Aurora operation; bridge requests never take the
/// maintenance lock, so the two cannot wait on each other.
fn run_deferred_chart_rematch(app_data_dir: &Path, database: &Path) -> Result<()> {
    if !db::chart_rematch_pending(app_data_dir) {
        return Ok(());
    }
    let mut conn = open_database(database)?;
    // A removal that commits while this runs rewrites the marker; run again for it.
    for _ in 0..3 {
        if !db::run_deferred_chart_rematch(app_data_dir, &mut conn)? {
            break;
        }
    }
    Ok(())
}

fn chart_rematch_running(app_data_dir: &Path) -> bool {
    matches!(
        db::MaintenanceLock::try_acquire(app_data_dir, db::CHART_REMATCH_LOCK),
        Ok(None)
    )
}

pub(crate) fn run_from_process_args() -> bool {
    let args = std::env::args_os().collect::<Vec<_>>();
    if args.get(1).and_then(|value| value.to_str()) == Some(MAINTENANCE_FLAG) {
        if let Err(error) = run_deferred_maintenance() {
            eprintln!("Deferred smart playlist refresh failed: {error:#}");
        }
        return true;
    }
    if args.get(1).and_then(|value| value.to_str()) != Some("--aurora-bridge") {
        return false;
    }
    let Some(response_path) = args.get(3).map(PathBuf::from) else {
        eprintln!(
            "Aurora bridge usage: music-library.exe --aurora-bridge <request.json> <response.json>"
        );
        return true;
    };
    let response = match args.get(2).map(PathBuf::from) {
        Some(request_path) if args.len() == 4 => match handle_request_file(&request_path) {
            Ok(result) => json!({
                "protocolVersion": PROTOCOL_VERSION,
                "ok": true,
                "result": result,
            }),
            Err(error) => json!({
                "protocolVersion": PROTOCOL_VERSION,
                "ok": false,
                "error": {
                    "code": bridge_error_code(&error),
                    "message": format!("{error:#}"),
                },
            }),
        },
        _ => json!({
            "protocolVersion": PROTOCOL_VERSION,
            "ok": false,
            "error": {
                "code": "invalidArguments",
                "message": "Usage: music-library.exe --aurora-bridge <request.json> <response.json>",
            },
        }),
    };
    if let Err(error) = atomic_write_json(&response_path, &response) {
        eprintln!("Could not write Aurora bridge response: {error:#}");
    }
    true
}

fn handle_request_file(request_path: &Path) -> Result<Value> {
    let bytes = fs::read(request_path)
        .with_context(|| format!("Could not read bridge request {}", request_path.display()))?;
    let request: BridgeRequest = serde_json::from_slice(&bytes)
        .with_context(|| format!("Could not parse bridge request {}", request_path.display()))?;
    if request.protocol_version != PROTOCOL_VERSION {
        bail!(
            "Unsupported Aurora bridge protocol version {}; expected {}",
            request.protocol_version,
            PROTOCOL_VERSION
        );
    }
    let app_data_dir = bridge_app_data_dir()?;
    let catalog_pool = db::pool_for_path(&app_data_dir.join("music-library.sqlite3"))?;
    let mut progress = BridgeProgressReporter::new(request_path, &request.operation);
    let result = match request.operation.as_str() {
        "capabilities" => capabilities(),
        "hiddenFavorites" => {
            let input = serde_json::from_value(request.payload)
                .context("Invalid Hidden favorites request")?;
            serde_json::to_value(crate::hidden_favorites::operate_at(&app_data_dir, input)?)
                .map_err(Into::into)
        }
        "sonicAtlas" => {
            let input = serde_json::from_value(request.payload).context("Invalid sonic atlas request")?;
            serde_json::to_value(crate::hidden_favorites::atlas::operate_at(&app_data_dir, input)?).map_err(Into::into)
        }
        "ratingMissions" => {
            let input = serde_json::from_value(request.payload)
                .context("Invalid rating mission request")?;
            serde_json::to_value(crate::hidden_favorites::missions::operate_at(
                &app_data_dir,
                input,
            )?)
            .map_err(Into::into)
        }
        "sonicAnalyze" => {
            let key = request
                .payload
                .get("trackKey")
                .and_then(Value::as_str)
                .context("sonicAnalyze requires trackKey")?;
            crate::sonic::analyze_headless(&app_data_dir, key)
        }
        "playlistSaveSmart" | "playlistRefresh" | "playlistSaveSelection" | "playlistAuthor" => {
            let _bridge_lock = BridgeProcessLock::acquire(&app_data_dir)?;
            db::playlist_bridge_at(&app_data_dir, &request.operation, request.payload)
        }
        "sonicSaveJourney" => {
            let _bridge_lock = BridgeProcessLock::acquire(&app_data_dir)?;
            let input = serde_json::from_value(request.payload)
                .context("Invalid sonic journey playlist")?;
            serde_json::to_value(crate::sonic::save_journey_at(&app_data_dir, input)?)
                .map_err(Into::into)
        }
        "recordPlays" => crate::listening::record_bridge_plays_at(&app_data_dir, request.payload),
        "previewBatch" => {
            let _bridge_lock = BridgeProcessLock::acquire(&app_data_dir)?;
            let payload: PreviewBatchRequest = serde_json::from_value(request.payload)
                .context("previewBatch payload must contain sourcePath and category")?;
            preview_batch(&app_data_dir, payload, &mut progress)
        }
        "previewSelection" => {
            let _bridge_lock = BridgeProcessLock::acquire(&app_data_dir)?;
            let payload: PreviewSelectionRequest = serde_json::from_value(request.payload)
                .context("previewSelection payload must contain targets")?;
            preview_selection(&app_data_dir, payload, &mut progress)
        }
        "previewRemoveAlbum" => {
            let _bridge_lock = BridgeProcessLock::acquire(&app_data_dir)?;
            let payload: PreviewMoveToInboxRequest = serde_json::from_value(request.payload)
                .context("previewRemoveAlbum payload must contain albumId and inboxPath")?;
            preview_album_removal(&app_data_dir, payload, true)
        }
        "previewMoveToInbox" => {
            let _bridge_lock = BridgeProcessLock::acquire(&app_data_dir)?;
            let payload: PreviewMoveToInboxRequest = serde_json::from_value(request.payload)
                .context("previewMoveToInbox payload must contain albumId and inboxPath")?;
            preview_move_to_inbox(&app_data_dir, payload)
        }
        "applyBatch" => {
            let _bridge_lock = BridgeProcessLock::acquire(&app_data_dir)?;
            let payload: ApplyBatchRequest = serde_json::from_value(request.payload)
                .context("applyBatch payload must contain planId and sessionId")?;
            apply_batch(&app_data_dir, payload, &mut progress)
        }
        "repairBatch" => {
            let _bridge_lock = BridgeProcessLock::acquire(&app_data_dir)?;
            let payload: ApplyBatchRequest = serde_json::from_value(request.payload)
                .context("repairBatch payload must contain planId and sessionId")?;
            repair_committed_batch(&app_data_dir, payload, &mut progress)
        }
        "relocateAlbum" => {
            let _bridge_lock = BridgeProcessLock::acquire(&app_data_dir)?;
            let payload: album_relocation::RelocateAlbumRequest =
                serde_json::from_value(request.payload)
                    .context("relocateAlbum payload must contain albumId and folderName")?;
            album_relocation::relocate_album(&app_data_dir, payload)
        }
        "syncExistingFolders" => {
            let _bridge_lock = BridgeProcessLock::acquire(&app_data_dir)?;
            // A folder sync must never read an album whose rename was interrupted.
            let recovery_conn = open_database(&app_data_dir.join("music-library.sqlite3"))?;
            album_relocation::recover_interrupted_relocations(&app_data_dir, &recovery_conn)?;
            drop(recovery_conn);
            let payload: SyncExistingFoldersRequest = serde_json::from_value(request.payload)
                .context("syncExistingFolders payload must contain folderPaths")?;
            sync_existing_folders(&app_data_dir, payload)
        }
        operation => bail!("Unknown Aurora bridge operation {operation:?}"),
    };
    if let Err(error) = catalog_pool.shutdown() {
        eprintln!("Could not optimize/checkpoint the bridge catalog: {error:#}");
    }
    // After the catalog is checkpointed, hand the deferred smart playlist refresh to a
    // detached helper so this process can finish and Aurora can continue.
    // A pending chart re-match whose helper did not finish is restarted by the next
    // successful operation.
    if result.is_ok()
        && (matches!(request.operation.as_str(), "applyBatch" | "repairBatch")
            || db::chart_rematch_pending(&app_data_dir))
    {
        start_deferred_maintenance(&app_data_dir);
    }
    result
}

struct BridgeProcessLock {
    _file: File,
    #[cfg(not(windows))]
    path: PathBuf,
}

impl BridgeProcessLock {
    /// Waits while the background chart re-match holds the lock, and otherwise fails at
    /// once as before, because then another Aurora operation is running.
    fn acquire(app_data_dir: &Path) -> Result<Self> {
        let started = std::time::Instant::now();
        loop {
            match Self::try_acquire(app_data_dir) {
                Ok(lock) => return Ok(lock),
                Err(_)
                    if started.elapsed() < CHART_REMATCH_WAIT
                        && chart_rematch_running(app_data_dir) =>
                {
                    std::thread::sleep(Duration::from_millis(250));
                }
                Err(error) => return Err(error),
            }
        }
    }

    fn try_acquire(app_data_dir: &Path) -> Result<Self> {
        let bridge_dir = app_data_dir.join(BRIDGE_DIRECTORY);
        fs::create_dir_all(&bridge_dir)?;
        let path = bridge_dir.join("workflow.lock");
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let file = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .share_mode(0)
                .open(&path)
                .with_context(|| "Another Aurora album intake is already running")?;
            Ok(Self { _file: file })
        }
        #[cfg(not(windows))]
        {
            let file = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create_new(true)
                .open(&path)
                .with_context(|| "Another Aurora album intake is already running")?;
            Ok(Self { _file: file, path })
        }
    }
}

#[cfg(not(windows))]
impl Drop for BridgeProcessLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn capabilities() -> Result<Value> {
    let categories = category_definitions()?
        .into_iter()
        .map(|category| CategoryCapability {
            id: category.id.to_owned(),
            label: category.label.to_owned(),
            destination_root: display_path(&category.root),
            available: category.root.is_dir(),
        })
        .collect::<Vec<_>>();
    Ok(json!({
        "bridgeVersion": PROTOCOL_VERSION,
        "categories": categories,
        "supports": {
            "selectedAlbumBatch": true,
            "singleAlbum": true,
            "batchFolders": true,
            "crossVolumeCopy": true,
            "previewRequired": true,
            "syncExistingFolders": true,
            "replaceExistingAlbums": true,
            "moveAlbumsToInbox": true,
            "targetedExistingFileSync": true,
            "defaultPopmRatingFallback": true,
            "serviceExistingFolderSync": true,
            "boundedExistingFolderSync": true,
            "verifiedTrackDeletionSync": true,
            "sonicJourneyPlaylists": true,
            "timedSonicJourneysV1": true,
            "hiddenFavoritesV1": true,
            "ratingMissionsV1": true,
            "sonicAtlasV1": true,
            "smartPlaylistAuthoring": true,
            "sonicSmartPlaylistsV1": true,
            "playlistAuthoring": true,
            "recordPlays": true,
            "relocateAlbumFolders": true,
            "reviewedAlbumSync": true,
        },
    }))
}

fn preview_batch(
    app_data_dir: &Path,
    request: PreviewBatchRequest,
    progress: &mut BridgeProgressReporter,
) -> Result<Value> {
    preview_selection(
        app_data_dir,
        PreviewSelectionRequest {
            targets: vec![SelectionTarget {
                source_path: request.source_path,
                category: request.category,
                album_only: false,
            }],
        },
        progress,
    )
}

fn resolve_selection_inputs(
    targets: &[SelectionTarget],
) -> Result<(
    PathBuf,
    Vec<BatchAlbumInput>,
    std::collections::BTreeMap<String, String>,
)> {
    if targets.is_empty() || targets.len() > 1000 {
        bail!("Choose between 1 and 1000 album or parent folders");
    }
    let mut inputs: Vec<BatchAlbumInput> = Vec::new();
    let mut roots = std::collections::BTreeMap::new();
    let mut first_source = None;
    for target in targets {
        let category = category_definition(&target.category)?;
        let root = canonical_destination_root(&category)?;
        if target.source_path.trim().is_empty() || !Path::new(&target.source_path).is_absolute() {
            bail!("Choose an absolute album or parent folder path");
        }
        let source = Path::new(&target.source_path).canonicalize()?;
        let albums = folder_sync::discover_batch_album_sources(&source)?;
        if target.album_only
            && (albums.len() != 1 || normalized_path(&albums[0]) != normalized_path(&source))
        {
            bail!("The selected album includes nested album folders; select only complete individual albums");
        }
        for input in resolve_destination_mappings(&source, &root, albums)? {
            if inputs.iter().any(|prior| {
                paths_overlap(&prior.source, &input.source)
                    || normalized_path(&prior.destination) == normalized_path(&input.destination)
            }) {
                bail!("The selected batch contains overlapping sources or duplicate destination folders");
            }
            inputs.push(input);
        }
        first_source.get_or_insert(source);
        roots.insert(category.id.to_owned(), display_path(&root));
    }
    for input in &inputs {
        if roots
            .values()
            .any(|root| paths_overlap(&input.source, Path::new(root)))
        {
            bail!("Selected source folders must be outside every batch destination root");
        }
    }
    Ok((first_source.expect("nonempty targets"), inputs, roots))
}

fn preview_selection(
    app_data_dir: &Path,
    request: PreviewSelectionRequest,
    progress: &mut BridgeProgressReporter,
) -> Result<Value> {
    // A preview does not publish the new intake. Drop the failed connection and
    // rebuild from current catalog state; never replay an apply/transfer here.
    retry_preview_database_busy(4, |attempt| {
        if attempt > 0 {
            progress.report(
                "waiting",
                "Waiting for another library update to finish, then rebuilding the preview.",
                0,
            );
            std::thread::sleep(Duration::from_millis(250));
        }
        preview_selection_once(app_data_dir, &request, progress)
    })
}

fn database_is_busy(error: &anyhow::Error) -> bool {
    matches!(error.downcast_ref::<rusqlite::Error>(),
        Some(rusqlite::Error::SqliteFailure(failure, _))
            if matches!(failure.code, rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked))
}

fn retry_preview_database_busy<T>(
    attempts: usize,
    mut prepare: impl FnMut(usize) -> Result<T>,
) -> Result<T> {
    for attempt in 0..attempts {
        match prepare(attempt) {
            Err(error) if database_is_busy(&error) => {
                if attempt + 1 == attempts {
                    return Err(error.context("Music Library's database is still busy after waiting for another update. Let the current import or sync finish, then preview again"));
                }
            }
            result => return result,
        }
    }
    unreachable!("preview retries require at least one attempt")
}

fn preview_selection_once(
    app_data_dir: &Path,
    request: &PreviewSelectionRequest,
    progress: &mut BridgeProgressReporter,
) -> Result<Value> {
    progress.report(
        "scanning",
        "Finding selected albums and checking their destinations.",
        0,
    );
    let (source, inputs, destination_roots) = resolve_selection_inputs(&request.targets)?;
    let category = category_definition(&request.targets[0].category)?;
    let destination_root = canonical_destination_root(&category)?;
    let database_path = app_data_dir.join("music-library.sqlite3");
    let mut conn = open_database(&database_path)?;
    cleanup_abandoned_bridge_plans(&conn, app_data_dir)
        .context("Could not clean up previous Aurora previews")?;
    progress.total_albums = inputs.len();
    progress.report(
        "analyzing",
        "Reading tags and building the reviewable catalog change.",
        0,
    );
    let plan_id = new_plan_id(&source, category.id);
    let plan_directory = plan_directory(app_data_dir, &plan_id)?;
    fs::create_dir_all(&plan_directory).with_context(|| {
        format!(
            "Could not create Aurora bridge plan directory {}",
            plan_directory.display()
        )
    })?;
    let snapshot_path = app_data_dir
        .join("album-folder-imports")
        .join(format!("album-folder-batch-{plan_id}.tsv"));
    // A pure addition leaves every existing row unchanged, so the preview stages only the
    // new albums. Replacements and removals still compare the complete library.
    let additions_only = inputs
        .iter()
        .all(|input| input.action == BatchAlbumAction::Add);
    let snapshot = match folder_sync::build_batch_snapshot_scoped(
        &conn,
        &source,
        &inputs,
        &snapshot_path,
        &std::sync::atomic::AtomicBool::new(false),
        &mut |_, _, _| {},
        additions_only,
    ) {
        Ok(snapshot) => snapshot,
        Err(error) => {
            remove_snapshot_artifacts(&snapshot_path);
            let _ = fs::remove_dir_all(&plan_directory);
            return Err(error);
        }
    };
    let preview = match importer::prepare_bridge_import_preview(&mut conn, &snapshot_path) {
        Ok(preview) => preview,
        Err(error) => {
            folder_sync::cleanup_generated_snapshot(snapshot_path.to_string_lossy().as_ref());
            let _ = fs::remove_dir_all(&plan_directory);
            return Err(error.context("Could not stage the Aurora intake preview"));
        }
    };
    progress.report(
        "fingerprinting",
        "Fingerprinting album files for safe transfer verification.",
        0,
    );
    let added_album_count = snapshot
        .albums
        .iter()
        .filter(|album| album.action == BatchAlbumAction::Add)
        .count() as i64;
    let replacement_ids = snapshot
        .albums
        .iter()
        .filter(|album| album.action == BatchAlbumAction::Replace)
        .map(|album| album.album_unique_id.as_str())
        .collect::<Vec<_>>();
    let expected_track_delta = snapshot
        .albums
        .iter()
        .map(|album| album.track_count as i64 - album.existing_track_count as i64)
        .sum::<i64>();
    // Replacing files can leave the album summary unchanged, including when only
    // track titles change. Compare the planned identities with the same album
    // comparison used by the importer; unrelated album changes must still fail.
    let expected_changed_albums = importer::bridge_replacement_changed_album_count(
        &conn,
        preview.session_id,
        &replacement_ids,
    );
    let delta_matches_plan = expected_changed_albums.as_ref().is_ok_and(|expected| {
        preview.added_tracks - preview.removed_tracks == expected_track_delta
            && preview.added_albums == added_album_count
            && preview.changed_albums == *expected
            && preview.removed_albums == 0
    });
    if !delta_matches_plan {
        let _ = importer::discard_bridge_import_preview(&conn, preview.session_id);
        folder_sync::cleanup_generated_snapshot(snapshot_path.to_string_lossy().as_ref());
        let _ = fs::remove_dir_all(&plan_directory);
        expected_changed_albums
            .context("Could not validate the prepared intake replacement plan")?;
        bail!(
            "The prepared intake delta did not match its add/replace plan: +{}/~{}/-{} tracks and +{}/~{}/-{} albums",
            preview.added_tracks,
            preview.changed_tracks,
            preview.removed_tracks,
            preview.added_albums,
            preview.changed_albums,
            preview.removed_albums
        );
    }

    let stored_albums = (|| -> Result<Vec<StoredAlbum>> {
        let mut albums = Vec::with_capacity(snapshot.albums.len());
        for (index, metadata) in snapshot.albums.iter().enumerate() {
            albums.push(StoredAlbum {
                source_path: metadata.source_path.clone(),
                destination_path: metadata.destination_path.clone(),
                artist: metadata.artist.clone(),
                album: metadata.album.clone(),
                year: metadata.year.clone(),
                track_count: metadata.track_count,
                inventory: inventory_folder(Path::new(&metadata.source_path))?,
                action: metadata.action,
                existing_track_count: metadata.existing_track_count,
                matched_track_count: metadata.matched_track_count,
                existing_rated_track_count: metadata.existing_rated_track_count,
                existing_loved_track_count: metadata.existing_loved_track_count,
                existing_inventory: (metadata.action == BatchAlbumAction::Replace)
                    .then(|| inventory_folder(Path::new(&metadata.destination_path)))
                    .transpose()?,
            });
            progress.report(
                "fingerprinting",
                format!("Verified {}", metadata.album),
                index + 1,
            );
        }
        Ok(albums)
    })();
    let stored_albums = match stored_albums {
        Ok(albums) => albums,
        Err(error) => {
            let _ = importer::discard_bridge_import_preview(&conn, preview.session_id);
            folder_sync::cleanup_generated_snapshot(snapshot_path.to_string_lossy().as_ref());
            let _ = fs::remove_dir_all(&plan_directory);
            return Err(error.context("Could not fingerprint the prepared album batch"));
        }
    };
    let plan = StoredPlan {
        format_version: PLAN_FORMAT_VERSION,
        removal_scope: None,
        plan_id: plan_id.clone(),
        session_id: preview.session_id,
        expected_changed_albums: Some(expected_changed_albums?),
        source_path: display_path(&source),
        category: if destination_roots.len() > 1 {
            "mixed".to_owned()
        } else {
            category.id.to_owned()
        },
        category_label: if destination_roots.len() > 1 {
            "Multiple music roots".to_owned()
        } else {
            category.label.to_owned()
        },
        destination_root: display_path(&destination_root),
        snapshot_path: display_path(&snapshot_path),
        destination_roots,
        operation: PlanOperation::Intake,
        albums: stored_albums,
    };
    if let Err(error) = atomic_write_json(&plan_directory.join("plan.json"), &plan) {
        let _ = importer::discard_bridge_import_preview(&conn, preview.session_id);
        folder_sync::cleanup_generated_snapshot(snapshot_path.to_string_lossy().as_ref());
        let _ = fs::remove_dir_all(&plan_directory);
        return Err(error.context("Could not persist the prepared Aurora intake plan"));
    }

    progress.report(
        "completed",
        "Preview ready. Review the destinations before moving anything.",
        plan.albums.len(),
    );

    Ok(json!({
        "planId": plan.plan_id,
        "sessionId": plan.session_id,
        "sourcePath": plan.source_path,
        "category": {
            "id": plan.category,
            "label": plan.category_label,
            "destinationRoot": plan.destination_root,
        },
        "albumCount": plan.albums.len(),
        "trackCount": snapshot.track_count,
        "delta": {
            "addedTracks": preview.added_tracks,
            "changedTracks": preview.changed_tracks,
            "removedTracks": preview.removed_tracks,
            "addedAlbums": preview.added_albums,
            "changedAlbums": preview.changed_albums,
            "removedAlbums": preview.removed_albums,
        },
        "albums": plan.albums.iter().map(|album| json!({
            "sourcePath": album.source_path,
            "destinationPath": album.destination_path,
            "artist": album.artist,
            "album": album.album,
            "year": album.year,
            "trackCount": album.track_count,
            "action": album.action,
            "existingTrackCount": album.existing_track_count,
            "matchedTrackCount": album.matched_track_count,
            "existingRatedTrackCount": album.existing_rated_track_count,
            "existingLovedTrackCount": album.existing_loved_track_count,
            "identicalTrackFiles": album.identical_track_files(),
        })).collect::<Vec<_>>(),
        "canApply": preview.status == "ready" && !preview.source_changed,
    }))
}

const REMOVED_ALBUMS_ROOT: &str = r"D:\MUSIC_NOT_ALBUMS";

fn validate_album_removal_paths(source: &Path, destination_root: &Path) -> Result<()> {
    if normalized_path(destination_root) != normalized_path(Path::new(REMOVED_ALBUMS_ROOT)) {
        bail!("The album removal destination changed after preview");
    }
    if paths_overlap(source, destination_root) {
        bail!("The source album and removal destination must not overlap");
    }
    Ok(())
}

fn preview_move_to_inbox(app_data_dir: &Path, request: PreviewMoveToInboxRequest) -> Result<Value> {
    preview_album_removal(app_data_dir, request, false)
}

fn preview_album_removal(
    app_data_dir: &Path,
    request: PreviewMoveToInboxRequest,
    remove_album: bool,
) -> Result<Value> {
    if request.album_id.trim().is_empty() || request.inbox_path.trim().is_empty() {
        bail!("Choose both a library album and the Aurora Inbox folder");
    }
    let database_path = app_data_dir.join("music-library.sqlite3");
    let mut conn = open_database(&database_path)?;
    cleanup_abandoned_bridge_plans(&conn, app_data_dir)?;
    let ResolvedAlbumFolder {
        folder: source,
        library_roots,
    } = resolve_catalog_album_folder(&conn, request.album_id.trim())?;
    let inbox = if remove_album {
        let root = PathBuf::from(REMOVED_ALBUMS_ROOT);
        validate_album_removal_paths(&source, &root)?;
        let existing = root
            .ancestors()
            .find(|path| path.exists())
            .ok_or_else(|| anyhow!("The removal destination drive is unavailable"))?;
        folder_sync::ensure_source_root_is_not_linked(existing)?;
        fs::create_dir_all(&root).context("Could not create removed albums folder")?;
        root
    } else {
        PathBuf::from(request.inbox_path.trim())
    };
    if !inbox.is_absolute() {
        bail!("The Aurora Inbox path must be absolute");
    }
    folder_sync::ensure_source_root_is_not_linked(&inbox)?;
    let inbox = inbox
        .canonicalize()
        .with_context(|| format!("Could not resolve Aurora Inbox {}", inbox.display()))?;
    if !fs::metadata(&inbox)?.is_dir() {
        bail!("The Aurora Inbox path is not a folder: {}", inbox.display());
    }
    if paths_overlap(&source, &inbox) {
        bail!("The source album and removal destination must not overlap");
    }
    if !remove_album && library_roots.iter().any(|root| paths_overlap(root, &inbox)) {
        bail!("The Aurora Inbox must be outside every Music Library destination");
    }
    let folder_name = source
        .file_name()
        .ok_or_else(|| anyhow!("The library album folder has no folder name"))?;
    let destination = inbox.join(folder_name);
    ensure_destination_available(&inbox, &destination)?;

    // Both moves remove exactly one album, so both use the album-sized plan. Staging and
    // comparing the complete catalog took minutes on a large library.
    preview_scoped_album_removal(
        &mut conn,
        app_data_dir,
        request.album_id.trim(),
        &source,
        &inbox,
        &destination,
        if remove_album {
            PlanOperation::RemoveAlbum
        } else {
            PlanOperation::MoveToInbox
        },
    )
}

fn preview_scoped_album_removal(
    conn: &mut Connection,
    app_data_dir: &Path,
    album_id: &str,
    source: &Path,
    root: &Path,
    destination: &Path,
    operation: PlanOperation,
) -> Result<Value> {
    let plan_id = new_plan_id(
        source,
        if operation == PlanOperation::RemoveAlbum {
            "remove-album"
        } else {
            "move-to-inbox"
        },
    );
    let directory = plan_directory(app_data_dir, &plan_id)?;
    fs::create_dir_all(&directory)?;
    let marker = directory.join("album-removal.json");
    let inventory = inventory_folder(source)?;
    let prepared = importer::prepare_album_removal(
        conn,
        album_id,
        &display_path(source),
        &display_path(destination),
        &marker,
    );
    let (session_id, scope) = match prepared {
        Ok(prepared) => prepared,
        Err(error) => {
            let _ = fs::remove_dir_all(&directory);
            return Err(error);
        }
    };
    let track_count = scope.track_ids.len();
    let album = StoredAlbum {
        source_path: scope.source_path.clone(),
        destination_path: scope.destination_path.clone(),
        artist: scope.artist.clone(),
        album: scope.album.clone(),
        year: scope.year.clone(),
        track_count,
        action: BatchAlbumAction::Remove,
        existing_track_count: track_count,
        matched_track_count: track_count,
        existing_rated_track_count: scope.rated_tracks as usize,
        existing_loved_track_count: scope.loved_tracks as usize,
        inventory,
        existing_inventory: None,
    };
    let plan = StoredPlan {
        format_version: PLAN_FORMAT_VERSION,
        plan_id,
        session_id,
        source_path: display_path(source),
        category: "inbox".to_owned(),
        expected_changed_albums: None,
        category_label: "Aurora Inbox".to_owned(),
        destination_root: display_path(root),
        snapshot_path: display_path(&marker),
        destination_roots: Default::default(),
        operation,
        removal_scope: Some(scope),
        albums: vec![album],
    };
    if let Err(error) = atomic_write_json(&directory.join("plan.json"), &plan) {
        let _ = importer::discard_bridge_import_preview(conn, session_id);
        let _ = fs::remove_dir_all(&directory);
        return Err(error);
    }
    let album = &plan.albums[0];
    Ok(json!({
        "planId": plan.plan_id, "sessionId": session_id, "sourcePath": plan.source_path,
        "category": { "id": plan.category, "label": plan.category_label, "destinationRoot": plan.destination_root },
        "albumCount": 1, "trackCount": track_count,
        "delta": { "addedTracks": 0, "changedTracks": 0, "removedTracks": track_count, "addedAlbums": 0, "changedAlbums": 0, "removedAlbums": 1 },
        "albums": [{
            "sourcePath": album.source_path, "destinationPath": album.destination_path,
            "artist": album.artist, "album": album.album, "year": album.year,
            "trackCount": track_count, "action": "remove", "existingTrackCount": track_count,
            "matchedTrackCount": track_count, "existingRatedTrackCount": album.existing_rated_track_count,
            "existingLovedTrackCount": album.existing_loved_track_count,
        }], "canApply": true,
    }))
}

/// A catalog album folder resolved for a move or removal.
struct ResolvedAlbumFolder {
    folder: PathBuf,
    library_roots: Vec<PathBuf>,
}

/// Catalog rows of the album whose MP3 is verifiably gone: the folder that held it is
/// still readable and the file itself does not exist. An unreadable or vanished folder
/// is not proof of deletion, so its rows stay and the exact-identity check refuses them.
fn missing_album_track_paths(conn: &Connection, album_id: &str) -> Result<Vec<String>> {
    let rows = conn
        .prepare(
            "SELECT COALESCE(file_path, ''), COALESCE(filename, '')
             FROM tracks WHERE album_id = ?1 ORDER BY file_path, filename",
        )?
        .query_map([album_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut missing = Vec::new();
    for (directory, filename) in rows {
        if directory.is_empty() || filename.is_empty() {
            continue;
        }
        let path = Path::new(&directory).join(&filename);
        if path.try_exists()? || fs::read_dir(&directory).is_err() {
            continue;
        }
        missing.push(display_path(&path));
    }
    Ok(missing)
}

fn resolve_catalog_album_folder(conn: &Connection, album_id: &str) -> Result<ResolvedAlbumFolder> {
    let file_paths = conn
        .prepare("SELECT DISTINCT file_path FROM tracks WHERE album_id = ?1 ORDER BY file_path")?
        .query_map([album_id], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if file_paths.is_empty() {
        bail!("The selected album is no longer present in Music Library");
    }
    let library_roots = canonical_available_library_roots_for_paths(&file_paths)?;
    let mut album_folder: Option<PathBuf> = None;
    for file_path in &file_paths {
        let directory = PathBuf::from(file_path);
        let root = library_roots
            .iter()
            .find(|root| path_is_strictly_within(&directory, root))
            .ok_or_else(|| {
                anyhow!("Catalog album {album_id} is outside every configured library root")
            })?;
        let candidate = catalog_album_top_level_folder(&directory, root).with_context(|| {
            format!("Could not resolve the catalog album folder for {file_path}")
        })?;
        if album_folder
            .as_ref()
            .is_some_and(|existing| normalized_path(existing) != normalized_path(&candidate))
        {
            bail!("Catalog album {album_id} spans more than one top-level album folder");
        }
        album_folder = Some(candidate);
    }
    let folder = album_folder.expect("nonempty catalog paths produce an album folder");
    // Tracks deleted from disk outside Music Library leave catalog rows behind. The
    // deletion-aware check verifies each one (inside this folder, an MP3, absent, with a
    // consistent catalog row), so the move still removes exactly this album.
    let missing = missing_album_track_paths(conn, album_id)?;
    let verified = importer::prepare_existing_album_deletion_sync(conn, &folder, &missing)?;
    if verified.album_id() != album_id {
        bail!("The selected catalog album does not exactly match its physical folder");
    }
    Ok(ResolvedAlbumFolder {
        folder,
        library_roots,
    })
}

fn catalog_album_top_level_folder(directory: &Path, root: &Path) -> Result<PathBuf> {
    if !directory.is_absolute() || !root.is_absolute() || !path_is_strictly_within(directory, root)
    {
        bail!("The catalog album directory must be strictly inside its library root");
    }
    // Containment above uses Windows-equivalent paths. Strip components from the same
    // display representation, rather than lexically stripping a verbatim canonical root
    // from an ordinary catalog path. Keep the original album folder spelling.
    let directory = PathBuf::from(display_path(directory));
    let display_root = PathBuf::from(display_path(root));
    let relative: PathBuf = directory
        .components()
        .skip(display_root.components().count())
        .collect();
    validate_relative_path(&relative)?;
    let first = relative
        .components()
        .next()
        .ok_or_else(|| anyhow!("The album folder is missing"))?;
    let candidate = root.join(first.as_os_str());
    ensure_direct_child(root, &candidate)?;
    Ok(candidate)
}

fn sync_existing_folders(
    app_data_dir: &Path,
    request: SyncExistingFoldersRequest,
) -> Result<Value> {
    if request.folder_paths.is_empty() {
        bail!("syncExistingFolders requires at least one album folder");
    }
    if request.folder_paths.len() > MAX_SYNC_FOLDERS {
        bail!("syncExistingFolders accepts at most {MAX_SYNC_FOLDERS} album folders per request");
    }

    if !request.deleted_file_paths.is_empty()
        && (request.folder_paths.len() != 1 || request.deleted_file_paths.len() > 100)
    {
        bail!("Verified deletion sync accepts one album and at most 100 deleted tracks");
    }
    if request.reviewed_album
        && (request.folder_paths.len() != 1 || !request.changed_file_paths.is_empty())
    {
        bail!("A reviewed album sync accepts exactly one album folder");
    }
    let database_path = app_data_dir.join("music-library.sqlite3");
    prune_deprecated_sync_backups(&database_path, 1)?;
    let mut conn = open_database(&database_path)?;
    cleanup_abandoned_bridge_sync_sessions(&conn, app_data_dir)?;

    let library_roots = configured_library_roots_for_paths(&request.folder_paths)?;
    let folders = canonicalize_sync_folder_paths(request.folder_paths, &library_roots)?;
    let changed_file_target =
        canonicalize_changed_file_target(request.changed_file_paths, &folders, &library_roots)?;
    let mut scopes = Vec::with_capacity(folders.len());
    let mut seen_album_ids = BTreeSet::new();
    let mut total_tracks = 0_usize;
    for (folder_index, folder) in folders.into_iter().enumerate() {
        let candidate = if request.reviewed_album {
            let candidate =
                importer::prepare_reviewed_album_sync(&conn, &folder, &request.deleted_file_paths)?;
            if !candidate.supports_album_sized_sync() {
                bail!(
                    "Music Library could not update {} on its own: the album would change its catalog identity (for example its Album Unique Id, or Album Artist, Album or Year on an album without one), or a track's audio length changed. The files keep their new tags; run a reviewed import in Music Library",
                    folder.display()
                );
            }
            candidate
        } else if !request.deleted_file_paths.is_empty() {
            importer::prepare_existing_album_deletion_sync(
                &conn,
                &folder,
                &request.deleted_file_paths,
            )?
        } else if let Some((target_folder_index, target_path)) = &changed_file_target {
            if *target_folder_index == folder_index {
                match importer::prepare_existing_file_fast_sync(&conn, &folder, target_path)? {
                    Some(candidate) => candidate,
                    None => importer::prepare_existing_album_fast_sync(&conn, &folder)?,
                }
            } else {
                importer::prepare_existing_album_fast_sync(&conn, &folder)?
            }
        } else {
            importer::prepare_existing_album_fast_sync(&conn, &folder)?
        };
        let scope = ExistingFolderScope {
            folder: candidate.folder().to_path_buf(),
            album_id: candidate.album_id().to_owned(),
            track_count: candidate.track_count(),
        };
        if !seen_album_ids.insert(scope.album_id.clone()) {
            bail!(
                "Two requested folders belong to the same catalog album {}",
                scope.album_id
            );
        }
        total_tracks = total_tracks.saturating_add(scope.track_count);
        if total_tracks > MAX_SYNC_TRACKS {
            bail!(
                "syncExistingFolders accepts at most {MAX_SYNC_TRACKS} cataloged MP3 tracks per request"
            );
        }
        scopes.push((scope, candidate));
    }

    let mut folders = Vec::with_capacity(scopes.len());
    for (scope, candidate) in scopes {
        let receipt = sync_existing_folder(&mut conn, &candidate)
            .with_context(|| format!("Could not sync {}", scope.folder.display()))?;
        folders.push(receipt);
    }

    let updated_folder_count = folders
        .iter()
        .filter(|folder| matches!(folder.status, SyncedFolderStatus::Updated))
        .count();
    let result = SyncExistingFoldersResult {
        synced_folder_count: folders.len(),
        updated_folder_count,
        changed_tracks: folders.iter().map(|folder| folder.changed_tracks).sum(),
        changed_albums: folders.iter().map(|folder| folder.changed_albums).sum(),
        import_run_ids: folders
            .iter()
            .filter_map(|folder| folder.import_run_id)
            .collect(),
        backup_paths: folders
            .iter()
            .filter_map(|folder| folder.backup_path.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
        folders,
    };
    serde_json::to_value(result).context("Could not encode syncExistingFolders result")
}

fn prune_deprecated_sync_backups(database_path: &Path, keep: usize) -> Result<usize> {
    let backup_directory = database_path
        .parent()
        .ok_or_else(|| anyhow!("Music Library database path has no parent directory"))?
        .join("backups");
    if !backup_directory.try_exists()? {
        return Ok(0);
    }
    let mut backups = fs::read_dir(&backup_directory)
        .with_context(|| {
            format!(
                "Could not inspect deprecated Aurora sync backups {}",
                backup_directory.display()
            )
        })?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry.file_type().is_ok_and(|file_type| file_type.is_file())
                && entry
                    .file_name()
                    .to_str()
                    .is_some_and(is_deprecated_sync_backup_name)
        })
        .collect::<Vec<_>>();
    backups.sort_by_key(|entry| {
        std::cmp::Reverse(
            entry
                .metadata()
                .and_then(|metadata| metadata.modified())
                .ok(),
        )
    });
    let stale = backups.into_iter().skip(keep).collect::<Vec<_>>();
    for entry in &stale {
        fs::remove_file(entry.path()).with_context(|| {
            format!(
                "Could not remove deprecated Aurora sync backup {}",
                entry.path().display()
            )
        })?;
    }
    Ok(stale.len())
}

fn is_deprecated_sync_backup_name(name: &str) -> bool {
    name.strip_prefix(DEPRECATED_SYNC_BACKUP_PREFIX)
        .and_then(|value| value.strip_suffix(DEPRECATED_SYNC_BACKUP_SUFFIX))
        .is_some_and(|token| {
            token.len() == 24 && token.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

fn configured_library_roots_for_paths(requested_paths: &[String]) -> Result<Vec<PathBuf>> {
    let categories = category_definitions()?;
    configured_library_roots_from_categories(requested_paths, &categories)
}

fn canonical_available_library_roots_for_paths(requested_paths: &[String]) -> Result<Vec<PathBuf>> {
    let requested_volumes = requested_paths
        .iter()
        .filter_map(|path| path_volume_key(Path::new(path.trim())))
        .collect::<BTreeSet<_>>();
    let mut roots = Vec::new();
    for category in category_definitions()? {
        if !requested_volumes.is_empty()
            && path_volume_key(&category.root)
                .is_some_and(|volume| !requested_volumes.contains(&volume))
        {
            continue;
        }
        if !category.root.try_exists().with_context(|| {
            format!(
                "Could not inspect the {} library root {}",
                category.label,
                category.root.display()
            )
        })? {
            continue;
        }
        if !fs::metadata(&category.root)?.is_dir() {
            bail!(
                "The {} library root is not a directory: {}",
                category.label,
                category.root.display()
            );
        }
        folder_sync::ensure_source_root_is_not_linked(&category.root)?;
        roots.push(category.root.canonicalize().with_context(|| {
            format!(
                "Could not resolve the {} library root {}",
                category.label,
                category.root.display()
            )
        })?);
    }
    if roots.is_empty() {
        bail!("No configured Music Library destination is currently available");
    }
    Ok(roots)
}

fn configured_library_roots_from_categories(
    requested_paths: &[String],
    categories: &[CategoryDefinition],
) -> Result<Vec<PathBuf>> {
    let requested_volumes = requested_paths
        .iter()
        .filter_map(|path| path_volume_key(Path::new(path.trim())))
        .collect::<BTreeSet<_>>();
    let mut roots = Vec::new();
    for category in categories {
        if !requested_volumes.is_empty()
            && path_volume_key(&category.root)
                .is_some_and(|volume| !requested_volumes.contains(&volume))
        {
            continue;
        }
        if !category.root.is_absolute()
            || category
                .root
                .components()
                .any(|component| matches!(component, Component::CurDir | Component::ParentDir))
        {
            bail!(
                "The {} library root must be an absolute canonical path: {}",
                category.label,
                category.root.display()
            );
        }
        roots.push(category.root.clone());
    }
    if roots.is_empty() {
        bail!("No configured Music Library destination matches the requested album folders");
    }
    Ok(roots)
}

fn path_volume_key(path: &Path) -> Option<String> {
    if !path.is_absolute() {
        return None;
    }

    #[cfg(windows)]
    {
        use std::path::Prefix;

        let Component::Prefix(prefix) = path.components().next()? else {
            return None;
        };
        return match prefix.kind() {
            Prefix::Disk(drive) | Prefix::VerbatimDisk(drive) => {
                Some(format!("drive:{}", char::from(drive).to_ascii_lowercase()))
            }
            Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => Some(format!(
                "unc:{}\\{}",
                server.to_string_lossy().to_lowercase(),
                share.to_string_lossy().to_lowercase()
            )),
            _ => None,
        };
    }

    #[cfg(not(windows))]
    path.components()
        .next()
        .map(|component| component.as_os_str().to_string_lossy().to_lowercase())
}

fn canonicalize_sync_folder_paths(
    folder_paths: Vec<String>,
    library_roots: &[PathBuf],
) -> Result<Vec<PathBuf>> {
    let mut folders: Vec<PathBuf> = Vec::with_capacity(folder_paths.len());
    let mut seen = BTreeSet::new();
    for raw_path in folder_paths {
        let raw_path = raw_path.trim();
        if raw_path.is_empty() {
            bail!("syncExistingFolders contains an empty album folder path");
        }
        let requested = PathBuf::from(raw_path);
        if !requested.is_absolute() {
            bail!(
                "syncExistingFolders requires absolute album folder paths: {}",
                requested.display()
            );
        }
        if requested
            .components()
            .any(|component| matches!(component, Component::CurDir | Component::ParentDir))
        {
            bail!(
                "syncExistingFolders requires canonical album folder paths without . or .. components: {}",
                requested.display()
            );
        }
        folder_sync::ensure_source_root_is_not_linked(&requested)?;
        let canonical = requested.canonicalize().with_context(|| {
            format!(
                "Could not resolve existing album folder {}",
                requested.display()
            )
        })?;
        if !fs::metadata(&canonical)?.is_dir() {
            bail!(
                "The requested existing album path is not a folder: {}",
                canonical.display()
            );
        }
        folder_sync::ensure_source_root_is_not_linked(&canonical)?;
        if normalized_path(&requested) != normalized_path(&canonical) {
            bail!(
                "Use the canonical Music Library album folder path instead of {}",
                requested.display()
            );
        }
        if !library_roots
            .iter()
            .any(|root| path_is_strictly_within(&canonical, root))
        {
            bail!(
                "The requested folder is outside every configured Music Library destination: {}",
                canonical.display()
            );
        }

        let key = normalized_path(&canonical);
        if !seen.insert(key) {
            continue;
        }
        if folders
            .iter()
            .any(|existing| paths_overlap(existing, &canonical))
        {
            bail!(
                "syncExistingFolders cannot contain nested or overlapping album folders: {}",
                canonical.display()
            );
        }
        folders.push(canonical);
    }
    if folders.is_empty() {
        bail!("syncExistingFolders contains no unique album folders");
    }
    Ok(folders)
}

fn canonicalize_changed_file_target(
    changed_file_paths: Vec<String>,
    folders: &[PathBuf],
    library_roots: &[PathBuf],
) -> Result<Option<(usize, PathBuf)>> {
    if changed_file_paths.is_empty() {
        return Ok(None);
    }
    if changed_file_paths.len() > MAX_SYNC_TRACKS {
        bail!("syncExistingFolders accepts at most {MAX_SYNC_TRACKS} changed file paths");
    }

    let mut targets = Vec::new();
    let mut seen = BTreeSet::new();
    let mut all_targets_available = true;
    for raw_path in changed_file_paths {
        let raw_path = raw_path.trim();
        if raw_path.is_empty() {
            all_targets_available = false;
            continue;
        }
        let requested = PathBuf::from(raw_path);
        if !requested.is_absolute() {
            bail!(
                "syncExistingFolders requires absolute changed MP3 paths: {}",
                requested.display()
            );
        }
        if requested
            .components()
            .any(|component| matches!(component, Component::CurDir | Component::ParentDir))
        {
            bail!(
                "syncExistingFolders requires canonical changed MP3 paths without . or .. components: {}",
                requested.display()
            );
        }
        if !requested
            .extension()
            .and_then(|value| value.to_str())
            .is_some_and(|value| value.eq_ignore_ascii_case("mp3"))
        {
            bail!(
                "syncExistingFolders changedFilePaths only accepts MP3 files: {}",
                requested.display()
            );
        }
        let containing_folders = folders
            .iter()
            .enumerate()
            .filter(|(_, folder)| path_is_strictly_within(&requested, folder))
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        if containing_folders.len() != 1
            || !library_roots
                .iter()
                .any(|root| path_is_strictly_within(&requested, root))
        {
            bail!(
                "The changed MP3 is outside the requested album folders or configured Music Library destinations: {}",
                requested.display()
            );
        }
        if !requested
            .try_exists()
            .with_context(|| format!("Could not inspect changed MP3 {}", requested.display()))?
        {
            all_targets_available = false;
            continue;
        }
        folder_sync::ensure_source_root_is_not_linked(&requested)?;
        let metadata = fs::symlink_metadata(&requested)
            .with_context(|| format!("Could not inspect changed MP3 {}", requested.display()))?;
        if !metadata.file_type().is_file() || metadata.file_type().is_symlink() {
            bail!(
                "The changed Aurora path is not a regular unlinked MP3 file: {}",
                requested.display()
            );
        }
        let canonical = requested
            .canonicalize()
            .with_context(|| format!("Could not resolve changed MP3 {}", requested.display()))?;
        folder_sync::ensure_source_root_is_not_linked(&canonical)?;
        if normalized_path(&requested) != normalized_path(&canonical) {
            bail!(
                "Use the canonical changed MP3 path instead of {}",
                requested.display()
            );
        }
        let folder_index = containing_folders[0];
        if !path_is_strictly_within(&canonical, &folders[folder_index])
            || !library_roots
                .iter()
                .any(|root| path_is_strictly_within(&canonical, root))
        {
            bail!(
                "The changed MP3 resolves outside its requested album folder or Music Library destination: {}",
                canonical.display()
            );
        }
        if seen.insert(normalized_path(&canonical)) {
            targets.push((folder_index, canonical));
        }
    }

    if all_targets_available && targets.len() == 1 {
        Ok(targets.into_iter().next())
    } else {
        Ok(None)
    }
}

// Automatic sync must stay album-sized. Broader reconciliation belongs to a reviewed import.
pub(crate) fn sync_existing_folder(
    conn: &mut Connection,
    candidate: &importer::ExistingAlbumSyncCandidate,
) -> Result<SyncedFolderReceipt> {
    let (status, changed_tracks, changed_albums, import_run_id) =
        match importer::apply_existing_album_fast_sync(conn, candidate)? {
            importer::ExistingAlbumFastSyncOutcome::Updated {
                import_run_id,
                changed_tracks,
                changed_albums,
            } => (
                SyncedFolderStatus::Updated,
                changed_tracks,
                changed_albums,
                Some(import_run_id),
            ),
            importer::ExistingAlbumFastSyncOutcome::Unchanged => {
                (SyncedFolderStatus::Unchanged, 0, 0, None)
            }
            importer::ExistingAlbumFastSyncOutcome::Fallback => {
                // Aurora matches this wording and shows the reason to the user.
                let reason = candidate
                    .blocked_reason()
                    .map(|reason| format!(" Reason: {reason}."))
                    .unwrap_or_default();
                bail!("Aurora background sync requires reviewed reconciliation: the selected album could not be safely updated with an album-sized metadata sync.{reason} The file edits are retained; review a Music Library import before retrying catalog sync");
            }
            importer::ExistingAlbumFastSyncOutcome::Interrupted => {
                bail!("Aurora background sync was interrupted: the album's MP3s or the Music Library catalog changed while it synchronized. The file edits are retained; retry the catalog sync");
            }
        };
    Ok(SyncedFolderReceipt {
        folder_path: display_path(candidate.folder()),
        status,
        changed_tracks,
        changed_albums,
        import_run_id,
        backup_path: None,
    })
}

fn cleanup_abandoned_bridge_sync_sessions(conn: &Connection, app_data_dir: &Path) -> Result<()> {
    let snapshot_directory = app_data_dir.join("album-folder-imports");
    let mut discarded_session = false;
    for (session_id, source_path) in importer::noncompleted_bridge_sessions(conn)? {
        if is_bridge_sync_snapshot_path(app_data_dir, Path::new(&source_path)) {
            importer::discard_bridge_import_preview(conn, session_id).with_context(|| {
                format!("Could not discard abandoned Aurora folder-sync session {session_id}")
            })?;
            discarded_session = true;
        }
    }
    if discarded_session {
        checkpoint_discarded_sync_stage(conn)?;
    }
    if !snapshot_directory.try_exists()? {
        return Ok(());
    }
    for entry in fs::read_dir(&snapshot_directory).with_context(|| {
        format!(
            "Could not inspect Aurora folder-sync snapshots {}",
            snapshot_directory.display()
        )
    })? {
        let entry = entry?;
        if entry.file_type()?.is_file()
            && entry
                .file_name()
                .to_str()
                .is_some_and(is_bridge_sync_artifact_name)
        {
            fs::remove_file(entry.path()).with_context(|| {
                format!(
                    "Could not remove abandoned Aurora folder-sync artifact {}",
                    entry.path().display()
                )
            })?;
        }
    }
    Ok(())
}

fn checkpoint_discarded_sync_stage(conn: &Connection) -> Result<()> {
    let (busy, _, _): (i64, i64, i64) = conn
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .context("Could not reclaim discarded Aurora folder-sync staging space")?;
    if busy != 0 {
        eprintln!(
            "Music Library could not immediately reclaim every discarded Aurora staging page because another catalog reader is active"
        );
    }
    Ok(())
}

fn is_bridge_sync_snapshot_path(app_data_dir: &Path, path: &Path) -> bool {
    path.parent().map(normalized_path)
        == Some(normalized_path(&app_data_dir.join("album-folder-imports")))
        && path
            .file_name()
            .and_then(|value| value.to_str())
            .is_some_and(|value| value.ends_with(".tsv") && is_bridge_sync_artifact_name(value))
}

fn is_bridge_sync_artifact_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix(SYNC_SNAPSHOT_PREFIX) else {
        return false;
    };
    let token = [".tsv", ".manifest.json", ".tsv.building"]
        .into_iter()
        .find_map(|suffix| rest.strip_suffix(suffix));
    token.is_some_and(|value| {
        value.len() == 24 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

fn path_is_strictly_within(path: &Path, root: &Path) -> bool {
    normalized_path(path).starts_with(&(normalized_path(root) + "\\"))
}

fn apply_batch(
    app_data_dir: &Path,
    request: ApplyBatchRequest,
    progress: &mut BridgeProgressReporter,
) -> Result<Value> {
    validate_plan_id(&request.plan_id)?;
    let plan_directory = plan_directory(app_data_dir, &request.plan_id)?;
    let plan_path = plan_directory.join("plan.json");
    let bytes = fs::read(&plan_path)
        .with_context(|| format!("Could not read Aurora intake plan {}", plan_path.display()))?;
    let plan: StoredPlan = serde_json::from_slice(&bytes)
        .with_context(|| format!("Could not parse Aurora intake plan {}", plan_path.display()))?;
    validate_stored_plan(&plan, &request)?;
    progress.configure_transfer(&plan);
    progress.report(
        "validating",
        "Confirming the reviewed albums and catalog are unchanged.",
        0,
    );
    let destination_root = match plan.operation {
        PlanOperation::Intake => {
            let roots = if plan.destination_roots.is_empty() {
                std::collections::BTreeMap::from([(
                    plan.category.clone(),
                    plan.destination_root.clone(),
                )])
            } else {
                plan.destination_roots.clone()
            };
            for (category, reviewed_root) in &roots {
                let current = canonical_destination_root(&category_definition(category)?)?;
                if normalized_path(&current) != normalized_path(Path::new(reviewed_root)) {
                    bail!("A category destination changed after preview. Prepare the batch again");
                }
            }
            let category = category_definition(roots.keys().next().expect("nonempty roots"))?;
            let root = canonical_destination_root(&category)?;
            if plan.destination_roots.is_empty()
                && normalized_path(&root) != normalized_path(Path::new(&plan.destination_root))
            {
                bail!("The category destination changed after preview. Prepare the batch again");
            }
            root
        }
        PlanOperation::MoveToInbox | PlanOperation::RemoveAlbum => {
            if plan.operation == PlanOperation::RemoveAlbum {
                if plan.albums.len() != 1 || plan.albums[0].action != BatchAlbumAction::Remove {
                    bail!("An album removal plan must remove exactly one album");
                }
                validate_album_removal_paths(
                    Path::new(&plan.albums[0].source_path),
                    Path::new(&plan.destination_root),
                )?;
            }
            let root = PathBuf::from(&plan.destination_root);
            folder_sync::ensure_source_root_is_not_linked(&root)?;
            root.canonicalize()
                .with_context(|| format!("Could not resolve Aurora Inbox {}", root.display()))?
        }
    };

    let database_path = app_data_dir.join("music-library.sqlite3");
    let mut conn = open_database(&database_path)?;
    let session_state = importer::bridge_session_state(&conn, request.session_id)?;
    let existing_journal = load_apply_journal(&plan_directory)?;
    validate_plan_session_binding(&plan, &session_state)?;
    if session_state.status == "completed" {
        let import_run_id = session_state
            .import_run_id
            .ok_or_else(|| anyhow!("Completed Aurora import session has no import run"))?;
        drop(conn);
        let warnings = complete_committed_intake(
            app_data_dir,
            &plan,
            &plan_directory,
            import_run_id,
            progress,
        );
        return Ok(with_cover_status(
            finish_committed_plan(
                &plan,
                &plan_directory,
                import_run_id,
                session_state.backup_path,
                warnings,
            ),
            &plan,
            &plan_directory,
        ));
    }

    let snapshot_path = PathBuf::from(&plan.snapshot_path);
    if let Some(scope) = &plan.removal_scope {
        importer::validate_album_removal(&conn, &snapshot_path, scope)?;
    } else if !snapshot_path.try_exists()?
        || !folder_sync::source_is_unchanged(&conn, &snapshot_path)?
    {
        bail!("The source albums or active catalog changed after preview. Prepare the batch again");
    }
    validate_source_inventories(&plan)?;
    let can_reuse_published = existing_journal.as_ref().is_some_and(|journal| {
        journal.plan_id == plan.plan_id && matches!(journal.phase.as_str(), "copying" | "published")
    });
    validate_apply_destinations(&destination_root, &plan, can_reuse_published)?;
    let journal_path = plan_directory.join("apply-journal.json");
    write_apply_journal(&journal_path, &plan.plan_id, "copying")?;

    progress.report(
        "transferring",
        "Copying albums into protected destination staging folders.",
        0,
    );
    let published = match stage_and_publish_with_progress(&plan, None, progress) {
        Ok(published) => published,
        Err(error) => {
            return Err(error);
        }
    };
    progress.report(
        "verifying",
        "Rechecking every source and published album before the catalog commit.",
        plan.albums.len(),
    );
    if let Err(error) = validate_source_inventories(&plan) {
        return Err(compensate_precommit(
            error.context(
                "A source album changed while Aurora was copying; sources were not deleted",
            ),
            &published,
            &destination_root,
            &journal_path,
        ));
    }
    if let Err(error) = validate_published_inventories(&published) {
        return Err(compensate_precommit(
            error,
            &published,
            &destination_root,
            &journal_path,
        ));
    }
    let intake_quality = match plan.operation {
        PlanOperation::Intake => inspect_published_mp3_quality(&published),
        PlanOperation::MoveToInbox | PlanOperation::RemoveAlbum => Ok(Vec::new()),
    };
    let intake_quality = match intake_quality {
        Ok(quality) => quality,
        Err(error) => {
            return Err(compensate_precommit(
                error,
                &published,
                &destination_root,
                &journal_path,
            ));
        }
    };
    // Persist inspected quality before the commit, so a crash or a lasting lock
    // can resume post-commit work without moving files or reimporting the batch.
    if plan.operation == PlanOperation::Intake {
        if let Err(error) = atomic_write_json(
            &plan_directory.join("postcommit-quality.json"),
            &intake_quality,
        ) {
            return Err(compensate_precommit(
                error,
                &published,
                &destination_root,
                &journal_path,
            ));
        }
    }
    if let Err(error) = write_apply_journal(&journal_path, &plan.plan_id, "published") {
        return Err(compensate_precommit(
            error,
            &published,
            &destination_root,
            &journal_path,
        ));
    }
    progress.report(
        "cataloging",
        "Creating one recovery backup and updating the entire batch atomically.",
        plan.albums.len(),
    );
    let import_result = if let Some(scope) = &plan.removal_scope {
        importer::apply_album_removal(
            &mut conn,
            &database_path,
            request.session_id,
            scope,
            &mut |stage, message| {
                progress.report(stage, message, plan.albums.len());
            },
        )
    } else {
        importer::apply_published_bridge_import_preview(
            &mut conn,
            &database_path,
            request.session_id,
            &mut |stage, message| {
                progress.report(stage, message, plan.albums.len());
            },
        )
    };
    let import_summary = match import_result {
        Ok(summary) => summary,
        Err(error) => {
            match importer::bridge_session_state(&conn, request.session_id) {
                Ok(state) if state.status == "completed" => {
                    let import_run_id = state.import_run_id.ok_or_else(|| {
                        anyhow!("Completed Aurora import session has no import run")
                    })?;
                    let mut warnings = vec![format!(
                        "The catalog commit completed, but post-commit reporting returned an error: {error:#}"
                    )];
                    drop(conn);
                    warnings.extend(complete_committed_intake(
                        app_data_dir,
                        &plan,
                        &plan_directory,
                        import_run_id,
                        progress,
                    ));
                    return Ok(with_cover_status(
                        finish_committed_plan(
                            &plan,
                            &plan_directory,
                            import_run_id,
                            state.backup_path,
                            warnings,
                        ),
                        &plan,
                        &plan_directory,
                    ));
                }
                Ok(_) => {}
                Err(state_error) => {
                    return Err(error.context(format!(
                        "Could not verify the catalog commit outcome; published destinations and sources were retained for retry: {state_error:#}"
                    )));
                }
            }
            return Err(compensate_precommit(
                error.context("The catalog apply failed; sources remain"),
                &published,
                &destination_root,
                &journal_path,
            ));
        }
    };
    drop(conn);
    let mut postcommit_warnings = complete_committed_intake(
        app_data_dir,
        &plan,
        &plan_directory,
        import_summary.import_run_id,
        progress,
    );
    if let Err(error) = write_apply_journal(&journal_path, &plan.plan_id, "committed") {
        postcommit_warnings.push(format!(
            "The catalog committed, but Aurora could not update its recovery journal: {error:#}"
        ));
    }
    progress.report(
        "finalizing",
        "Verifying the committed destinations before removing original source folders.",
        plan.albums.len(),
    );
    let result = finish_committed_plan(
        &plan,
        &plan_directory,
        import_summary.import_run_id,
        import_summary.backup_path,
        postcommit_warnings,
    );
    progress.report(
        "completed",
        "Albums moved, verified, and cataloged.",
        plan.albums.len(),
    );
    Ok(with_cover_status(result, &plan, &plan_directory))
}

fn retry_postcommit_database_busy<T>(mut work: impl FnMut(usize) -> Result<T>) -> Result<T> {
    for attempt in 0..4 {
        match work(attempt) {
            Err(error) if database_is_busy(&error) && attempt < 3 => {}
            result => return result,
        }
    }
    unreachable!()
}

fn load_postcommit_state(directory: &Path) -> Result<PostcommitState> {
    let path = directory.join("postcommit.json");
    if !path.try_exists()? {
        return Ok(PostcommitState::default());
    }
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

/// The first committed album whose files no longer match the reviewed import.
fn changed_committed_album(plan: &StoredPlan) -> Result<Option<PathBuf>> {
    for album in &plan.albums {
        let destination = PathBuf::from(&album.destination_path);
        if inventory_without_owner_marker(&destination)? != album.inventory {
            return Ok(Some(destination));
        }
    }
    Ok(None)
}

fn committed_quality(
    plan: &StoredPlan,
    directory: &Path,
) -> Result<Vec<music_doctor::IntakeTrackQuality>> {
    let mut published = Vec::new();
    for (index, album) in plan.albums.iter().enumerate() {
        let destination = PathBuf::from(&album.destination_path);
        published.push(PublishedAlbum {
            root: plan_album_root(plan, &destination)?,
            destination,
            inventory: album.inventory.clone(),
            plan_id: plan.plan_id.clone(),
            index,
            action: album.action,
            recovery: None,
            existing_inventory: None,
        });
    }
    let path = directory.join("postcommit-quality.json");
    if path.try_exists()? {
        return Ok(serde_json::from_slice(&fs::read(path)?)?);
    }
    let quality = inspect_published_mp3_quality(&published)?;
    atomic_write_json(&path, &quality)?;
    Ok(quality)
}

fn complete_committed_intake(
    app_data_dir: &Path,
    plan: &StoredPlan,
    directory: &Path,
    import_run_id: i64,
    progress: &mut BridgeProgressReporter,
) -> Vec<String> {
    if plan.operation != PlanOperation::Intake {
        return Vec::new();
    }
    let mut warnings = Vec::new();
    let result = (|| -> Result<()> {
        let mut state = load_postcommit_state(directory)?;
        if state.finished() {
            return Ok(());
        }
        // Do not attach old quality/art to a later replacement or changed release. A
        // changed album never changes back, so stop retrying instead of re-reading it
        // during every later preview.
        if let Some(changed) = changed_committed_album(plan)? {
            state.abandoned = Some(format!(
                "The committed album changed before post-import recovery: {}",
                changed.display()
            ));
            atomic_write_json(&directory.join("postcommit.json"), &state)?;
            bail!(
                "The committed album changed before post-import recovery, so it will not be retried: {}",
                changed.display()
            );
        }
        let database = app_data_dir.join("music-library.sqlite3");
        if !state.quality_cached {
            let quality = committed_quality(plan, directory)?;
            let cached = retry_postcommit_database_busy(|attempt| {
                if attempt > 0 { progress.report("waiting", "Waiting to save imported audio quality; the album move is already committed.", plan.albums.len()); }
                let conn = open_database(&database)?;
                music_doctor::cache_aurora_intake_quality(&conn, &quality)
            }).context("Audio-quality caching is pending");
            match cached {
                Ok(()) => {
                    state.quality_cached = true;
                    atomic_write_json(&directory.join("postcommit.json"), &state)?;
                }
                Err(error) => warnings.push(format!("The albums were cataloged, but audio-quality recovery remains pending and will retry during the next intake preview: {error:#}")),
            }
        }
        if !state.covers_archived {
            progress.report(
                "artwork",
                "Archiving and indexing covers for every imported album.",
                plan.albums.len(),
            );
            let (imported, missing) = retry_postcommit_database_busy(|attempt| {
                if attempt > 0 {
                    progress.report(
                        "waiting",
                        "Waiting to archive imported covers; the album move is already committed.",
                        plan.albums.len(),
                    );
                }
                let mut conn = open_database(&database)?;
                let settings = db::settings_for_connection(&conn)?;
                covers::import_added_album_covers_for_bridge(
                    &mut conn,
                    app_data_dir,
                    &settings.cover_source_path,
                    import_run_id,
                )
            })
            .context("Cover archiving is pending")?;
            if imported + missing != plan.albums.len() as u64 {
                bail!("Cover import did not account for every reviewed album; cover recovery remains pending");
            }
            // An album with no embedded or archived cover stays without one until a cover
            // is added, so retrying during every preview cannot help. Report it once.
            state.covers_archived = true;
            atomic_write_json(&directory.join("postcommit.json"), &state)?;
            if missing > 0 {
                warnings.push(format!(
                    "{missing} imported albums have no cover in their files or the cover archive. Add one with Music Library's cover tools."
                ));
            }
        }
        Ok(())
    })();
    if let Err(error) = result {
        warnings.push(format!("The albums were cataloged, but post-import recovery is pending and will retry during the next intake preview: {error:#}"));
    }
    warnings
}

fn with_cover_status(mut result: Value, plan: &StoredPlan, directory: &Path) -> Value {
    result["coverImportStatus"] = json!(if plan.operation != PlanOperation::Intake {
        "notApplicable"
    } else if load_postcommit_state(directory).is_ok_and(|state| state.covers_archived) {
        "completed"
    } else {
        "pending"
    });
    result
}

fn repair_committed_batch(
    app_data_dir: &Path,
    request: ApplyBatchRequest,
    progress: &mut BridgeProgressReporter,
) -> Result<Value> {
    validate_plan_id(&request.plan_id)?;
    let directory = plan_directory(app_data_dir, &request.plan_id)?;
    let plan: StoredPlan = serde_json::from_slice(&fs::read(directory.join("plan.json"))?)?;
    validate_stored_plan(&plan, &request)?;
    let conn = open_database(&app_data_dir.join("music-library.sqlite3"))?;
    let state = importer::bridge_session_state(&conn, request.session_id)?;
    validate_plan_session_binding(&plan, &state)?;
    if state.status != "completed" {
        bail!("Only a committed batch can have its post-import work repaired");
    }
    let import_run_id = state
        .import_run_id
        .ok_or_else(|| anyhow!("Completed batch has no import run"))?;
    drop(conn);
    let warnings =
        complete_committed_intake(app_data_dir, &plan, &directory, import_run_id, progress);
    Ok(with_cover_status(
        json!({"planId":plan.plan_id,"importRunId":import_run_id,"warnings":warnings}),
        &plan,
        &directory,
    ))
}

fn inspect_published_mp3_quality(
    published: &[PublishedAlbum],
) -> Result<Vec<music_doctor::IntakeTrackQuality>> {
    let checked_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(u64::MAX as u128) as u64;
    let checked_at_ns = checked_at_ms.saturating_mul(1_000_000).min(i64::MAX as u64) as i64;
    let updated_at = chrono::Utc::now().to_rfc3339();
    let mut quality = Vec::new();

    for album in published {
        let destination_root = album.root.as_path();
        for file in &album.inventory.files {
            let relative = Path::new(&file.relative_path);
            if !relative
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case("mp3"))
            {
                continue;
            }
            let path = album.destination.join(relative);
            let metadata = fs::metadata(&path).with_context(|| {
                format!(
                    "Could not inspect incoming MP3 metadata: {}",
                    path.display()
                )
            })?;
            if metadata.len() == 0 {
                bail!("The incoming MP3 is empty: {}", path.display());
            }
            let result =
                soundcheck::inspect_file(&path, false, checked_at_ms).ok_or_else(|| {
                    anyhow!("The incoming MP3 was not recognized: {}", path.display())
                })?;
            if matches!(
                result.status,
                SoundcheckStatus::Failed | SoundcheckStatus::Unsupported
            ) {
                bail!(
                    "The incoming MP3 could not be read: {} ({})",
                    path.display(),
                    result.issues.join("; ")
                );
            }
            let modified_ns = metadata
                .modified()
                .ok()
                .and_then(|value| value.duration_since(UNIX_EPOCH).ok())
                .map(|value| value.as_nanos().min(i64::MAX as u128) as i64)
                .unwrap_or_default();
            let root_relative =
                published_track_root_relative_path(destination_root, &album.destination, relative)?;
            quality.push(music_doctor::IntakeTrackQuality {
                path,
                source_path: destination_root.to_path_buf(),
                relative_path: root_relative,
                extension: "mp3".to_string(),
                format: result
                    .container
                    .or(result.codec)
                    .unwrap_or_else(|| "MP3".to_string()),
                size_bytes: metadata.len().min(i64::MAX as u64) as i64,
                modified_ns,
                bitrate_kbps: result.bitrate_kbps.map(i64::from),
                duration_ms: result
                    .duration_seconds
                    .map(|seconds| (seconds * 1_000.0).round().min(i64::MAX as f64) as i64),
                properties_checked_ns: checked_at_ns,
                scan_error: (!result.issues.is_empty()).then(|| result.issues.join("; ")),
                updated_at: updated_at.clone(),
            });
        }
    }
    Ok(quality)
}

fn published_track_root_relative_path(
    destination_root: &Path,
    album_destination: &Path,
    track_relative: &Path,
) -> Result<PathBuf> {
    ensure_direct_child(destination_root, album_destination)?;
    validate_relative_path(track_relative)?;
    let album_name = album_destination.file_name().ok_or_else(|| {
        anyhow!(
            "The published album has no destination folder name: {}",
            album_destination.display()
        )
    })?;
    Ok(PathBuf::from(album_name).join(track_relative))
}

fn validate_source_inventories(plan: &StoredPlan) -> Result<()> {
    for album in &plan.albums {
        let source = Path::new(&album.source_path);
        folder_sync::ensure_source_root_is_not_linked(source)?;
        if inventory_folder(source)? != album.inventory {
            bail!(
                "The source album changed after preview: {}",
                source.display()
            );
        }
    }
    Ok(())
}

fn validate_plan_session_binding(
    plan: &StoredPlan,
    state: &importer::BridgeSessionState,
) -> Result<()> {
    if normalized_path(Path::new(&state.source_path))
        != normalized_path(Path::new(&plan.snapshot_path))
    {
        bail!("The Aurora intake plan is bound to a different import session snapshot");
    }
    let added_album_count = plan
        .albums
        .iter()
        .filter(|album| album.action == BatchAlbumAction::Add)
        .count() as i64;
    let replaced_album_count = plan
        .albums
        .iter()
        .filter(|album| album.action == BatchAlbumAction::Replace)
        .count() as i64;
    let removed_album_count = plan
        .albums
        .iter()
        .filter(|album| album.action == BatchAlbumAction::Remove)
        .count() as i64;
    let expected_track_delta = plan
        .albums
        .iter()
        .map(|album| match album.action {
            BatchAlbumAction::Add => album.track_count as i64,
            BatchAlbumAction::Replace => {
                album.track_count as i64 - album.existing_track_count as i64
            }
            // A move-back also drops catalog rows for tracks already deleted from disk.
            BatchAlbumAction::Remove => -(album.existing_track_count as i64),
        })
        .sum::<i64>();
    if state.added_tracks - state.removed_tracks != expected_track_delta
        || state.changed_tracks < 0
        || state.added_albums != added_album_count
        || plan
            .expected_changed_albums
            .is_some_and(|count| count < 0 || count > replaced_album_count)
        || state.changed_albums != plan.expected_changed_albums.unwrap_or(replaced_album_count)
        || state.removed_albums != removed_album_count
    {
        bail!("The Aurora session no longer matches its add, replace, and move-back plan");
    }
    if let Some(scope) = &plan.removal_scope {
        let stored: importer::AlbumRemovalScope =
            serde_json::from_slice(&fs::read(&plan.snapshot_path)?)?;
        if plan.operation == PlanOperation::Intake
            || plan.albums.len() != 1
            || scope != &stored
            || normalized_path(Path::new(&scope.source_path))
                != normalized_path(Path::new(&plan.source_path))
            || normalized_path(Path::new(&scope.destination_path))
                != normalized_path(Path::new(&plan.albums[0].destination_path))
            || scope.track_ids.len() != plan.albums[0].track_count
        {
            bail!("The album removal scope no longer matches its reviewed plan");
        }
        return Ok(());
    }
    let mappings = plan
        .albums
        .iter()
        .map(|album| BatchAlbumInput {
            source: PathBuf::from(&album.source_path),
            destination: PathBuf::from(&album.destination_path),
            action: album.action,
        })
        .collect::<Vec<_>>();
    folder_sync::ensure_batch_snapshot_bindings(
        Path::new(&plan.snapshot_path),
        Path::new(&plan.source_path),
        &mappings,
    )
}

fn validate_published_inventories(albums: &[PublishedAlbum]) -> Result<()> {
    for album in albums {
        if !published_album_is_owned_and_unchanged(album)? {
            bail!(
                "A copied destination changed or lost its Aurora ownership marker before catalog commit: {}",
                album.destination.display()
            );
        }
        if album.action == BatchAlbumAction::Replace {
            let recovery = album
                .recovery
                .as_ref()
                .ok_or_else(|| anyhow!("A replacement lost its preserved original release path"))?;
            let expected = album
                .existing_inventory
                .as_ref()
                .ok_or_else(|| anyhow!("A replacement lost its original release inventory"))?;
            if inventory_folder(recovery)? != *expected {
                bail!(
                    "The preserved original release changed before catalog commit: {}",
                    recovery.display()
                );
            }
        }
    }
    Ok(())
}

fn plan_album_root(plan: &StoredPlan, destination: &Path) -> Result<PathBuf> {
    let roots = if plan.destination_roots.is_empty() {
        vec![plan.destination_root.as_str()]
    } else {
        plan.destination_roots
            .values()
            .map(String::as_str)
            .collect()
    };
    roots
        .into_iter()
        .find(|root| {
            destination.parent().map(normalized_path) == Some(normalized_path(Path::new(root)))
        })
        .map(PathBuf::from)
        .ok_or_else(|| anyhow!("The album destination is outside its reviewed category roots"))
}

fn validate_apply_destinations(_root: &Path, plan: &StoredPlan, can_reuse: bool) -> Result<()> {
    for (index, album) in plan.albums.iter().enumerate() {
        let destination = Path::new(&album.destination_path);
        let album_root = plan_album_root(plan, destination)?;
        let root = album_root.as_path();
        ensure_direct_child(root, destination)?;
        let exists = destination.try_exists().with_context(|| {
            format!(
                "Could not determine whether destination exists: {}",
                destination.display()
            )
        })?;
        if can_reuse && exists {
            verify_owned_destination(destination, &plan.plan_id, index, &album.inventory)?;
            if album.action == BatchAlbumAction::Replace {
                verify_replacement_recovery(plan, album, index, root)?;
            }
            continue;
        }
        match album.action {
            BatchAlbumAction::Add | BatchAlbumAction::Remove if exists => bail!(
                "The destination album folder is already occupied: {}",
                destination.display()
            ),
            BatchAlbumAction::Add | BatchAlbumAction::Remove => {
                ensure_destination_available(root, destination)?;
            }
            BatchAlbumAction::Replace if !exists => bail!(
                "The existing release selected for replacement is missing: {}",
                destination.display()
            ),
            BatchAlbumAction::Replace => {
                let expected = album.existing_inventory.as_ref().ok_or_else(|| {
                    anyhow!("The replacement plan is missing its original album inventory")
                })?;
                if inventory_folder(destination)? != *expected {
                    bail!(
                        "The existing release changed after preview: {}",
                        destination.display()
                    );
                }
            }
        }
    }
    Ok(())
}

fn replacement_recovery_path(
    plan: &StoredPlan,
    album: &StoredAlbum,
    index: usize,
    root: &Path,
) -> Result<PathBuf> {
    let name = Path::new(&album.destination_path)
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| anyhow!("Replacement destination has no valid folder name"))?;
    let recovery = root.join(format!(
        ".aurora-replaced-{}-{index:03}-{name}",
        plan.plan_id
    ));
    ensure_direct_child(root, &recovery)?;
    Ok(recovery)
}

fn verify_replacement_recovery(
    plan: &StoredPlan,
    album: &StoredAlbum,
    index: usize,
    root: &Path,
) -> Result<()> {
    let recovery = replacement_recovery_path(plan, album, index, root)?;
    let expected = album
        .existing_inventory
        .as_ref()
        .ok_or_else(|| anyhow!("The replacement plan is missing its original album inventory"))?;
    if !recovery.is_dir() || inventory_folder(&recovery)? != *expected {
        bail!(
            "The preserved original release is missing or changed: {}",
            recovery.display()
        );
    }
    Ok(())
}

#[derive(Debug, thiserror::Error)]
enum PrecommitCompensation {
    #[error("Copied destination folders were removed after exact verification; sources remain")]
    Verified,
    #[error("Destination compensation retained changed or unverifiable folders: {0}")]
    Retained(String),
}

fn compensate_precommit(
    error: anyhow::Error,
    published: &[PublishedAlbum],
    _root: &Path,
    journal_path: &Path,
) -> anyhow::Error {
    let cleanup_errors = cleanup_published(published);
    if cleanup_errors.is_empty() {
        let _ = fs::remove_file(journal_path);
        error.context(PrecommitCompensation::Verified)
    } else {
        error.context(PrecommitCompensation::Retained(cleanup_errors.join("; ")))
    }
}

fn finish_committed_plan(
    plan: &StoredPlan,
    _plan_directory: &Path,
    import_run_id: i64,
    backup_path: Option<String>,
    mut cleanup_warnings: Vec<String>,
) -> Value {
    let mut album_results = Vec::with_capacity(plan.albums.len());
    let mut moved_album_count = 0_usize;
    for (index, album) in plan.albums.iter().enumerate() {
        let source = PathBuf::from(&album.source_path);
        let destination = PathBuf::from(&album.destination_path);
        let destination_is_safe = match finalize_committed_destination(
            &destination,
            &plan.plan_id,
            index,
            &album.inventory,
        ) {
            Ok(()) => true,
            Err(error) => {
                cleanup_warnings.push(format!(
                    "The catalog committed, but destination {} could not be safely finalized; source {} was retained: {error:#}",
                    destination.display(),
                    source.display()
                ));
                false
            }
        };
        let removed = destination_is_safe
            && cleanup_committed_source(plan, album, index, &mut cleanup_warnings);
        let cleanup_status = if removed {
            moved_album_count += 1;
            "removed"
        } else {
            "retained"
        };
        let recovery_path = if album.action == BatchAlbumAction::Replace {
            plan_album_root(plan, &destination)
                .and_then(|root| replacement_recovery_path(plan, album, index, &root))
                .ok()
                .map(|path| display_path(&path))
        } else {
            None
        };
        album_results.push(json!({
            "sourcePath": album.source_path,
            "destinationPath": album.destination_path,
            "action": album.action,
            "recoveryPath": recovery_path,
            "cleanupStatus": cleanup_status,
        }));
    }
    json!({
        "planId": plan.plan_id,
        "sessionId": plan.session_id,
        "status": if cleanup_warnings.is_empty() { "completed" } else { "completedWithWarnings" },
        "albumCount": plan.albums.len(),
        "trackCount": plan.albums.iter().map(|album| album.track_count).sum::<usize>(),
        "movedAlbumCount": moved_album_count,
        "importRunId": import_run_id,
        "backupPath": backup_path,
        "albums": album_results,
        "cleanupWarnings": cleanup_warnings,
    })
}

fn cleanup_committed_source(
    plan: &StoredPlan,
    album: &StoredAlbum,
    index: usize,
    warnings: &mut Vec<String>,
) -> bool {
    let source = PathBuf::from(&album.source_path);
    let Some(parent) = source.parent() else {
        warnings.push(format!(
            "Source has no parent directory and was retained: {}",
            source.display()
        ));
        return false;
    };
    let Some(name) = source.file_name().and_then(|value| value.to_str()) else {
        warnings.push(format!(
            "Source folder name is not valid Unicode and was retained: {}",
            source.display()
        ));
        return false;
    };
    let quarantine = parent.join(format!(
        ".{name}.aurora-source-cleanup-{}-{index:03}",
        plan.plan_id
    ));
    let source_exists = match source.try_exists() {
        Ok(value) => value,
        Err(error) => {
            warnings.push(format!(
                "Could not determine whether source {} still exists; it was not counted as moved: {error}",
                source.display()
            ));
            return false;
        }
    };
    let quarantine_exists = match quarantine.try_exists() {
        Ok(value) => value,
        Err(error) => {
            warnings.push(format!(
                "Could not inspect source cleanup quarantine {}: {error}",
                quarantine.display()
            ));
            return false;
        }
    };
    if !source_exists && !quarantine_exists {
        return true;
    }
    if source_exists && quarantine_exists {
        warnings.push(format!(
            "Source {} and its cleanup quarantine both exist; neither was removed",
            source.display()
        ));
        return false;
    }
    if source_exists {
        let source_is_unchanged = folder_sync::ensure_source_root_is_not_linked(&source)
            .and_then(|_| inventory_folder(&source))
            .is_ok_and(|inventory| inventory == album.inventory);
        if !source_is_unchanged {
            warnings.push(format!(
                "Source {} changed during intake and was retained",
                source.display()
            ));
            return false;
        }
        if let Err(error) = fs::rename(&source, &quarantine) {
            warnings.push(format!(
                "Source {} was verified but could not be isolated for cleanup: {error}",
                source.display()
            ));
            return false;
        }
    }
    match inventory_folder(&quarantine) {
        Ok(inventory) if inventory == album.inventory => {}
        Ok(_) | Err(_) => {
            if source.try_exists().ok() == Some(false) {
                let _ = fs::rename(&quarantine, &source);
            }
            warnings.push(format!(
                "Source cleanup quarantine {} could not be verified and was retained",
                quarantine.display()
            ));
            return false;
        }
    }
    match fs::remove_dir_all(&quarantine) {
        Ok(()) => true,
        Err(error) => {
            warnings.push(format!(
                "Source was isolated from {}, but cleanup of quarantine {} is incomplete: {error}",
                source.display(),
                quarantine.display()
            ));
            false
        }
    }
}

fn category_definitions() -> Result<[CategoryDefinition; 3]> {
    Ok([
        CategoryDefinition {
            id: "general",
            label: "General music",
            root: bridge_root(GENERAL_ROOT_OVERRIDE, r"D:\MUSIC")?,
        },
        CategoryDefinition {
            id: "scores",
            label: "Movie / TV / game music",
            root: bridge_root(SCORES_ROOT_OVERRIDE, r"G:\_BACKUP\SCORES")?,
        },
        CategoryDefinition {
            id: "synthwave",
            label: "Synthwave",
            root: bridge_root(SYNTHWAVE_ROOT_OVERRIDE, r"H:\Synthwave")?,
        },
    ])
}

fn category_definition(id: &str) -> Result<CategoryDefinition> {
    category_definitions()?
        .into_iter()
        .find(|category| category.id == id)
        .ok_or_else(|| anyhow!("Unknown music category {id:?}"))
}

fn bridge_root(variable: &str, fallback: &str) -> Result<PathBuf> {
    if std::env::var_os(APP_DATA_OVERRIDE).is_none() {
        return Ok(PathBuf::from(fallback));
    }
    let value = std::env::var_os(variable).ok_or_else(|| {
        anyhow!("{variable} is required when {APP_DATA_OVERRIDE} isolates bridge mode")
    })?;
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        bail!("{variable} must be an absolute directory path");
    }
    Ok(path)
}

fn canonical_destination_root(category: &CategoryDefinition) -> Result<PathBuf> {
    if !category.root.try_exists()? || !fs::metadata(&category.root)?.is_dir() {
        bail!(
            "The {} destination is unavailable: {}",
            category.label,
            category.root.display()
        );
    }
    folder_sync::ensure_source_root_is_not_linked(&category.root)?;
    category.root.canonicalize().with_context(|| {
        format!(
            "Could not resolve destination root {}",
            category.root.display()
        )
    })
}

fn resolve_destination_mappings(
    selected_source: &Path,
    destination_root: &Path,
    album_sources: Vec<PathBuf>,
) -> Result<Vec<BatchAlbumInput>> {
    if album_sources.is_empty() {
        bail!("The selected folder does not contain any complete tagged albums");
    }
    let mut names = BTreeSet::new();
    let mut inputs = Vec::with_capacity(album_sources.len());
    for source in album_sources {
        let name = source
            .file_name()
            .and_then(|value| value.to_str())
            .ok_or_else(|| {
                anyhow!(
                    "Album folder name is not valid Unicode: {}",
                    source.display()
                )
            })?;
        if name.starts_with(".aurora-intake-") {
            bail!("Album folder name uses Aurora's reserved staging prefix: {name}");
        }
        if !names.insert(name.to_lowercase()) {
            bail!("Two source albums have the same destination folder name (case-insensitive): {name}");
        }
        let requested_destination = destination_root.join(name);
        let existing_destination = find_case_insensitive_child(destination_root, name)?;
        let destination = existing_destination
            .clone()
            .unwrap_or(requested_destination);
        if paths_overlap(&source, &destination)
            || paths_overlap(selected_source, &destination)
            || paths_overlap(&source, destination_root)
        {
            bail!(
                "Source and destination overlap for {}. Choose an intake folder outside the library destination",
                source.display()
            );
        }
        inputs.push(BatchAlbumInput {
            source,
            destination,
            action: if existing_destination.is_some() {
                BatchAlbumAction::Replace
            } else {
                BatchAlbumAction::Add
            },
        });
    }
    Ok(inputs)
}

/// Folder names compare equal when they differ only by case, by how Windows-illegal
/// characters were written (`:` as `_`, a space, or nothing), or by repeated spacing.
/// Older library folders wrote `Tail: Fievel` as `Tail  Fievel`, while Aurora's Inbox
/// writes `Tail_ Fievel`; both are the same release.
fn folder_name_match_key(name: &str) -> String {
    name.chars()
        .map(|character| {
            if matches!(
                character,
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '_'
            ) {
                ' '
            } else {
                character
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn find_case_insensitive_child(root: &Path, wanted: &str) -> Result<Option<PathBuf>> {
    let wanted_key = folder_name_match_key(wanted);
    let mut equivalent: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(root)
        .with_context(|| format!("Could not inspect destination root {}", root.display()))?
    {
        let entry = entry?;
        let file_name = entry.file_name();
        let file_name = file_name.to_string_lossy();
        let exact = file_name.eq_ignore_ascii_case(wanted);
        if !exact && (wanted_key.is_empty() || folder_name_match_key(&file_name) != wanted_key) {
            continue;
        }
        if !entry.file_type()?.is_dir() {
            if exact {
                bail!(
                    "The destination name is occupied by a non-folder entry: {}",
                    entry.path().display()
                );
            }
            continue;
        }
        if exact {
            return Ok(Some(entry.path()));
        }
        equivalent.push(entry.path());
    }
    match equivalent.len() {
        0 | 1 => Ok(equivalent.pop()),
        _ => bail!(
            "More than one existing library folder matches {wanted}: {}. Rename or remove the duplicates first",
            equivalent
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn ensure_destination_available(root: &Path, destination: &Path) -> Result<()> {
    ensure_direct_child(root, destination)?;
    let wanted = destination
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| anyhow!("Destination folder name is not valid Unicode"))?;
    for entry in fs::read_dir(root)
        .with_context(|| format!("Could not inspect destination root {}", root.display()))?
    {
        let entry = entry?;
        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(wanted)
        {
            bail!(
                "The destination album folder is already occupied: {}",
                entry.path().display()
            );
        }
    }
    Ok(())
}

fn ensure_direct_child(root: &Path, path: &Path) -> Result<()> {
    if path.parent().map(normalized_path) != Some(normalized_path(root)) {
        bail!(
            "The planned path escapes its category root: {}",
            path.display()
        );
    }
    Ok(())
}

fn inventory_folder(folder: &Path) -> Result<FolderInventory> {
    folder_sync::ensure_source_root_is_not_linked(folder)?;
    let canonical = folder
        .canonicalize()
        .with_context(|| format!("Could not resolve source album {}", folder.display()))?;
    let mut directories = Vec::new();
    let mut files = Vec::new();
    collect_inventory(&canonical, &canonical, 0, &mut directories, &mut files)?;
    Ok(finish_inventory(directories, files))
}

fn finish_inventory(
    mut directories: Vec<String>,
    mut files: Vec<InventoryFile>,
) -> FolderInventory {
    files.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    directories.sort();
    let mut hasher = Sha256::new();
    for directory in &directories {
        hash_framed(&mut hasher, b'd', directory.as_bytes());
    }
    for file in &files {
        hash_framed(&mut hasher, b'f', file.relative_path.as_bytes());
        hasher.update(file.size_bytes.to_le_bytes());
        hasher.update(file.sha256.as_bytes());
    }
    FolderInventory {
        digest: hex::encode(hasher.finalize()),
        directories,
        files,
    }
}

fn inventory_without_owner_marker(folder: &Path) -> Result<FolderInventory> {
    let inventory = inventory_folder(folder)?;
    let files = inventory
        .files
        .into_iter()
        .filter(|file| file.relative_path != STAGING_OWNER_FILE)
        .collect();
    Ok(finish_inventory(inventory.directories, files))
}

fn collect_inventory(
    root: &Path,
    folder: &Path,
    depth: usize,
    directories: &mut Vec<String>,
    files: &mut Vec<InventoryFile>,
) -> Result<()> {
    if depth > 16 {
        bail!("Album folder nesting exceeds the transfer safety limit");
    }
    for entry in fs::read_dir(folder)
        .with_context(|| format!("Could not read album folder {}", folder.display()))?
    {
        if directories.len() + files.len() >= MAX_TRANSFER_ENTRIES {
            bail!("The intake batch contains more than {MAX_TRANSFER_ENTRIES} filesystem entries");
        }
        let entry = entry?;
        folder_sync::ensure_path_entry_is_not_linked(&entry.path())?;
        let file_type = entry.file_type()?;
        let relative = entry
            .path()
            .strip_prefix(root)
            .map(display_path)
            .context("Could not create a safe relative transfer path")?;
        validate_relative_path(Path::new(&relative))?;
        if file_type.is_dir() {
            directories.push(relative);
            collect_inventory(root, &entry.path(), depth + 1, directories, files)?;
        } else if file_type.is_file() {
            let metadata = entry.metadata()?;
            files.push(InventoryFile {
                relative_path: relative,
                size_bytes: metadata.len(),
                sha256: hash_file(&entry.path())?,
            });
        } else {
            bail!(
                "Album folder contains an unsupported filesystem entry: {}",
                entry.path().display()
            );
        }
    }
    Ok(())
}

fn write_staging_owner(folder: &Path, plan_id: &str, index: usize) -> Result<()> {
    atomic_write_json(
        &folder.join(STAGING_OWNER_FILE),
        &StagingOwner {
            plan_id: plan_id.to_owned(),
            album_index: index,
        },
    )
}

fn has_staging_owner(folder: &Path, plan_id: &str, index: usize) -> Result<bool> {
    let marker = folder.join(STAGING_OWNER_FILE);
    if !marker.try_exists()? {
        return Ok(false);
    }
    let bytes = fs::read(&marker)?;
    let owner: StagingOwner = serde_json::from_slice(&bytes).with_context(|| {
        format!(
            "Could not parse Aurora ownership marker {}",
            marker.display()
        )
    })?;
    Ok(owner.plan_id == plan_id && owner.album_index == index)
}

fn verify_owned_destination(
    destination: &Path,
    plan_id: &str,
    index: usize,
    expected: &FolderInventory,
) -> Result<()> {
    if !has_staging_owner(destination, plan_id, index)?
        || inventory_without_owner_marker(destination)? != *expected
    {
        bail!(
            "A published Aurora destination contains an invalid ownership marker: {}",
            destination.display()
        );
    }
    Ok(())
}

fn finalize_committed_destination(
    destination: &Path,
    plan_id: &str,
    index: usize,
    expected: &FolderInventory,
) -> Result<()> {
    let marker = destination.join(STAGING_OWNER_FILE);
    if marker.try_exists().with_context(|| {
        format!(
            "Could not determine whether Aurora ownership marker exists at {}",
            destination.display()
        )
    })? {
        verify_owned_destination(destination, plan_id, index, expected)?;
        fs::remove_file(&marker).with_context(|| {
            format!(
                "Could not finalize published destination {}",
                destination.display()
            )
        })?;
    }
    Ok(())
}

#[cfg(test)]
fn stage_and_publish(
    plan: &StoredPlan,
    fail_after_publish: Option<usize>,
) -> Result<Vec<PublishedAlbum>> {
    let mut progress = BridgeProgressReporter::disabled("applyBatch");
    progress.configure_transfer(plan);
    stage_and_publish_with_progress(plan, fail_after_publish, &mut progress)
}

/// Returns the preserved original to its visible place after a replacement failed, and adds
/// anything that went wrong while doing so to `error`.
fn put_back_original(error: anyhow::Error, recovery: &Path, destination: &Path) -> anyhow::Error {
    if let Err(restore_error) = fs::rename(recovery, destination) {
        return error.context(format!(
            "The original release is still at {} and could not be put back: {restore_error}",
            recovery.display()
        ));
    }
    match set_hidden(destination, false) {
        Ok(()) => error,
        Err(hidden_error) => error.context(format!(
            "The original release was put back at {}, but it is still hidden: {hidden_error:#}",
            destination.display()
        )),
    }
}

fn stage_and_publish_with_progress(
    plan: &StoredPlan,
    fail_after_publish: Option<usize>,
    progress: &mut BridgeProgressReporter,
) -> Result<Vec<PublishedAlbum>> {
    let mut staging_paths = Vec::new();
    let mut published = Vec::new();
    let result = (|| -> Result<()> {
        for (index, album) in plan.albums.iter().enumerate() {
            let source = PathBuf::from(&album.source_path);
            let destination = PathBuf::from(&album.destination_path);
            let root = plan_album_root(plan, &destination)?;
            ensure_direct_child(&root, &destination)?;
            if destination.try_exists().with_context(|| {
                format!(
                    "Could not determine whether destination exists: {}",
                    destination.display()
                )
            })? && has_staging_owner(&destination, &plan.plan_id, index)?
            {
                verify_owned_destination(&destination, &plan.plan_id, index, &album.inventory)?;
                let recovery = if album.action == BatchAlbumAction::Replace {
                    let recovery = replacement_recovery_path(plan, album, index, &root)?;
                    verify_replacement_recovery(plan, album, index, &root)?;
                    Some(recovery)
                } else {
                    None
                };
                published.push(PublishedAlbum {
                    root: root.clone(),
                    destination,
                    inventory: album.inventory.clone(),
                    plan_id: plan.plan_id.clone(),
                    index,
                    action: album.action,
                    recovery,
                    existing_inventory: album.existing_inventory.clone(),
                });
                continue;
            }
            let staging = root.join(format!(".aurora-intake-{}-{index:03}", plan.plan_id));
            ensure_direct_child(&root, &staging)?;
            if staging.try_exists().with_context(|| {
                format!(
                    "Could not determine whether staging folder exists: {}",
                    staging.display()
                )
            })? {
                if !has_staging_owner(&staging, &plan.plan_id, index)?
                    || !inventory_is_safe_subset(&staging, &album.inventory)?
                {
                    bail!(
                        "A stale Aurora staging folder contains unexpected or changed files: {}",
                        staging.display()
                    );
                }
                remove_created_directory(&staging, &root)?;
            }
            fs::create_dir(&staging).with_context(|| {
                format!(
                    "Could not create hidden destination staging folder {}",
                    staging.display()
                )
            })?;
            staging_paths.push((staging.clone(), index));
            write_staging_owner(&staging, &plan.plan_id, index)?;
            set_hidden(&staging, true)?;
            copy_inventory(&source, &staging, &album.inventory, index, progress)?;
            progress.report(
                "transferring",
                format!("Copied and verified {}", album.album),
                index + 1,
            );
            let recovery = if album.action == BatchAlbumAction::Replace {
                let recovery = replacement_recovery_path(plan, album, index, &root)?;
                if recovery.try_exists()? {
                    bail!(
                        "The replacement recovery path is already occupied: {}",
                        recovery.display()
                    );
                }
                let expected = album.existing_inventory.as_ref().ok_or_else(|| {
                    anyhow!("The replacement plan is missing its original album inventory")
                })?;
                if inventory_folder(&destination)? != *expected {
                    bail!(
                        "The existing release changed during replacement: {}",
                        destination.display()
                    );
                }
                fs::rename(&destination, &recovery).with_context(|| {
                    format!(
                        "Could not preserve the existing release at {}",
                        recovery.display()
                    )
                })?;
                if let Err(error) = set_hidden(&recovery, true) {
                    return Err(put_back_original(error, &recovery, &destination));
                }
                Some(recovery)
            } else {
                None
            };
            if let Err(error) = fs::rename(&staging, &destination) {
                let error = anyhow!(error).context(format!(
                    "Could not publish copied album at {}",
                    destination.display()
                ));
                return Err(match &recovery {
                    Some(recovery) => put_back_original(error, recovery, &destination),
                    None => error,
                });
            }
            staging_paths.pop();
            published.push(PublishedAlbum {
                root: root.clone(),
                destination: destination.clone(),
                inventory: album.inventory.clone(),
                plan_id: plan.plan_id.clone(),
                index,
                action: album.action,
                recovery,
                existing_inventory: album.existing_inventory.clone(),
            });
            set_hidden(&destination, false)?;
            if !has_staging_owner(&destination, &plan.plan_id, index)? {
                bail!(
                    "Published album lost its Aurora ownership marker: {}",
                    destination.display()
                );
            }
            if !inventory_matches_shape_without_owner(&destination, &album.inventory)? {
                bail!(
                    "Published album structure changed after verification: {}",
                    destination.display()
                );
            }
            if fail_after_publish.is_some_and(|limit| published.len() > limit) {
                bail!("Injected transfer failure after publish");
            }
        }
        Ok(())
    })();
    if let Err(error) = result {
        let cleanup_errors = cleanup_published(&published);
        for (staging, index) in staging_paths.iter().rev() {
            let album = &plan.albums[*index];
            let root = plan_album_root(plan, Path::new(&album.destination_path))?;
            let safe = has_staging_owner(staging, &plan.plan_id, *index)
                .and_then(|owned| {
                    if owned {
                        inventory_is_safe_subset(staging, &album.inventory)
                    } else {
                        Ok(false)
                    }
                })
                .unwrap_or(false);
            if !safe {
                eprintln!(
                    "Retained changed or unowned Aurora staging folder {}",
                    staging.display()
                );
                continue;
            }
            if let Err(cleanup_error) = remove_created_directory(staging, &root) {
                eprintln!("Could not remove failed Aurora staging folder: {cleanup_error:#}");
            }
        }
        if cleanup_errors.is_empty() {
            return Err(error);
        }
        return Err(error.context(format!(
            "Transfer compensation also failed: {}",
            cleanup_errors.join("; ")
        )));
    }
    Ok(published)
}

fn copy_inventory(
    source: &Path,
    staging: &Path,
    inventory: &FolderInventory,
    album_index: usize,
    progress: &mut BridgeProgressReporter,
) -> Result<()> {
    for relative in &inventory.directories {
        let relative = Path::new(relative);
        validate_relative_path(relative)?;
        fs::create_dir_all(staging.join(relative))?;
    }
    for file in &inventory.files {
        let relative = Path::new(&file.relative_path);
        validate_relative_path(relative)?;
        let source_file = source.join(relative);
        let destination_file = staging.join(relative);
        if let Some(parent) = destination_file.parent() {
            fs::create_dir_all(parent)?;
        }
        let copied = fs::copy(&source_file, &destination_file).with_context(|| {
            format!(
                "Could not copy {} to {}",
                source_file.display(),
                destination_file.display()
            )
        })?;
        if copied != file.size_bytes
            || fs::metadata(&destination_file)?.len() != file.size_bytes
            || hash_file(&destination_file)? != file.sha256
        {
            bail!(
                "Copied file verification failed: {}",
                destination_file.display()
            );
        }
        progress.transferred_file(file.size_bytes, album_index, &file.relative_path);
    }
    if !inventory_matches_shape_without_owner(staging, inventory)? {
        bail!(
            "Copied folder structure verification failed for {}",
            staging.display()
        );
    }
    Ok(())
}

fn inventory_matches_shape_without_owner(
    folder: &Path,
    expected: &FolderInventory,
) -> Result<bool> {
    folder_sync::ensure_source_root_is_not_linked(folder)?;
    let canonical = folder
        .canonicalize()
        .with_context(|| format!("Could not resolve album folder {}", folder.display()))?;
    let mut pending = vec![(canonical.clone(), 0usize)];
    let mut directories = Vec::new();
    let mut files = Vec::new();
    while let Some((current, depth)) = pending.pop() {
        if depth > 16 {
            bail!("Album folder nesting exceeds the transfer safety limit");
        }
        for entry in fs::read_dir(&current)
            .with_context(|| format!("Could not read album folder {}", current.display()))?
        {
            if directories.len() + files.len() >= MAX_TRANSFER_ENTRIES {
                bail!(
                    "The intake batch contains more than {MAX_TRANSFER_ENTRIES} filesystem entries"
                );
            }
            let entry = entry?;
            folder_sync::ensure_path_entry_is_not_linked(&entry.path())?;
            let relative = entry
                .path()
                .strip_prefix(&canonical)
                .map(display_path)
                .context("Could not create a safe relative transfer path")?;
            validate_relative_path(Path::new(&relative))?;
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                directories.push(relative);
                pending.push((entry.path(), depth + 1));
            } else if file_type.is_file() {
                if relative != STAGING_OWNER_FILE {
                    files.push((relative, entry.metadata()?.len()));
                }
            } else {
                return Ok(false);
            }
        }
    }
    directories.sort();
    files.sort_by(|left, right| left.0.cmp(&right.0));
    let expected_files = expected
        .files
        .iter()
        .map(|file| (file.relative_path.clone(), file.size_bytes))
        .collect::<Vec<_>>();
    Ok(directories == expected.directories && files == expected_files)
}

fn cleanup_published(albums: &[PublishedAlbum]) -> Vec<String> {
    let mut errors = Vec::new();
    for album in albums.iter().rev() {
        let root = album.root.as_path();
        match published_album_is_owned_and_unchanged(album) {
            Ok(true) => {}
            Ok(false) => {
                errors.push(format!(
                    "{} was retained because it changed after Aurora published it",
                    album.destination.display()
                ));
                continue;
            }
            Err(error) => {
                match album.destination.try_exists() {
                    Ok(false) => continue,
                    Ok(true) => errors.push(format!(
                        "{} could not be verified before compensation: {error:#}",
                        album.destination.display()
                    )),
                    Err(existence_error) => errors.push(format!(
                        "{} existence could not be verified before compensation: {existence_error}",
                        album.destination.display()
                    )),
                }
                continue;
            }
        }
        if let Err(error) = remove_created_directory(&album.destination, root) {
            errors.push(format!("{}: {error:#}", album.destination.display()));
            continue;
        }
        if album.action == BatchAlbumAction::Replace {
            let Some(recovery) = &album.recovery else {
                errors.push(format!(
                    "{} has no preserved original release to restore",
                    album.destination.display()
                ));
                continue;
            };
            let Some(expected) = &album.existing_inventory else {
                errors.push(format!(
                    "{} has no original inventory for recovery verification",
                    recovery.display()
                ));
                continue;
            };
            match inventory_folder(recovery) {
                Ok(actual) if actual == *expected => {
                    if let Err(error) = fs::rename(recovery, &album.destination) {
                        errors.push(format!(
                            "Could not restore {} from {}: {error}",
                            album.destination.display(),
                            recovery.display()
                        ));
                    } else if let Err(error) = set_hidden(&album.destination, false) {
                        errors.push(format!(
                            "Restored original release but could not clear its hidden flag at {}: {error:#}",
                            album.destination.display()
                        ));
                    }
                }
                Ok(_) => errors.push(format!(
                    "{} changed and was not restored",
                    recovery.display()
                )),
                Err(error) => errors.push(format!(
                    "{} could not be verified for restoration: {error:#}",
                    recovery.display()
                )),
            }
        }
    }
    errors
}

fn published_album_is_owned_and_unchanged(album: &PublishedAlbum) -> Result<bool> {
    Ok(
        has_staging_owner(&album.destination, &album.plan_id, album.index)?
            && inventory_without_owner_marker(&album.destination)? == album.inventory,
    )
}

fn inventory_is_safe_subset(folder: &Path, expected: &FolderInventory) -> Result<bool> {
    let actual = inventory_without_owner_marker(folder)?;
    let expected_directories = expected.directories.iter().collect::<BTreeSet<_>>();
    let expected_files = expected
        .files
        .iter()
        .map(|file| (&file.relative_path, file))
        .collect::<std::collections::BTreeMap<_, _>>();
    if actual
        .directories
        .iter()
        .any(|directory| !expected_directories.contains(directory))
    {
        return Ok(false);
    }
    for file in &actual.files {
        let Some(expected_file) = expected_files.get(&file.relative_path) else {
            return Ok(false);
        };
        if *expected_file != file {
            return Ok(false);
        }
    }
    Ok(true)
}

fn remove_created_directory(path: &Path, root: &Path) -> Result<()> {
    if path.parent().map(normalized_path) != Some(normalized_path(root)) {
        bail!(
            "Refusing to remove a path outside the category root: {}",
            path.display()
        );
    }
    if path.try_exists().with_context(|| {
        format!(
            "Could not determine whether app-created folder exists: {}",
            path.display()
        )
    })? {
        fs::remove_dir_all(path)
            .with_context(|| format!("Could not remove app-created folder {}", path.display()))?;
    }
    Ok(())
}

fn validate_stored_plan(plan: &StoredPlan, request: &ApplyBatchRequest) -> Result<()> {
    if !(1..=PLAN_FORMAT_VERSION).contains(&plan.format_version)
        || plan.plan_id != request.plan_id
        || plan.session_id != request.session_id
    {
        bail!("The Aurora intake plan does not match this apply request. Prepare the batch again");
    }
    if plan.albums.is_empty() {
        bail!("The Aurora intake plan contains no albums");
    }
    validate_plan_id(&plan.plan_id)
}

fn validate_plan_id(plan_id: &str) -> Result<()> {
    if plan_id.len() != 24 || !plan_id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        bail!("The Aurora intake plan id is invalid");
    }
    Ok(())
}

fn validate_relative_path(path: &Path) -> Result<()> {
    if path.as_os_str().is_empty()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        bail!(
            "Unsafe relative path in Aurora intake plan: {}",
            path.display()
        );
    }
    Ok(())
}

fn open_database(path: &Path) -> Result<db::CatalogConnection> {
    db::open_path(path).context("Could not prepare the Aurora bridge database connection")
}

fn bridge_app_data_dir() -> Result<PathBuf> {
    let directory = if let Some(value) = std::env::var_os(APP_DATA_OVERRIDE) {
        let value = PathBuf::from(value);
        if !value.is_absolute() {
            bail!("{APP_DATA_OVERRIDE} must be an absolute directory path");
        }
        value
    } else {
        #[cfg(target_os = "macos")]
        let app_data = std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|path| path.join("Library/Application Support"))
            .ok_or_else(|| anyhow!("HOME is unavailable"))?;
        #[cfg(not(target_os = "macos"))]
        let app_data = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .ok_or_else(|| anyhow!("APPDATA is unavailable"))?;
        app_data.join("com.local.musiclibrary")
    };
    fs::create_dir_all(&directory).with_context(|| {
        format!(
            "Could not create app data directory {}",
            directory.display()
        )
    })?;
    directory.canonicalize().with_context(|| {
        format!(
            "Could not resolve app data directory {}",
            directory.display()
        )
    })
}

fn plan_directory(app_data_dir: &Path, plan_id: &str) -> Result<PathBuf> {
    validate_plan_id(plan_id)?;
    Ok(app_data_dir
        .join(BRIDGE_DIRECTORY)
        .join("plans")
        .join(plan_id))
}

fn load_apply_journal(plan_directory: &Path) -> Result<Option<ApplyJournal>> {
    let path = plan_directory.join("apply-journal.json");
    if !path.try_exists()? {
        return Ok(None);
    }
    if !fs::metadata(&path)?.is_file() {
        bail!(
            "Aurora apply journal path is not a file: {}",
            path.display()
        );
    }
    let bytes = fs::read(&path)
        .with_context(|| format!("Could not read Aurora apply journal {}", path.display()))?;
    let journal: ApplyJournal = serde_json::from_slice(&bytes)
        .with_context(|| format!("Could not parse Aurora apply journal {}", path.display()))?;
    if !(1..=PLAN_FORMAT_VERSION).contains(&journal.format_version) {
        bail!("Aurora apply journal version is unsupported");
    }
    Ok(Some(journal))
}

fn write_apply_journal(path: &Path, plan_id: &str, phase: &str) -> Result<()> {
    atomic_write_json(
        path,
        &ApplyJournal {
            format_version: PLAN_FORMAT_VERSION,
            plan_id: plan_id.to_owned(),
            phase: phase.to_owned(),
        },
    )
}

fn cleanup_abandoned_bridge_plans(conn: &Connection, app_data_dir: &Path) -> Result<()> {
    let plans_root = app_data_dir.join(BRIDGE_DIRECTORY).join("plans");
    if !plans_root.try_exists()? {
        fs::create_dir_all(&plans_root)?;
    } else if !fs::metadata(&plans_root)?.is_dir() {
        bail!(
            "Aurora bridge plans path is not a directory: {}",
            plans_root.display()
        );
    }
    let mut planned_sessions = BTreeSet::new();
    for entry in fs::read_dir(&plans_root)
        .with_context(|| format!("Could not inspect bridge plans {}", plans_root.display()))?
    {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let plan_path = entry.path().join("plan.json");
        if !plan_path.try_exists()? {
            let removable = fs::read_dir(entry.path())?.all(|item| {
                item.ok()
                    .is_some_and(|item| item.file_name().to_string_lossy().ends_with(".writing"))
            });
            if removable {
                let _ = fs::remove_dir_all(entry.path());
            }
            continue;
        }
        if !fs::metadata(&plan_path)?.is_file() {
            bail!("Aurora plan path is not a file: {}", plan_path.display());
        }
        let bytes = fs::read(&plan_path)?;
        let plan: StoredPlan = serde_json::from_slice(&bytes).with_context(|| {
            format!("Could not parse prior Aurora plan {}", plan_path.display())
        })?;
        let directory_id = entry.file_name().to_string_lossy().to_string();
        if plan.plan_id != directory_id {
            bail!("Aurora recovery plan id does not match its plan directory");
        }
        planned_sessions.insert(plan.session_id);
        let state = match importer::bridge_session_state_optional(conn, plan.session_id)? {
            Some(state) => state,
            None => {
                if load_apply_journal(&entry.path())?.is_some() {
                    bail!(
                        "A prior journaled Aurora intake has no catalog session; its destinations and recovery plan were retained for manual retry"
                    );
                }
                remove_snapshot_artifacts(Path::new(&plan.snapshot_path));
                fs::remove_dir_all(entry.path())?;
                continue;
            }
        };
        if state.status == "completed" {
            if plan.operation == PlanOperation::Intake
                && entry.path().join("postcommit-quality.json").is_file()
                && load_postcommit_state(&entry.path()).is_ok_and(|state| !state.finished())
            {
                validate_plan_session_binding(&plan, &state)?;
                if let Some(import_run_id) = state.import_run_id {
                    // Durable unfinished work is resumed without replaying a
                    // transfer, catalog import, source cleanup, or backup.
                    for warning in complete_committed_intake(
                        app_data_dir,
                        &plan,
                        &entry.path(),
                        import_run_id,
                        &mut BridgeProgressReporter::disabled("repairBatch"),
                    ) {
                        eprintln!("{warning}");
                    }
                }
            }
            continue;
        }
        validate_plan_session_binding(&plan, &state)?;
        compensate_abandoned_plan_files(&plan, &entry.path())?;
        importer::discard_bridge_import_preview(conn, plan.session_id)?;
        remove_snapshot_artifacts(Path::new(&plan.snapshot_path));
        fs::remove_dir_all(entry.path())?;
    }
    for (session_id, source_path) in importer::noncompleted_bridge_sessions(conn)? {
        if planned_sessions.contains(&session_id) || !is_bridge_batch_snapshot_path(&source_path) {
            continue;
        }
        importer::discard_bridge_import_preview(conn, session_id)?;
        remove_snapshot_artifacts(Path::new(&source_path));
    }
    Ok(())
}

fn compensate_abandoned_plan_files(plan: &StoredPlan, plan_directory: &Path) -> Result<()> {
    if load_apply_journal(plan_directory)?.is_none() {
        return Ok(());
    }
    let mut published = Vec::new();
    for (index, album) in plan.albums.iter().enumerate() {
        let destination = PathBuf::from(&album.destination_path);
        let root = plan_album_root(plan, &destination)?;
        if destination.try_exists().with_context(|| {
            format!(
                "Could not determine whether prior destination exists: {}",
                destination.display()
            )
        })? && has_staging_owner(&destination, &plan.plan_id, index)?
        {
            published.push(PublishedAlbum {
                root: root.clone(),
                destination,
                inventory: album.inventory.clone(),
                plan_id: plan.plan_id.clone(),
                index,
                action: album.action,
                recovery: (album.action == BatchAlbumAction::Replace)
                    .then(|| replacement_recovery_path(plan, album, index, &root))
                    .transpose()?,
                existing_inventory: album.existing_inventory.clone(),
            });
        } else if album.action == BatchAlbumAction::Replace {
            let recovery = replacement_recovery_path(plan, album, index, &root)?;
            if recovery.try_exists()? && !destination.try_exists()? {
                let expected = album.existing_inventory.as_ref().ok_or_else(|| {
                    anyhow!("A replacement recovery plan is missing its original inventory")
                })?;
                if inventory_folder(&recovery)? != *expected {
                    bail!(
                        "A prior replacement recovery folder changed: {}",
                        recovery.display()
                    );
                }
                fs::rename(&recovery, &destination).with_context(|| {
                    format!(
                        "Could not restore prior replacement at {}",
                        destination.display()
                    )
                })?;
                set_hidden(&destination, false)?;
            }
        }
    }
    let cleanup_errors = cleanup_published(&published);
    if !cleanup_errors.is_empty() {
        bail!(
            "A prior Aurora intake has changed destination files and cannot be discarded safely: {}",
            cleanup_errors.join("; ")
        );
    }
    for (index, album) in plan.albums.iter().enumerate() {
        let root = plan_album_root(plan, Path::new(&album.destination_path))?;
        let staging = root.join(format!(".aurora-intake-{}-{index:03}", plan.plan_id));
        if staging.try_exists().with_context(|| {
            format!(
                "Could not determine whether prior staging folder exists: {}",
                staging.display()
            )
        })? {
            if !has_staging_owner(&staging, &plan.plan_id, index)?
                || !inventory_is_safe_subset(&staging, &album.inventory)?
            {
                bail!(
                    "A prior Aurora staging folder changed and cannot be discarded safely: {}",
                    staging.display()
                );
            }
            remove_created_directory(&staging, &root)?;
        }
    }
    Ok(())
}

fn is_bridge_batch_snapshot_path(source_path: &str) -> bool {
    let path = Path::new(source_path);
    path.parent()
        .and_then(Path::file_name)
        .and_then(|value| value.to_str())
        == Some("album-folder-imports")
        && path
            .file_name()
            .and_then(|value| value.to_str())
            .is_some_and(|value| {
                value.starts_with("album-folder-batch-") && value.ends_with(".tsv")
            })
}

fn new_plan_id(source: &Path, category: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(normalized_path(source).as_bytes());
    hasher.update(category.as_bytes());
    hasher.update(std::process::id().to_le_bytes());
    hasher.update(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
            .to_le_bytes(),
    );
    hex::encode(hasher.finalize())[..24].to_owned()
}

fn remove_snapshot_artifacts(snapshot: &Path) {
    let valid_name = snapshot
        .file_name()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.starts_with("album-folder-batch-") && value.ends_with(".tsv"));
    let valid_parent = snapshot
        .parent()
        .and_then(Path::file_name)
        .and_then(|value| value.to_str())
        == Some("album-folder-imports");
    if !valid_name || !valid_parent {
        return;
    }
    let _ = fs::remove_file(snapshot);
    let _ = fs::remove_file(snapshot.with_extension("manifest.json"));
    let _ = fs::remove_file(snapshot.with_extension("tsv.building"));
}

fn hash_file(path: &Path) -> Result<String> {
    let mut file = File::open(path)
        .with_context(|| format!("Could not read file for verification {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 1024 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn hash_framed(hasher: &mut Sha256, kind: u8, value: &[u8]) {
    hasher.update([kind]);
    hasher.update((value.len() as u64).to_le_bytes());
    hasher.update(value);
}

fn atomic_write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| anyhow!("JSON output path has no parent directory"))?;
    fs::create_dir_all(parent).with_context(|| {
        format!(
            "Could not create JSON output directory {}",
            parent.display()
        )
    })?;
    let temporary = parent.join(format!(
        ".{}.{}.writing",
        path.file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("bridge.json"),
        std::process::id()
    ));
    let bytes = serde_json::to_vec_pretty(value)?;
    let mut file = File::create(&temporary)
        .with_context(|| format!("Could not create JSON work file {}", temporary.display()))?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    replace_file_atomically(&temporary, path)
}

#[cfg(windows)]
fn replace_file_atomically(temporary: &Path, destination: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
    #[link(name = "Kernel32")]
    extern "system" {
        fn MoveFileExW(existing: *const u16, destination: *const u16, flags: u32) -> i32;
    }
    let source = temporary
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let target = destination
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let success = unsafe {
        MoveFileExW(
            source.as_ptr(),
            target.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if success == 0 {
        return Err(std::io::Error::last_os_error()).with_context(|| {
            format!(
                "Could not atomically publish JSON output {}",
                destination.display()
            )
        });
    }
    Ok(())
}

#[cfg(not(windows))]
fn replace_file_atomically(temporary: &Path, destination: &Path) -> Result<()> {
    fs::rename(temporary, destination).with_context(|| {
        format!(
            "Could not atomically publish JSON output {}",
            destination.display()
        )
    })
}

fn paths_overlap(left: &Path, right: &Path) -> bool {
    let left = normalized_path(left);
    let right = normalized_path(right);
    left == right || left.starts_with(&(right.clone() + "\\")) || right.starts_with(&(left + "\\"))
}

fn normalized_path(path: &Path) -> String {
    display_path(path)
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

fn display_path(path: &Path) -> String {
    let value = path.display().to_string();
    if let Some(rest) = value.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else {
        value.strip_prefix(r"\\?\").unwrap_or(&value).to_owned()
    }
}

fn bridge_error_code(error: &anyhow::Error) -> &'static str {
    if database_is_busy(error) {
        return "databaseBusy";
    }
    // A catalog conflict after publishing is safe to prepare again only after
    // every copied destination was verified and compensated. Retained or
    // ambiguous destinations must keep their non-retryable recovery error.
    if error
        .downcast_ref::<folder_sync::PreparedCatalogChanged>()
        .is_some()
    {
        return match error.downcast_ref::<PrecommitCompensation>() {
            Some(PrecommitCompensation::Verified) => "stalePlan",
            Some(PrecommitCompensation::Retained(_)) => "transferFailed",
            None => "importFailed",
        };
    }
    let message = format!("{error:#}").to_lowercase();
    if message.contains("protocol version") {
        "unsupportedProtocol"
    } else if message.contains("unknown aurora bridge operation")
        || message.contains("payload must contain")
        || message.contains("could not parse bridge request")
    {
        "invalidRequest"
    } else if message.contains("category") && message.contains("unknown") {
        "invalidCategory"
    } else if message.contains("changed after preview") || message.contains("plan") {
        "stalePlan"
    } else if message.contains("copy")
        || message.contains("transfer")
        || message.contains("destination")
    {
        "transferFailed"
    } else if message.contains("import") || message.contains("catalog apply") {
        "importFailed"
    } else {
        "validationFailed"
    }
}

#[cfg(windows)]
fn set_hidden(path: &Path, hidden: bool) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    const INVALID_FILE_ATTRIBUTES: u32 = u32::MAX;
    #[link(name = "Kernel32")]
    extern "system" {
        fn GetFileAttributesW(lp_file_name: *const u16) -> u32;
        fn SetFileAttributesW(lp_file_name: *const u16, file_attributes: u32) -> i32;
    }
    let wide = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let attributes = unsafe { GetFileAttributesW(wide.as_ptr()) };
    if attributes == INVALID_FILE_ATTRIBUTES {
        return Err(std::io::Error::last_os_error()).with_context(|| {
            format!(
                "Could not inspect staging attributes for {}",
                path.display()
            )
        });
    }
    let updated = if hidden {
        attributes | FILE_ATTRIBUTE_HIDDEN
    } else {
        attributes & !FILE_ATTRIBUTE_HIDDEN
    };
    let success = unsafe { SetFileAttributesW(wide.as_ptr(), updated) };
    if success == 0 {
        return Err(std::io::Error::last_os_error())
            .with_context(|| format!("Could not hide staging folder {}", path.display()));
    }
    Ok(())
}

#[cfg(not(windows))]
fn set_hidden(_path: &Path, _hidden: bool) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_requests_wait_for_a_running_chart_rematch_but_not_for_other_work() {
        let directory = tempfile::tempdir().unwrap();
        let app_data = directory.path().to_path_buf();
        // Another Aurora operation still makes a request fail at once.
        let held = BridgeProcessLock::try_acquire(&app_data).unwrap();
        assert!(BridgeProcessLock::acquire(&app_data).is_err());
        drop(held);
        // The chart helper holds both locks; a request waits until it is done.
        let chart = db::MaintenanceLock::try_acquire(&app_data, db::CHART_REMATCH_LOCK)
            .unwrap()
            .unwrap();
        let workflow = BridgeProcessLock::try_acquire(&app_data).unwrap();
        let release = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(600));
            drop(workflow);
            drop(chart);
        });
        let started = std::time::Instant::now();
        let lock = BridgeProcessLock::acquire(&app_data).expect("waits for the chart re-match");
        assert!(started.elapsed() >= Duration::from_millis(500));
        release.join().unwrap();
        drop(lock);
    }

    #[test]
    fn move_back_lists_only_tracks_verifiably_gone_from_a_readable_folder() {
        let temp = tempfile::tempdir().unwrap();
        let album = temp.path().join("Voices Carry");
        fs::create_dir_all(&album).unwrap();
        fs::write(album.join("01.mp3"), b"present").unwrap();
        let vanished_folder = temp.path().join("Gone Disc");
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE tracks (album_id TEXT, file_path TEXT, filename TEXT)")
            .unwrap();
        let album_dir = display_path(&album);
        let vanished_dir = display_path(&vanished_folder);
        for (album_id, directory, filename) in [
            ("a1", album_dir.as_str(), "01.mp3"),
            ("a1", album_dir.as_str(), "09.mp3"),
            // A folder that cannot be read is no proof that its tracks were deleted.
            ("a1", vanished_dir.as_str(), "01.mp3"),
            ("a2", album_dir.as_str(), "10.mp3"),
        ] {
            conn.execute(
                "INSERT INTO tracks VALUES (?1, ?2, ?3)",
                rusqlite::params![album_id, directory, filename],
            )
            .unwrap();
        }

        assert_eq!(
            missing_album_track_paths(&conn, "a1").unwrap(),
            vec![display_path(&album.join("09.mp3"))]
        );
    }

    #[test]
    fn preview_retries_busy_snapshot_from_a_fresh_transaction() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("busy.sqlite3");
        let writer = Connection::open(&path).unwrap();
        writer.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE items (value INTEGER); INSERT INTO items VALUES (1);").unwrap();
        let mut attempts = 0;
        retry_preview_database_busy(4, |attempt| {
            attempts += 1;
            let mut conn = Connection::open(&path)?;
            let tx = conn.transaction()?;
            let value: i64 = tx.query_row("SELECT value FROM items", [], |row| row.get(0))?;
            if attempt == 0 {
                writer.execute("UPDATE items SET value=2", [])?;
            }
            tx.execute("UPDATE items SET value=?1", [value + 10])?;
            tx.commit()?;
            Ok(())
        })
        .unwrap();
        assert_eq!(attempts, 2);
        assert_eq!(
            writer
                .query_row("SELECT value FROM items", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            12
        );
    }

    #[test]
    fn preview_busy_retries_are_bounded_and_do_not_retry_permanent_errors() {
        for code in [
            rusqlite::ffi::SQLITE_BUSY,
            rusqlite::ffi::SQLITE_LOCKED,
            rusqlite::ffi::SQLITE_READONLY,
            rusqlite::ffi::SQLITE_CONSTRAINT,
            rusqlite::ffi::SQLITE_CORRUPT,
        ] {
            let mut attempts = 0;
            let result: Result<()> = retry_preview_database_busy(4, |_| {
                attempts += 1;
                Err(anyhow::Error::new(rusqlite::Error::SqliteFailure(
                    rusqlite::ffi::Error::new(code),
                    None,
                ))
                .context("preview database operation"))
            });
            let error = result.unwrap_err();
            let busy = matches!(
                code,
                rusqlite::ffi::SQLITE_BUSY | rusqlite::ffi::SQLITE_LOCKED
            );
            assert_eq!(attempts, if busy { 4 } else { 1 });
            assert_eq!(bridge_error_code(&error) == "databaseBusy", busy);
            if busy {
                assert!(error.to_string().contains("still busy"));
            }
        }
        let mut attempts = 0;
        let result: Result<()> = retry_preview_database_busy(4, |_| {
            attempts += 1;
            bail!("a filename contains database is locked");
        });
        assert!(result.is_err());
        assert_eq!(attempts, 1);
    }

    #[test]
    fn preview_waits_for_another_writer_then_keeps_one_reviewable_plan() {
        let fixture = SelectionFixture::new();
        let app_data = bridge_app_data_dir().unwrap();
        let conn = open_database(&app_data.join("music-library.sqlite3")).unwrap();
        conn.execute_batch("BEGIN IMMEDIATE").unwrap();
        let targets = fixture.targets.clone();
        let before: Vec<_> = targets
            .iter()
            .map(|target| fs::read(Path::new(&target.source_path).join("01.mp3")).unwrap())
            .collect();
        let mut attempts = 0;
        let request = PreviewSelectionRequest { targets };
        // Keep the real writer lock until the retry engine observes SQLITE_BUSY.
        // Progress files are advisory and can be missed; elapsed time is not
        // evidence that the first preview attempt has finished on every OS.
        let result = retry_preview_database_busy(4, |attempt| {
            attempts += 1;
            if attempt == 1 {
                conn.execute_batch("ROLLBACK")?;
            }
            preview_selection_once(
                &app_data,
                &request,
                &mut BridgeProgressReporter::disabled("previewSelection"),
            )
        });
        if !conn.is_autocommit() {
            conn.execute_batch("ROLLBACK").unwrap();
        }
        let preview = result.unwrap();
        assert_eq!(attempts, 2, "a real busy failure must precede recovery");
        assert_eq!(preview["albumCount"], 6);
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM import_sessions", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM tracks", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        for (target, original) in fixture.targets.iter().zip(before) {
            assert_eq!(
                fs::read(Path::new(&target.source_path).join("01.mp3")).unwrap(),
                original
            );
        }
        fixture
            .apply(&preview)
            .expect("reviewed preview remains applicable");
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM tracks", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            6
        );
    }

    struct SelectionFixture {
        temp: tempfile::TempDir,
        targets: Vec<SelectionTarget>,
        previous_roots: Vec<(&'static str, Option<std::ffi::OsString>)>,
    }

    impl SelectionFixture {
        fn new() -> Self {
            let temp = tempdir().unwrap();
            let mut previous_roots = vec![(APP_DATA_OVERRIDE, std::env::var_os(APP_DATA_OVERRIDE))];
            std::env::set_var(APP_DATA_OVERRIDE, temp.path());
            for (index, variable) in [
                GENERAL_ROOT_OVERRIDE,
                SCORES_ROOT_OVERRIDE,
                SYNTHWAVE_ROOT_OVERRIDE,
            ]
            .into_iter()
            .enumerate()
            {
                let root = temp.path().join(format!("library-{index}"));
                fs::create_dir(&root).unwrap();
                previous_roots.push((variable, std::env::var_os(variable)));
                std::env::set_var(variable, root);
            }
            let targets = (0..6)
                .map(|index| Self::write_album(temp.path(), index))
                .collect();
            Self {
                temp,
                targets,
                previous_roots,
            }
        }

        fn write_album(temp: &Path, index: usize) -> SelectionTarget {
            use id3::TagLike;
            let source = temp.join(format!("inbox-{index}/Album {index}"));
            fs::create_dir_all(&source).unwrap();
            let path = source.join("01.mp3");
            let mut audio = Vec::new();
            for _ in 0..40 {
                let mut frame = vec![0; 417];
                frame[..4].copy_from_slice(&[0xff, 0xfb, 0x90, 0x64]);
                audio.extend(frame);
            }
            fs::write(&path, audio).unwrap();
            let mut tags = id3::Tag::new();
            tags.set_artist("Batch Artist");
            tags.set_album_artist("Batch Artist");
            tags.set_album(format!("Album {index}"));
            tags.set_title("Track");
            tags.set_genre("Score");
            tags.set_year(2026);
            tags.set_track(1);
            tags.set_duration(1000);
            tags.write_to_path(&path, id3::Version::Id3v24).unwrap();
            SelectionTarget {
                source_path: display_path(&source),
                category: ["general", "scores", "synthwave"][index % 3].to_owned(),
                album_only: true,
            }
        }

        fn preview_targets(&self, targets: Vec<SelectionTarget>) -> Value {
            let app_data_dir = bridge_app_data_dir().unwrap();
            preview_selection(
                &app_data_dir,
                PreviewSelectionRequest { targets },
                &mut BridgeProgressReporter::disabled("previewSelection"),
            )
            .unwrap()
        }

        fn preview(&self) -> Value {
            // Match the bridge entry point: Windows temp paths can contain 8.3 aliases,
            // while the importer records the canonical snapshot path.
            let app_data_dir = bridge_app_data_dir().unwrap();
            preview_selection(
                &app_data_dir,
                PreviewSelectionRequest {
                    targets: self.targets.clone(),
                },
                &mut BridgeProgressReporter::disabled("previewSelection"),
            )
            .unwrap()
        }

        fn apply(&self, preview: &Value) -> Result<Value> {
            let app_data_dir = bridge_app_data_dir()?;
            apply_batch(
                &app_data_dir,
                ApplyBatchRequest {
                    plan_id: preview["planId"].as_str().unwrap().to_owned(),
                    session_id: preview["sessionId"].as_i64().unwrap(),
                },
                &mut BridgeProgressReporter::disabled("applyBatch"),
            )
        }
    }

    impl Drop for SelectionFixture {
        fn drop(&mut self) {
            for (variable, value) in &self.previous_roots {
                match value {
                    Some(value) => std::env::set_var(variable, value),
                    None => std::env::remove_var(variable),
                }
            }
        }
    }

    #[test]
    fn committed_batch_recovers_quality_and_all_six_covers_without_another_import() {
        let fixture = SelectionFixture::new();
        use id3::TagLike;
        let app_data = bridge_app_data_dir().unwrap();
        let archive = fixture.temp.path().join("covers-archive");
        fs::create_dir(&archive).unwrap();
        let conn = open_database(&app_data.join("music-library.sqlite3")).unwrap();
        conn.execute(
            "UPDATE app_settings SET cover_source_path=?1",
            [archive.to_str().unwrap()],
        )
        .unwrap();
        let mut cover = std::io::Cursor::new(Vec::new());
        image::RgbImage::new(8, 8)
            .write_to(&mut cover, image::ImageFormat::Jpeg)
            .unwrap();
        let cover = cover.into_inner();
        let mut originals = Vec::new();
        for target in &fixture.targets {
            let path = Path::new(&target.source_path).join("01.mp3");
            let mut tag = id3::Tag::read_from_path(&path).unwrap();
            tag.add_frame(id3::frame::Picture {
                mime_type: "image/jpeg".into(),
                picture_type: id3::frame::PictureType::CoverFront,
                description: String::new(),
                data: cover.clone(),
            });
            tag.write_to_path(&path, id3::Version::Id3v24).unwrap();
            originals.push(fs::read(path).unwrap());
        }
        let preview = fixture.preview();
        assert!(repair_committed_batch(
            &app_data,
            ApplyBatchRequest {
                plan_id: preview["planId"].as_str().unwrap().into(),
                session_id: preview["sessionId"].as_i64().unwrap()
            },
            &mut BridgeProgressReporter::disabled("repairBatch")
        )
        .is_err());
        let receipt = fixture.apply(&preview).unwrap();
        assert_eq!(receipt["coverImportStatus"], "completed");
        let directory = plan_directory(&app_data, preview["planId"].as_str().unwrap()).unwrap();
        // Simulate a crash/old release after the catalog commit: neither source
        // folders nor the staging snapshot are needed to recover these steps.
        conn.execute_batch("DELETE FROM album_covers; DELETE FROM music_doctor_track_quality; DELETE FROM music_doctor_album_quality;").unwrap();
        fs::remove_file(directory.join("postcommit.json")).unwrap();
        for entry in fs::read_dir(&archive).unwrap() {
            fs::remove_file(entry.unwrap().path()).unwrap();
        }
        let stored: StoredPlan =
            serde_json::from_slice(&fs::read(directory.join("plan.json")).unwrap()).unwrap();
        let quality = committed_quality(&stored, &directory).unwrap();
        let worker = open_database(&app_data.join("music-library.sqlite3")).unwrap();
        worker.busy_timeout(Duration::from_millis(5)).unwrap();
        conn.execute_batch("BEGIN IMMEDIATE").unwrap();
        let mut attempts = 0;
        retry_postcommit_database_busy(|attempt| {
            attempts += 1;
            if attempt == 1 {
                conn.execute_batch("ROLLBACK")?;
            }
            music_doctor::cache_aurora_intake_quality(&worker, &quality)
        })
        .unwrap();
        assert_eq!(
            attempts, 2,
            "quality caching must wait for a real writer before reading"
        );
        let repaired = repair_committed_batch(
            &app_data,
            ApplyBatchRequest {
                plan_id: preview["planId"].as_str().unwrap().into(),
                session_id: preview["sessionId"].as_i64().unwrap(),
            },
            &mut BridgeProgressReporter::disabled("repairBatch"),
        )
        .unwrap();
        assert_eq!(repaired["coverImportStatus"], "completed");
        assert_eq!(repaired["warnings"], json!([]));
        assert_eq!(repaired["importRunId"], receipt["importRunId"]);
        for (sql, count) in [
            ("SELECT COUNT(*) FROM album_covers", 6),
            ("SELECT COUNT(*) FROM music_doctor_track_quality", 6),
            ("SELECT COUNT(*) FROM music_doctor_album_quality", 6),
            ("SELECT COUNT(*) FROM database_backups", 1),
            ("SELECT COUNT(*) FROM import_runs", 1),
        ] {
            assert_eq!(
                conn.query_row(sql, [], |row| row.get::<_, i64>(0)).unwrap(),
                count,
                "{sql}"
            );
        }
        for (album, original) in receipt["albums"].as_array().unwrap().iter().zip(originals) {
            assert_eq!(
                fs::read(Path::new(album["destinationPath"].as_str().unwrap()).join("01.mp3"))
                    .unwrap(),
                original
            );
        }
        // A persisted partial state also recovers during a later preview.
        atomic_write_json(
            &directory.join("postcommit.json"),
            &PostcommitState {
                quality_cached: true,
                covers_archived: false,
                abandoned: None,
            },
        )
        .unwrap();
        cleanup_abandoned_bridge_plans(&conn, &app_data).unwrap();
        assert!(load_postcommit_state(&directory).unwrap().covers_archived);
        assert_eq!(
            fixture.apply(&preview).unwrap()["coverImportStatus"],
            "completed"
        );
        atomic_write_json(
            &directory.join("postcommit.json"),
            &PostcommitState::default(),
        )
        .unwrap();
        let changed =
            Path::new(receipt["albums"][0]["destinationPath"].as_str().unwrap()).join("01.mp3");
        let mut bytes = fs::read(&changed).unwrap();
        bytes.push(1);
        fs::write(changed, bytes).unwrap();
        let rejected = repair_committed_batch(
            &app_data,
            ApplyBatchRequest {
                plan_id: preview["planId"].as_str().unwrap().into(),
                session_id: preview["sessionId"].as_i64().unwrap(),
            },
            &mut BridgeProgressReporter::disabled("repairBatch"),
        )
        .unwrap();
        assert_eq!(rejected["coverImportStatus"], "pending");
        assert!(rejected["warnings"][0]
            .as_str()
            .unwrap()
            .contains("album changed"));
        // A changed album never matches again, so later previews skip this import.
        let state = load_postcommit_state(&directory).unwrap();
        assert!(state.abandoned.is_some() && state.finished());
    }

    #[test]
    fn postcommit_retry_waits_for_a_real_writer_and_never_retries_permanent_errors() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("database.sqlite3");
        let writer = open_database(&path).unwrap();
        let worker = open_database(&path).unwrap();
        worker.busy_timeout(Duration::from_millis(5)).unwrap();
        writer.execute_batch("BEGIN IMMEDIATE").unwrap();
        let mut attempts = 0;
        retry_postcommit_database_busy(|attempt| {
            attempts += 1;
            if attempt == 1 {
                writer.execute_batch("ROLLBACK")?;
            }
            worker.execute_batch("BEGIN IMMEDIATE; ROLLBACK;")?;
            Ok(())
        })
        .unwrap();
        assert_eq!(attempts, 2);
        for code in [
            rusqlite::ffi::SQLITE_BUSY,
            rusqlite::ffi::SQLITE_LOCKED,
            rusqlite::ffi::SQLITE_READONLY,
            rusqlite::ffi::SQLITE_CONSTRAINT,
            rusqlite::ffi::SQLITE_CORRUPT,
        ] {
            let mut attempts = 0;
            let result: Result<()> = retry_postcommit_database_busy(|_| {
                attempts += 1;
                Err(rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None).into())
            });
            assert!(result.is_err());
            assert_eq!(
                attempts,
                if matches!(
                    code,
                    rusqlite::ffi::SQLITE_BUSY | rusqlite::ffi::SQLITE_LOCKED
                ) {
                    4
                } else {
                    1
                }
            );
        }
    }

    #[test]
    fn batch_intake_accepts_display_artist_without_performer_tag() {
        use id3::TagLike;
        let fixture = SelectionFixture::new();
        let target = &fixture.targets[0];
        let source = Path::new(&target.source_path);
        let path = source.join("01.mp3");
        let mut tags = id3::Tag::read_from_path(&path).unwrap();
        tags.remove("TPE1");
        tags.set_album_artist("Various Artists");
        tags.set_title("Pig Vomit");
        tags.add_frame(id3::frame::ExtendedText {
            description: "DISPLAY ARTIST".to_owned(),
            value: "[dialogue]".to_owned(),
        });
        tags.write_to_path(&path, id3::Version::Id3v24).unwrap();
        let original = fs::read(&path).unwrap();
        let preview = preview_batch(
            &bridge_app_data_dir().unwrap(),
            PreviewBatchRequest {
                source_path: display_path(source.parent().unwrap()),
                category: target.category.clone(),
            },
            &mut BridgeProgressReporter::disabled("previewBatch"),
        )
        .expect("folder-wide preview accepts the Aurora display artist");
        assert_eq!(preview["albumCount"], 1);
        assert_eq!(fs::read(&path).unwrap(), original);

        let receipt = fixture
            .apply(&preview)
            .expect("apply display-artist intake");
        let conn = open_database(&fixture.temp.path().join("music-library.sqlite3")).unwrap();
        let credit: (String, String, String) = conn
            .query_row(
                "SELECT display_artist, album_artist_display, title FROM tracks",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(
            credit,
            (
                "[dialogue]".to_owned(),
                "Various Artists".to_owned(),
                "Pig Vomit".to_owned()
            )
        );
        let destination = Path::new(receipt["albums"][0]["destinationPath"].as_str().unwrap());
        assert_eq!(fs::read(destination.join("01.mp3")).unwrap(), original);
        assert!(!source.exists());
    }

    #[test]
    fn selected_batch_six_albums_use_one_backup_and_one_commit_across_roots() {
        let fixture = SelectionFixture::new();
        let preview = fixture.preview();
        assert_eq!(preview["albumCount"], 6);
        assert_eq!(preview["category"]["id"], "mixed");
        let receipt = fixture.apply(&preview).expect("whole batch apply");
        assert_eq!(receipt["albumCount"], 6);
        assert_eq!(receipt["movedAlbumCount"], 6);
        let conn = open_database(&fixture.temp.path().join("music-library.sqlite3")).unwrap();
        for (sql, expected) in [
            ("SELECT COUNT(*) FROM database_backups", 1),
            (
                "SELECT COUNT(*) FROM import_runs WHERE status='completed'",
                1,
            ),
            ("SELECT COUNT(*) FROM albums", 6),
            ("SELECT COUNT(*) FROM tracks", 6),
        ] {
            assert_eq!(
                conn.query_row(sql, [], |row| row.get::<_, i64>(0)).unwrap(),
                expected,
                "{sql}"
            );
        }
        assert_eq!(
            fs::read_dir(fixture.temp.path().join("backups"))
                .unwrap()
                .count(),
            1
        );
        let backup = open_database(Path::new(receipt["backupPath"].as_str().unwrap())).unwrap();
        assert_eq!(
            backup
                .query_row("SELECT COUNT(*) FROM albums", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        for target in &fixture.targets {
            assert!(!Path::new(&target.source_path).exists());
        }
        for album in receipt["albums"].as_array().unwrap() {
            assert!(Path::new(album["destinationPath"].as_str().unwrap())
                .join("01.mp3")
                .is_file());
        }
        let replay = fixture
            .apply(&preview)
            .expect("idempotent committed replay");
        assert_eq!(replay["importRunId"], receipt["importRunId"]);
        drop(backup);
        assert_eq!(
            fs::read_dir(fixture.temp.path().join("backups"))
                .unwrap()
                .count(),
            1
        );
    }

    #[test]
    fn adding_a_seventh_album_keeps_every_existing_row_and_defers_smart_playlists() {
        let fixture = SelectionFixture::new();
        let first = fixture.preview();
        fixture.apply(&first).expect("first batch");
        let app_data = bridge_app_data_dir().unwrap();
        let database = app_data.join("music-library.sqlite3");
        let conn = open_database(&database).unwrap();
        // A marker from the first import is consumed before the second one.
        assert!(db::smart_playlist_refresh_pending(&app_data));
        fs::remove_file(app_data.join(BRIDGE_DIRECTORY).join("pending-smart-playlist-refresh.json"))
            .unwrap();
        let ids = |sql: &str| -> Vec<(String, i64)> {
            conn.prepare(sql)
                .unwrap()
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };
        let tracks_before = ids("SELECT file_path || filename, id FROM tracks ORDER BY id");
        assert_eq!(tracks_before.len(), 6);

        let seventh = SelectionFixture::write_album(fixture.temp.path(), 6);
        let preview = fixture.preview_targets(vec![seventh]);
        // The preview of a pure addition stages and writes only the new album's rows.
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM import_stage_tracks", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            1
        );
        let snapshot = app_data.join("album-folder-imports").join(format!(
            "album-folder-batch-{}.tsv",
            preview["planId"].as_str().unwrap()
        ));
        assert_eq!(fs::read_to_string(snapshot).unwrap().lines().count(), 2);
        assert_eq!(preview["albumCount"], 1);
        assert_eq!(preview["delta"]["addedTracks"], 1);
        assert_eq!(preview["delta"]["removedTracks"], 0);
        assert_eq!(preview["delta"]["removedAlbums"], 0);
        assert_eq!(preview["canApply"], true);
        let receipt = fixture.apply(&preview).expect("incremental second batch");
        assert_eq!(receipt["albumCount"], 1);

        // Existing rows keep their identity; only the new album was inserted.
        let tracks_after = ids("SELECT file_path || filename, id FROM tracks ORDER BY id");
        assert_eq!(tracks_after.len(), 7);
        assert_eq!(&tracks_after[..6], &tracks_before[..]);
        for (sql, expected) in [
            ("SELECT COUNT(*) FROM albums", 7),
            ("SELECT COUNT(*) FROM raw_tracks", 7),
            ("SELECT COUNT(*) FROM import_runs WHERE status='completed'", 2),
            ("SELECT COUNT(*) FROM import_stage_tracks", 0),
            ("SELECT COUNT(*) FROM track_search_fts", 7),
            ("SELECT COUNT(*) FROM album_search_fts", 7),
            (
                "SELECT COUNT(*) FROM track_search_fts WHERE track_search_fts MATCH 'album : \"Album 6\"'",
                1,
            ),
            (
                "SELECT COUNT(*) FROM library_updates WHERE import_run_id = (SELECT MAX(id) FROM import_runs)",
                1,
            ),
        ] {
            assert_eq!(
                conn.query_row(sql, [], |row| row.get::<_, i64>(0)).unwrap(),
                expected,
                "{sql}"
            );
        }
        // Smart playlists refresh later, not while Aurora waits.
        assert!(db::smart_playlist_refresh_pending(&app_data));
        // The detached helper's work: it refreshes them without the desktop app and clears
        // the marker, and running it again with nothing pending is harmless.
        drop(conn);
        // While an Aurora request holds the workflow lock, the helper does not write: it
        // holds the maintenance lock, so requests that arrive meanwhile wait for it.
        let request = BridgeProcessLock::try_acquire(&app_data).unwrap();
        let helper = std::thread::spawn(run_deferred_maintenance);
        std::thread::sleep(Duration::from_millis(700));
        assert!(db::smart_playlist_refresh_pending(&app_data));
        assert!(chart_rematch_running(&app_data));
        drop(request);
        helper.join().unwrap().expect("deferred maintenance");
        assert!(!db::smart_playlist_refresh_pending(&app_data));
        assert!(!chart_rematch_running(&app_data));
        run_deferred_maintenance().expect("nothing left to refresh");
    }

    #[test]
    fn catalog_edit_after_an_additions_only_preview_is_refused_without_changes() {
        let fixture = SelectionFixture::new();
        let first = fixture.preview();
        fixture.apply(&first).expect("first batch");
        let database = bridge_app_data_dir()
            .unwrap()
            .join("music-library.sqlite3");
        let conn = open_database(&database).unwrap();
        let seventh = SelectionFixture::write_album(fixture.temp.path(), 6);
        let source = PathBuf::from(&seventh.source_path);
        let preview = fixture.preview_targets(vec![seventh]);

        // The existing catalog changes after the review. The preview staged none of it, so
        // only the catalog fingerprint can notice; the apply must refuse and change nothing.
        conn.execute("UPDATE tracks SET title = 'Edited after review'", [])
            .unwrap();
        assert!(fixture.apply(&preview).is_err());
        for (sql, expected) in [
            ("SELECT COUNT(*) FROM tracks", 6),
            ("SELECT COUNT(*) FROM albums", 6),
            ("SELECT COUNT(*) FROM import_runs WHERE status='completed'", 1),
        ] {
            assert_eq!(
                conn.query_row(sql, [], |row| row.get::<_, i64>(0)).unwrap(),
                expected,
                "{sql}"
            );
        }
        assert!(source.join("01.mp3").is_file(), "the source must remain");
    }

    #[test]
    fn catalog_conflict_is_retryable_only_after_verified_destination_compensation() {
        for mutation in 0..3 {
            let changed_destination = mutation != 0;
            let fixture = SelectionFixture::new();
            let preview = fixture.preview();
            let directory = plan_directory(
                &bridge_app_data_dir().unwrap(),
                preview["planId"].as_str().unwrap(),
            )
            .unwrap();
            let plan: StoredPlan =
                serde_json::from_slice(&fs::read(directory.join("plan.json")).unwrap()).unwrap();
            let published = stage_and_publish(&plan, None).unwrap();
            let destination = Path::new(&plan.albums[0].destination_path);
            if mutation == 1 {
                fs::write(destination.join("01.mp3"), b"externally changed copy").unwrap();
            } else if mutation == 2 {
                fs::remove_file(destination.join(STAGING_OWNER_FILE)).unwrap();
            }
            let journal = directory.join("apply-journal.json");
            write_apply_journal(&journal, &plan.plan_id, "published").unwrap();
            let error = compensate_precommit(
                anyhow::Error::new(folder_sync::PreparedCatalogChanged)
                    .context("The catalog apply failed; sources remain"),
                &published,
                Path::new(&plan.destination_root),
                &journal,
            );
            assert_eq!(
                bridge_error_code(&error),
                if changed_destination {
                    "transferFailed"
                } else {
                    "stalePlan"
                }
            );
            assert_eq!(destination.exists(), changed_destination);
            assert_eq!(journal.exists(), changed_destination);
            for target in &fixture.targets {
                assert!(Path::new(&target.source_path).join("01.mp3").is_file());
            }
        }

        let ambiguous = anyhow::Error::new(folder_sync::PreparedCatalogChanged)
            .context("Could not verify the catalog commit outcome; published destinations and sources were retained for retry");
        assert_ne!(bridge_error_code(&ambiguous), "stalePlan");
        let permanent =
            anyhow!("injected catalog failure").context(PrecommitCompensation::Verified);
        assert_ne!(bridge_error_code(&permanent), "stalePlan");
    }

    #[test]
    fn selected_batch_database_failure_rolls_back_every_album_and_preserves_sources() {
        let fixture = SelectionFixture::new();
        let preview = fixture.preview();
        let conn = open_database(&fixture.temp.path().join("music-library.sqlite3")).unwrap();
        conn.execute_batch("CREATE TRIGGER reject_batch_album BEFORE INSERT ON tracks WHEN NEW.album = 'Album 4' BEGIN SELECT RAISE(ABORT, 'injected batch failure'); END;").unwrap();
        let error = fixture
            .apply(&preview)
            .expect_err("injected catalog failure");
        assert!(
            format!("{error:#}").contains("injected batch failure"),
            "{error:#}"
        );
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM tracks", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM albums", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM import_runs WHERE status='completed'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            0
        );
        assert_eq!(
            fs::read_dir(fixture.temp.path().join("backups"))
                .unwrap()
                .count(),
            1
        );
        for target in &fixture.targets {
            assert!(Path::new(&target.source_path).join("01.mp3").is_file());
        }
        for album in preview["albums"].as_array().unwrap() {
            assert!(!Path::new(album["destinationPath"].as_str().unwrap()).exists());
        }
    }

    #[test]
    fn selected_batch_rejects_duplicate_sources_destinations_and_nested_selections() {
        let fixture = SelectionFixture::new();
        let first = fixture.targets[0].clone();
        assert!(resolve_selection_inputs(&[first.clone(), first.clone()]).is_err());
        let duplicate = fixture.temp.path().join("elsewhere/Album 0");
        fs::create_dir_all(&duplicate).unwrap();
        fs::copy(
            Path::new(&first.source_path).join("01.mp3"),
            duplicate.join("01.mp3"),
        )
        .unwrap();
        let second = SelectionTarget {
            source_path: display_path(&duplicate),
            ..first.clone()
        };
        assert!(resolve_selection_inputs(&[first.clone(), second]).is_err());
        let parent = SelectionTarget {
            source_path: display_path(Path::new(&first.source_path).parent().unwrap()),
            ..first.clone()
        };
        assert!(resolve_selection_inputs(&[parent.clone()]).is_err());
        assert!(resolve_selection_inputs(&[
            first,
            SelectionTarget {
                album_only: false,
                ..parent
            }
        ])
        .is_err());
    }

    #[test]
    fn selected_batch_unchanged_replacements_keep_review_and_recovery() {
        let fixture = SelectionFixture::new();
        let first = fixture.apply(&fixture.preview()).unwrap();
        let originals = first["albums"]
            .as_array()
            .unwrap()
            .iter()
            .map(|album| {
                let source = Path::new(album["sourcePath"].as_str().unwrap());
                let destination = Path::new(album["destinationPath"].as_str().unwrap());
                fs::create_dir_all(source).unwrap();
                let bytes = fs::read(destination.join("01.mp3")).unwrap();
                fs::write(source.join("01.mp3"), &bytes).unwrap();
                bytes
            })
            .collect::<Vec<_>>();
        let target = &fixture.targets[0];
        fs::write(
            Path::new(&target.source_path).join("readme.txt"),
            b"New sidecar",
        )
        .unwrap();
        let single = preview_batch(
            &bridge_app_data_dir().unwrap(),
            PreviewBatchRequest {
                source_path: display_path(Path::new(&target.source_path).parent().unwrap()),
                category: target.category.clone(),
            },
            &mut BridgeProgressReporter::disabled("previewBatch"),
        )
        .unwrap();
        assert_eq!(single["albumCount"], 1);
        assert_eq!(single["delta"]["changedAlbums"], 0);
        assert_eq!(single["albums"][0]["action"], "replace");
        assert_eq!(single["albums"][0]["identicalTrackFiles"], true);
        let preview = fixture.preview();
        assert_eq!(preview["delta"]["addedAlbums"], 0);
        assert_eq!(preview["delta"]["changedAlbums"], 0);
        assert_eq!(preview["delta"]["changedTracks"], 0);
        assert_eq!(preview["canApply"], true);
        assert!(preview["albums"].as_array().unwrap().iter().all(|album| {
            album["action"] == "replace"
                && album["existingTrackCount"] == 1
                && album["identicalTrackFiles"] == true
        }));
        let receipt = fixture.apply(&preview).unwrap();
        for (index, album) in receipt["albums"].as_array().unwrap().iter().enumerate() {
            let recovery = Path::new(album["recoveryPath"].as_str().unwrap());
            let destination = Path::new(album["destinationPath"].as_str().unwrap());
            assert_eq!(fs::read(recovery.join("01.mp3")).unwrap(), originals[index]);
            assert_eq!(
                fs::read(destination.join("01.mp3")).unwrap(),
                originals[index]
            );
            assert!(!Path::new(album["sourcePath"].as_str().unwrap()).exists());
        }
    }

    #[test]
    fn different_audio_with_unchanged_catalog_metadata_still_previews_and_recovers() {
        let fixture = SelectionFixture::new();
        let request = PreviewSelectionRequest {
            targets: fixture.targets[..1].to_vec(),
        };
        let app_data_dir = bridge_app_data_dir().unwrap();
        let initial = preview_selection(
            &app_data_dir,
            PreviewSelectionRequest {
                targets: request.targets.clone(),
            },
            &mut BridgeProgressReporter::disabled("previewSelection"),
        )
        .unwrap();
        let first = fixture.apply(&initial).unwrap();
        let source = Path::new(&fixture.targets[0].source_path);
        let destination = Path::new(first["albums"][0]["destinationPath"].as_str().unwrap());
        let original = fs::read(destination.join("01.mp3")).unwrap();
        let mut incoming = original.clone();
        *incoming.last_mut().unwrap() ^= 1;
        fs::create_dir_all(source).unwrap();
        fs::write(source.join("01.mp3"), &incoming).unwrap();
        let preview = preview_selection(
            &app_data_dir,
            request,
            &mut BridgeProgressReporter::disabled("previewSelection"),
        )
        .unwrap();
        assert_eq!(preview["delta"]["changedAlbums"], 0);
        assert_eq!(preview["delta"]["changedTracks"], 0);
        assert_eq!(preview["albums"][0]["identicalTrackFiles"], false);
        let receipt = fixture.apply(&preview).unwrap();
        let recovery = Path::new(receipt["albums"][0]["recoveryPath"].as_str().unwrap());
        assert_eq!(fs::read(recovery.join("01.mp3")).unwrap(), original);
        assert_eq!(fs::read(destination.join("01.mp3")).unwrap(), incoming);
        assert!(!source.exists());
        let replay = fixture.apply(&preview).unwrap();
        assert_eq!(replay["importRunId"], receipt["importRunId"]);
    }

    #[test]
    fn selected_batch_mixes_additions_and_changed_and_unchanged_replacements() {
        use id3::TagLike;
        let fixture = SelectionFixture::new();
        let initial = preview_selection(
            &bridge_app_data_dir().unwrap(),
            PreviewSelectionRequest {
                targets: fixture.targets[..3].to_vec(),
            },
            &mut BridgeProgressReporter::disabled("previewSelection"),
        )
        .unwrap();
        let first = fixture.apply(&initial).unwrap();
        for (index, album) in first["albums"].as_array().unwrap().iter().enumerate() {
            let source = Path::new(album["sourcePath"].as_str().unwrap());
            let destination = Path::new(album["destinationPath"].as_str().unwrap());
            fs::create_dir_all(source).unwrap();
            fs::copy(destination.join("01.mp3"), source.join("01.mp3")).unwrap();
            if index == 1 {
                let mut tags = id3::Tag::read_from_path(source.join("01.mp3")).unwrap();
                tags.set_title("Corrected track title");
                tags.write_to_path(source.join("01.mp3"), id3::Version::Id3v24)
                    .unwrap();
            } else if index == 2 {
                fs::copy(source.join("01.mp3"), source.join("02.mp3")).unwrap();
                let mut tags = id3::Tag::read_from_path(source.join("02.mp3")).unwrap();
                tags.set_title("Bonus track");
                tags.set_track(2);
                tags.write_to_path(source.join("02.mp3"), id3::Version::Id3v24)
                    .unwrap();
            }
        }
        let preview = fixture.preview();
        assert_eq!(preview["albumCount"], 6);
        assert_eq!(preview["delta"]["addedAlbums"], 3);
        assert_eq!(preview["delta"]["changedAlbums"], 1);
        assert_eq!(preview["delta"]["addedTracks"], 4);
        assert_eq!(preview["delta"]["changedTracks"], 1);
        assert_eq!(preview["albums"][0]["identicalTrackFiles"], true);
        assert_eq!(preview["albums"][1]["identicalTrackFiles"], false);
        assert_eq!(preview["albums"][2]["identicalTrackFiles"], false);
        let receipt = fixture.apply(&preview).unwrap();
        assert_eq!(receipt["albumCount"], 6);
        assert_eq!(receipt["movedAlbumCount"], 6);
        let conn = open_database(&fixture.temp.path().join("music-library.sqlite3")).unwrap();
        let title: String = conn
            .query_row(
                "SELECT title FROM tracks WHERE album = 'Album 1'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(title, "Corrected track title");
        assert_eq!(
            conn.query_row(
                "SELECT total_tracks FROM albums WHERE album = 'Album 2'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            2
        );
    }

    #[test]
    fn unchanged_replacement_does_not_allow_an_unrelated_album_delta() {
        let fixture = SelectionFixture::new();
        let initial = preview_selection(
            &bridge_app_data_dir().unwrap(),
            PreviewSelectionRequest {
                targets: fixture.targets[..2].to_vec(),
            },
            &mut BridgeProgressReporter::disabled("previewSelection"),
        )
        .unwrap();
        let first = fixture.apply(&initial).unwrap();
        let album = &first["albums"][0];
        let source = Path::new(album["sourcePath"].as_str().unwrap());
        let destination = Path::new(album["destinationPath"].as_str().unwrap());
        fs::create_dir_all(source).unwrap();
        fs::copy(destination.join("01.mp3"), source.join("01.mp3")).unwrap();
        let app_data_dir = bridge_app_data_dir().unwrap();
        let conn = open_database(&app_data_dir.join("music-library.sqlite3")).unwrap();
        conn.execute(
            "UPDATE albums SET total_seconds = total_seconds + 1 WHERE album = 'Album 1'",
            [],
        )
        .unwrap();
        let error = preview_selection(
            &app_data_dir,
            PreviewSelectionRequest {
                targets: vec![fixture.targets[0].clone(), fixture.targets[2].clone()],
            },
            &mut BridgeProgressReporter::disabled("previewSelection"),
        )
        .unwrap_err();
        assert!(error.to_string().contains("+1/~1/-0 albums"), "{error:#}");
        assert!(source.join("01.mp3").exists());
        assert!(destination.join("01.mp3").exists());
        assert_eq!(
            conn.query_row(
                "SELECT total_seconds FROM albums WHERE album = 'Album 1'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            2
        );
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM import_sessions WHERE status = 'ready'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            0
        );
        assert!(!fs::read_dir(app_data_dir.join("album-folder-imports"))
            .unwrap()
            .any(|entry| entry
                .unwrap()
                .path()
                .extension()
                .is_some_and(|ext| ext == "tsv")));
    }

    #[test]
    fn selected_batch_replacements_preserve_originals_in_each_destination_root() {
        use id3::TagLike;
        let fixture = SelectionFixture::new();
        let first = fixture.apply(&fixture.preview()).unwrap();
        let albums = first["albums"].as_array().unwrap();
        let mut originals = Vec::new();
        for album in albums {
            let source = Path::new(album["sourcePath"].as_str().unwrap());
            let destination = Path::new(album["destinationPath"].as_str().unwrap());
            let old = fs::read(destination.join("01.mp3")).unwrap();
            originals.push(old.clone());
            fs::create_dir_all(source).unwrap();
            fs::write(source.join("01.mp3"), old).unwrap();
            let mut tags = id3::Tag::read_from_path(source.join("01.mp3")).unwrap();
            tags.set_title("Replacement track");
            tags.write_to_path(source.join("01.mp3"), id3::Version::Id3v24)
                .unwrap();
            fs::copy(source.join("01.mp3"), source.join("02.mp3")).unwrap();
            tags.set_title("Bonus track");
            tags.set_track(2);
            tags.write_to_path(source.join("02.mp3"), id3::Version::Id3v24)
                .unwrap();
        }
        let preview = fixture.preview();
        assert!(preview["albums"]
            .as_array()
            .unwrap()
            .iter()
            .all(|album| album["action"] == "replace"));
        let receipt = fixture.apply(&preview).unwrap();
        for (index, album) in receipt["albums"].as_array().unwrap().iter().enumerate() {
            let recovery = Path::new(album["recoveryPath"].as_str().unwrap());
            let destination = Path::new(album["destinationPath"].as_str().unwrap());
            assert_eq!(recovery.parent(), destination.parent());
            assert_eq!(fs::read(recovery.join("01.mp3")).unwrap(), originals[index]);
            assert_eq!(
                id3::Tag::read_from_path(destination.join("01.mp3"))
                    .unwrap()
                    .title(),
                Some("Replacement track")
            );
        }
        let conn = open_database(&fixture.temp.path().join("music-library.sqlite3")).unwrap();
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM database_backups", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM albums", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            6
        );
    }
    // macOS's default /var temporary directory is a symlink. These tests
    // exercise deliberate rejection of linked parents, so use its real path.
    fn tempdir() -> std::io::Result<tempfile::TempDir> {
        #[cfg(target_os = "macos")]
        {
            tempfile::tempdir_in(std::env::temp_dir().canonicalize()?)
        }
        #[cfg(not(target_os = "macos"))]
        {
            tempfile::tempdir()
        }
    }

    fn test_plan(root: &Path, source: &Path, destinations: &[&str]) -> StoredPlan {
        let albums = destinations
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let album_source = source.join(format!("Album {index}"));
                fs::create_dir_all(album_source.join("Disc 2")).expect("source directories");
                fs::write(album_source.join("01.mp3"), [0_u8, 1, 2, 3]).expect("track");
                fs::write(album_source.join("Disc 2").join("02.mp3"), [4_u8, 5, 6])
                    .expect("disc track");
                fs::write(album_source.join("cover.jpg"), [7_u8, 8]).expect("cover");
                StoredAlbum {
                    source_path: display_path(&album_source),
                    destination_path: display_path(&root.join(name)),
                    artist: "Artist".to_owned(),
                    album: format!("Album {index}"),
                    year: "2026".to_owned(),
                    track_count: 2,
                    action: BatchAlbumAction::Add,
                    existing_track_count: 0,
                    matched_track_count: 0,
                    existing_rated_track_count: 0,
                    existing_loved_track_count: 0,
                    inventory: inventory_folder(&album_source).expect("inventory"),
                    existing_inventory: None,
                }
            })
            .collect();
        StoredPlan {
            format_version: PLAN_FORMAT_VERSION,
            removal_scope: None,
            plan_id: "0123456789abcdef01234567".to_owned(),
            session_id: 1,
            expected_changed_albums: None,
            source_path: display_path(source),
            category: "scores".to_owned(),
            category_label: "Movie / TV / game music".to_owned(),
            destination_root: display_path(root),
            snapshot_path: "snapshot.tsv".to_owned(),
            destination_roots: Default::default(),
            operation: PlanOperation::Intake,
            albums,
        }
    }

    #[test]
    fn sync_request_uses_bounded_deduplicated_absolute_library_folders() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let album = root.join("Album");
        let outside = temp.path().join("outside");
        fs::create_dir_all(&album).expect("album folder");
        fs::create_dir(&outside).expect("outside folder");
        let root = root.canonicalize().expect("canonical root");
        let album = album.canonicalize().expect("canonical album");

        let request: SyncExistingFoldersRequest = serde_json::from_value(json!({
            "folderPaths": [display_path(&album), display_path(&album)]
        }))
        .expect("sync request");
        assert!(request.changed_file_paths.is_empty());
        let folders = canonicalize_sync_folder_paths(request.folder_paths, &[root])
            .expect("deduplicated folders");
        assert_eq!(folders, vec![album]);

        let relative = canonicalize_sync_folder_paths(vec!["Album".to_owned()], &folders)
            .expect_err("relative path");
        assert!(relative.to_string().contains("absolute"));
        let outside = canonicalize_sync_folder_paths(
            vec![display_path(
                &outside.canonicalize().expect("canonical outside"),
            )],
            &folders,
        )
        .expect_err("outside path");
        assert!(outside.to_string().contains("outside every configured"));
    }

    #[test]
    fn sync_request_accepts_additive_changed_file_paths_without_a_protocol_bump() {
        let request: SyncExistingFoldersRequest = serde_json::from_value(json!({
            "folderPaths": [r"G:\Scores\Album"],
            "changedFilePaths": [r"G:\Scores\Album\01.mp3"]
        }))
        .expect("additive exact-file request");

        assert_eq!(request.folder_paths, vec![r"G:\Scores\Album"]);
        assert_eq!(request.changed_file_paths, vec![r"G:\Scores\Album\01.mp3"]);
        assert_eq!(PROTOCOL_VERSION, 1);
    }

    #[test]
    fn changed_file_target_is_canonical_regular_mp3_inside_the_requested_folder() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let album = root.join("Album");
        let outside = temp.path().join("outside.mp3");
        fs::create_dir_all(&album).expect("album folder");
        let target = album.join("01.mp3");
        fs::write(&target, b"mp3").expect("target mp3");
        fs::write(&outside, b"outside").expect("outside mp3");
        let root = root.canonicalize().expect("canonical root");
        let album = album.canonicalize().expect("canonical album");
        let target = target.canonicalize().expect("canonical target");

        let selected = canonicalize_changed_file_target(
            vec![display_path(&target), display_path(&target)],
            std::slice::from_ref(&album),
            std::slice::from_ref(&root),
        )
        .expect("valid exact-file target")
        .expect("one deduplicated target");
        assert_eq!(selected, (0, target));

        let relative = canonicalize_changed_file_target(
            vec!["01.mp3".to_owned()],
            std::slice::from_ref(&album),
            std::slice::from_ref(&root),
        )
        .expect_err("relative target");
        assert!(relative.to_string().contains("absolute"));
        let outside = canonicalize_changed_file_target(
            vec![display_path(
                &outside.canonicalize().expect("canonical outside"),
            )],
            std::slice::from_ref(&album),
            std::slice::from_ref(&root),
        )
        .expect_err("outside target");
        assert!(outside.to_string().contains("outside"));
        let non_mp3 = canonicalize_changed_file_target(
            vec![display_path(&album.join("cover.jpg"))],
            std::slice::from_ref(&album),
            std::slice::from_ref(&root),
        )
        .expect_err("non-MP3 target");
        assert!(non_mp3.to_string().contains("only accepts MP3"));
        assert!(canonicalize_changed_file_target(
            vec![display_path(&album.join("missing.mp3"))],
            std::slice::from_ref(&album),
            std::slice::from_ref(&root),
        )
        .expect("missing target falls back")
        .is_none());
    }

    #[test]
    fn sync_request_count_is_bounded_before_database_or_filesystem_work() {
        let temp = tempdir().expect("tempdir");
        let request = SyncExistingFoldersRequest {
            folder_paths: vec!["C:\\Music\\Album".to_owned(); MAX_SYNC_FOLDERS + 1],
            changed_file_paths: Vec::new(),
            deleted_file_paths: Vec::new(),
            reviewed_album: false,
        };

        let error = sync_existing_folders(temp.path(), request).expect_err("bounded request");

        assert!(error.to_string().contains("at most"));
        assert!(!temp.path().join("music-library.sqlite3").exists());
    }

    #[test]
    fn capabilities_advertise_existing_folder_sync() {
        let result = capabilities().expect("capabilities");
        assert_eq!(result["supports"]["syncExistingFolders"], true);
        assert_eq!(result["supports"]["targetedExistingFileSync"], true);
        assert_eq!(result["supports"]["defaultPopmRatingFallback"], true);
        assert_eq!(result["supports"]["serviceExistingFolderSync"], true);
        assert_eq!(result["supports"]["boundedExistingFolderSync"], true);
    }

    #[cfg(windows)]
    #[test]
    fn existing_folder_sync_matches_verbatim_paths_without_probing_the_parent_root() {
        let root = PathBuf::from(r"Z:\definitely-missing-music-library-root");
        let categories = [CategoryDefinition {
            id: "test",
            label: "Test music",
            root: root.clone(),
        }];
        let requested_paths =
            vec![r"\\?\Z:\definitely-missing-music-library-root\Artist - Album".to_owned()];

        let roots = configured_library_roots_from_categories(&requested_paths, &categories)
            .expect("verbatim drive paths should match without root enumeration");

        assert_eq!(roots, vec![root]);
    }

    #[test]
    fn sync_cleanup_ownership_is_bound_to_the_current_app_data_directory() {
        let temp = tempdir().expect("tempdir");
        let app_data = temp.path().join("current");
        let external = temp.path().join("external");
        let name = format!("{SYNC_SNAPSHOT_PREFIX}0123456789abcdef01234567.tsv");
        let owned = app_data.join("album-folder-imports").join(&name);
        let foreign = external.join("album-folder-imports").join(name);

        assert!(is_bridge_sync_snapshot_path(&app_data, &owned));
        assert!(!is_bridge_sync_snapshot_path(&app_data, &foreign));
    }

    #[test]
    fn deprecated_sync_backups_are_pruned_without_touching_regular_backups() {
        let temp = tempdir().expect("tempdir");
        let app_data = temp.path().join("app-data");
        let backup_directory = app_data.join("backups");
        fs::create_dir_all(&backup_directory).expect("backup directory");
        let database = app_data.join("music-library.sqlite3");
        let old = backup_directory.join(format!(
            "{DEPRECATED_SYNC_BACKUP_PREFIX}abcdef0123456789abcdef01{DEPRECATED_SYNC_BACKUP_SUFFIX}"
        ));
        let current = backup_directory.join(format!(
            "{DEPRECATED_SYNC_BACKUP_PREFIX}abcdef0123456789abcdef02{DEPRECATED_SYNC_BACKUP_SUFFIX}"
        ));
        let regular = backup_directory.join("music-library-20260824-before-import.sqlite3");
        fs::write(&old, b"old deprecated backup").expect("old backup");
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(&current, b"current deprecated backup").expect("current backup");
        fs::write(&regular, b"regular backup").expect("regular backup");

        assert_eq!(prune_deprecated_sync_backups(&database, 1).unwrap(), 1);
        assert!(!old.exists());
        assert!(current.is_file());
        assert!(regular.is_file());
    }

    #[test]
    fn copy_transfer_preserves_names_disc_paths_and_every_byte() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let source = temp.path().join("inbox");
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&source).expect("source");
        let plan = test_plan(&root, &source, &["Final album"]);
        let before = plan.albums[0].inventory.clone();

        let published = stage_and_publish(&plan, None).expect("publish");

        assert_eq!(published.len(), 1);
        assert_eq!(
            inventory_without_owner_marker(&root.join("Final album"))
                .expect("destination inventory"),
            before
        );
        assert!(
            has_staging_owner(&root.join("Final album"), &plan.plan_id, 0).expect("owner marker"),
            "the owner marker remains until catalog commit"
        );
        assert!(root
            .join("Final album")
            .join("Disc 2")
            .join("02.mp3")
            .is_file());
        assert!(
            Path::new(&plan.albums[0].source_path).is_dir(),
            "source stays until DB commit"
        );
    }

    #[test]
    fn published_quality_path_accepts_equivalent_canonical_windows_root() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        fs::create_dir_all(&root).expect("root");
        let canonical_root = root.canonicalize().expect("canonical root");
        let planned_root = PathBuf::from(display_path(&canonical_root));
        let destination = planned_root.join("Creed - The Sign of Victory (1990)");
        let track = Path::new("1-01 - Creed - Sign of Victory.mp3");

        #[cfg(windows)]
        assert!(
            destination
                .join(track)
                .strip_prefix(&canonical_root)
                .is_err(),
            "the previous lexical prefix check must reproduce the ordinary/verbatim mismatch"
        );
        assert_eq!(
            published_track_root_relative_path(&canonical_root, &destination, track)
                .expect("equivalent roots"),
            PathBuf::from("Creed - The Sign of Victory (1990)").join(track)
        );
    }

    #[test]
    fn album_move_resolves_ordinary_catalog_paths_under_canonical_roots() {
        let temp = tempdir().unwrap();
        let root = temp.path().join("MUSIC");
        fs::create_dir_all(&root).unwrap();
        let canonical = root.canonicalize().unwrap();
        for name in [
            "Alice Cooper - Brutally Live (2003)",
            "West Street Mob - Break Dance - Electric Boogie (1983)",
        ] {
            let catalog = PathBuf::from(display_path(&canonical)).join(name);
            #[cfg(windows)]
            assert!(catalog.strip_prefix(&canonical).is_err());
            assert_eq!(
                catalog_album_top_level_folder(&catalog, &canonical).unwrap(),
                canonical.join(name)
            );
            assert_eq!(
                catalog_album_top_level_folder(&catalog.join("Disc 2"), &canonical).unwrap(),
                canonical.join(name)
            );
        }
        assert!(catalog_album_top_level_folder(&canonical, &canonical).is_err());
        assert!(
            catalog_album_top_level_folder(&temp.path().join("MUSIC-other/Album"), &canonical)
                .is_err()
        );
        assert!(catalog_album_top_level_folder(&root.join("Album/../Other"), &canonical).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn album_move_preserves_spelling_with_case_and_unc_prefix_differences() {
        assert_eq!(
            catalog_album_top_level_folder(
                Path::new(r"d:\music\Mixed Case Album\Disc 1"),
                Path::new(r"\\?\D:\MUSIC")
            )
            .unwrap(),
            PathBuf::from(r"\\?\D:\MUSIC\Mixed Case Album")
        );
        assert_eq!(
            catalog_album_top_level_folder(
                Path::new(r"\\server\share\Music\Album"),
                Path::new(r"\\?\UNC\server\share\Music")
            )
            .unwrap(),
            PathBuf::from(r"\\?\UNC\server\share\Music\Album")
        );
    }

    #[test]
    fn replacement_preserves_original_and_compensation_restores_it() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let source = temp.path().join("inbox");
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&source).expect("source");
        let destination = root.join("Final album");
        fs::create_dir(&destination).expect("existing release");
        fs::write(destination.join("old.mp3"), b"original release").expect("old track");
        let original = inventory_folder(&destination).expect("original inventory");
        let mut plan = test_plan(&root, &source, &["Final album"]);
        plan.albums[0].action = BatchAlbumAction::Replace;
        plan.albums[0].existing_inventory = Some(original.clone());

        let published = stage_and_publish(&plan, None).expect("publish replacement");
        let recovery =
            replacement_recovery_path(&plan, &plan.albums[0], 0, &root).expect("recovery path");
        assert_eq!(
            inventory_folder(&recovery).expect("recovery inventory"),
            original
        );
        assert_eq!(
            inventory_without_owner_marker(&destination).expect("new release inventory"),
            plan.albums[0].inventory
        );

        assert!(cleanup_published(&published).is_empty());
        assert_eq!(
            inventory_folder(&destination).expect("restored original"),
            original
        );
        assert!(!recovery.exists());
        assert!(Path::new(&plan.albums[0].source_path).is_dir());
    }

    #[test]
    fn transfer_failure_compensates_published_destinations_and_keeps_sources() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let source = temp.path().join("inbox");
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&source).expect("source");
        let plan = test_plan(&root, &source, &["First", "Second"]);

        let error = stage_and_publish(&plan, Some(0)).expect_err("injected failure");

        assert!(error.to_string().contains("Injected transfer failure"));
        assert!(!root.join("First").exists());
        assert!(!root.join("Second").exists());
        assert!(Path::new(&plan.albums[0].source_path).is_dir());
        assert!(Path::new(&plan.albums[1].source_path).is_dir());
    }

    #[test]
    fn source_mutation_after_copy_prevents_deletion_and_compensates_exact_copy() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let source = temp.path().join("inbox");
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&source).expect("source");
        let plan = test_plan(&root, &source, &["Final"]);
        let published = stage_and_publish(&plan, None).expect("publish");
        fs::write(
            Path::new(&plan.albums[0].source_path).join("late-file.txt"),
            b"arrived during copy",
        )
        .expect("mutate source");

        assert!(validate_source_inventories(&plan).is_err());
        assert!(cleanup_published(&published).is_empty());
        assert!(!root.join("Final").exists());
        assert!(Path::new(&plan.albums[0].source_path).is_dir());
    }

    #[test]
    fn a_failed_replacement_puts_the_original_back_visible() {
        let temp = tempdir().expect("tempdir");
        let recovery = temp.path().join(".aurora-replaced");
        let destination = temp.path().join("Album");
        fs::create_dir(&recovery).expect("recovery");
        fs::write(recovery.join("01.mp3"), b"original").expect("track");
        set_hidden(&recovery, true).expect("hide");

        let error = put_back_original(anyhow!("publish failed"), &recovery, &destination);
        assert_eq!(format!("{error:#}"), "publish failed");
        assert_eq!(fs::read(destination.join("01.mp3")).unwrap(), b"original");
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            assert_eq!(fs::metadata(&destination).unwrap().file_attributes() & 0x2, 0);
        }

        // Nothing left to put back: the message says where the original should be.
        let error = put_back_original(anyhow!("publish failed"), &recovery, &destination);
        assert!(format!("{error:#}").contains(".aurora-replaced"));
    }

    #[test]
    fn compensation_never_removes_a_destination_changed_after_publish() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let source = temp.path().join("inbox");
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&source).expect("source");
        let plan = test_plan(&root, &source, &["Final"]);
        let published = stage_and_publish(&plan, None).expect("publish");
        fs::write(root.join("Final").join("external.txt"), b"do not delete")
            .expect("external destination change");

        let errors = cleanup_published(&published);

        assert_eq!(errors.len(), 1);
        assert!(root.join("Final").join("external.txt").is_file());
        assert!(Path::new(&plan.albums[0].source_path).is_dir());
    }

    #[test]
    fn identical_unowned_destination_is_never_reused_or_compensated() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let source = temp.path().join("inbox");
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&source).expect("source");
        let plan = test_plan(&root, &source, &["Final"]);
        let destination = root.join("Final");
        fs::create_dir(&destination).expect("external destination");
        let mut progress = BridgeProgressReporter::disabled("applyBatch");
        progress.configure_transfer(&plan);
        copy_inventory(
            Path::new(&plan.albums[0].source_path),
            &destination,
            &plan.albums[0].inventory,
            0,
            &mut progress,
        )
        .expect("identical external copy");

        assert!(validate_apply_destinations(&root, &plan, true).is_err());
        assert!(stage_and_publish(&plan, None).is_err());
        assert!(destination.is_dir(), "unowned destination must remain");
        assert_eq!(
            inventory_folder(&destination).expect("external inventory"),
            plan.albums[0].inventory
        );
    }

    #[test]
    fn abandoned_journal_recovery_removes_only_verified_destinations_and_stage_rows() {
        let temp = tempdir().expect("tempdir");
        let app_data = temp.path().join("app-data");
        let root = temp.path().join("library");
        let source = temp.path().join("inbox");
        fs::create_dir_all(&app_data).expect("app data");
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&source).expect("source");
        let mut plan = test_plan(&root, &source, &["Recovered"]);
        let snapshot = app_data
            .join("album-folder-imports")
            .join(format!("album-folder-batch-{}.tsv", plan.plan_id));
        fs::create_dir_all(snapshot.parent().unwrap()).expect("snapshot dir");
        fs::write(&snapshot, b"snapshot").expect("snapshot");
        plan.snapshot_path = display_path(&snapshot);
        let manifest = json!({
            "formatVersion": 2,
            "sourcePath": plan.source_path,
            "catalogFingerprint": {"digest": "test", "trackCount": 0, "completedImportRevision": 0},
            "albums": plan.albums.iter().map(|album| json!({
                "sourcePath": album.source_path,
                "sourceFingerprint": {"digest": "test", "fileCount": album.track_count, "totalBytes": 0},
                "destinationPath": album.destination_path,
            })).collect::<Vec<_>>(),
        });
        atomic_write_json(&snapshot.with_extension("manifest.json"), &manifest).expect("manifest");
        let conn = open_database(&app_data.join("music-library.sqlite3")).expect("database");
        conn.execute(
            "INSERT INTO import_sessions (source_path, source_size_bytes, source_modified_ms, status, added_tracks, added_albums, created_at, updated_at) VALUES (?1, 8, 0, 'ready', 2, 1, 'now', 'now')",
            [&plan.snapshot_path],
        )
        .expect("session");
        plan.session_id = conn.last_insert_rowid();
        let plan_dir = plan_directory(&app_data, &plan.plan_id).expect("plan dir");
        fs::create_dir_all(&plan_dir).expect("plan dir create");
        atomic_write_json(&plan_dir.join("plan.json"), &plan).expect("plan file");
        write_apply_journal(
            &plan_dir.join("apply-journal.json"),
            &plan.plan_id,
            "copying",
        )
        .expect("journal");
        stage_and_publish(&plan, None).expect("published before crash");
        assert!(root.join("Recovered").is_dir());

        cleanup_abandoned_bridge_plans(&conn, &app_data).expect("recover");

        assert!(!root.join("Recovered").exists());
        assert!(Path::new(&plan.albums[0].source_path).is_dir());
        assert!(!plan_dir.exists());
        let remaining: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM import_sessions WHERE id = ?1",
                [plan.session_id],
                |row| row.get(0),
            )
            .expect("session count");
        assert_eq!(remaining, 0);
    }

    #[test]
    fn committed_cleanup_retains_a_source_that_changed_after_catalog_commit() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let source = temp.path().join("inbox");
        let plan_dir = temp.path().join("plan");
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&source).expect("source");
        fs::create_dir_all(&plan_dir).expect("plan dir");
        let plan = test_plan(&root, &source, &["Final"]);
        stage_and_publish(&plan, None).expect("publish");
        fs::write(
            Path::new(&plan.albums[0].source_path).join("late.txt"),
            b"keep me",
        )
        .expect("late source file");

        let response =
            finish_committed_plan(&plan, &plan_dir, 42, Some("backup.sqlite3".into()), vec![]);

        assert_eq!(response["status"], "completedWithWarnings");
        assert_eq!(response["movedAlbumCount"], 0);
        assert_eq!(response["albums"][0]["cleanupStatus"], "retained");
        assert!(Path::new(&plan.albums[0].source_path)
            .join("late.txt")
            .is_file());
        assert!(root.join("Final").is_dir());
    }

    #[test]
    fn committed_cleanup_quarantines_then_removes_an_unchanged_source_and_keeps_receipt() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let source = temp.path().join("inbox");
        let plan_dir = temp.path().join("plan");
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&source).expect("source");
        fs::create_dir_all(&plan_dir).expect("plan dir");
        let plan = test_plan(&root, &source, &["Final"]);
        stage_and_publish(&plan, None).expect("publish");

        let response = finish_committed_plan(&plan, &plan_dir, 42, None, vec![]);

        assert_eq!(response["status"], "completed");
        assert_eq!(response["movedAlbumCount"], 1);
        assert!(!Path::new(&plan.albums[0].source_path).exists());
        assert!(
            plan_dir.is_dir(),
            "completed receipt remains durable for retry"
        );
    }

    #[test]
    fn removal_only_accepts_the_fixed_destination_and_nonoverlapping_source() {
        assert_eq!(REMOVED_ALBUMS_ROOT, r"D:\MUSIC_NOT_ALBUMS");
        let destination = Path::new(REMOVED_ALBUMS_ROOT);
        assert!(validate_album_removal_paths(
            Path::new(r"D:\MUSIC\Album"),
            Path::new(r"D:\MUSIC\_NOT\_ALBUMS")
        )
        .is_err());
        assert!(
            validate_album_removal_paths(Path::new(r"D:\MUSIC\Artist - Album"), destination)
                .is_ok()
        );
        assert!(
            validate_album_removal_paths(Path::new(r"H:\Synthwave\Album"), destination).is_ok()
        );
        assert!(validate_album_removal_paths(Path::new(r"D:\"), destination).is_err());
        assert!(validate_album_removal_paths(destination, destination).is_err());
        assert!(validate_album_removal_paths(&destination.join("Album"), destination).is_err());
        assert!(
            validate_album_removal_paths(Path::new(r"H:\Album"), Path::new(r"D:\Other")).is_err()
        );
    }

    #[test]
    #[ignore = "Requires a disposable full-size catalog copy in AURORA_MOVE_BENCH_DIR"]
    fn benchmark_move_to_inbox_on_catalog_copy() {
        let directory = PathBuf::from(std::env::var_os("AURORA_MOVE_BENCH_DIR").unwrap());
        // The benchmark removes an album; never run it against a live catalog.
        assert!(
            directory.join("disposable-benchmark-copy").is_file(),
            "Mark the catalog copy's folder with a disposable-benchmark-copy file"
        );
        let album_id = std::env::var("AURORA_MOVE_BENCH_ALBUM").unwrap();
        let database = directory.join("music-library.sqlite3");
        let inbox = tempdir().unwrap();
        let started = std::time::Instant::now();
        let mut last = std::time::Instant::now();
        let mut lap = |label: &str| {
            eprintln!("MOVE BENCH {label}: {:?}", last.elapsed());
            last = std::time::Instant::now();
        };
        let pool = db::pool_for_path(&database).unwrap();
        let mut conn = open_database(&database).unwrap();
        lap("open + migrate");
        cleanup_abandoned_bridge_plans(&conn, &directory).unwrap();
        lap("cleanup abandoned plans");
        let resolved = resolve_catalog_album_folder(&conn, &album_id).unwrap();
        lap("resolve album folder");
        let destination = inbox.path().join(resolved.folder.file_name().unwrap());
        let plan_dir = directory.join("bench-plan");
        let _ = fs::remove_dir_all(&plan_dir);
        let (session, scope) = importer::prepare_album_removal(
            &mut conn,
            &album_id,
            &display_path(&resolved.folder),
            &display_path(&destination),
            &plan_dir.join("album-removal.json"),
        )
        .unwrap();
        lap("prepare scope");
        inventory_folder(&resolved.folder).unwrap();
        lap("inventory files");
        drop(conn);
        pool.shutdown().unwrap();
        lap("shutdown (optimize + checkpoint)");
        let mut conn = open_database(&database).unwrap();
        lap("reopen");
        importer::apply_album_removal(&mut conn, &database, session, &scope, &mut |stage, _| {
            lap(&format!("apply before {stage}"));
        })
        .unwrap();
        lap("apply committing");
        drop(conn);
        pool.shutdown().unwrap();
        lap("shutdown after apply");
        eprintln!("MOVE BENCH total {:?}", started.elapsed());
    }

    #[test]
    #[ignore = "Requires a disposable full-size catalog copy in AURORA_MOVE_BENCH_DIR"]
    fn benchmark_chart_reconcilers_on_catalog_copy() {
        let directory = PathBuf::from(std::env::var_os("AURORA_MOVE_BENCH_DIR").unwrap());
        // The benchmark removes an album; never run it against a live catalog.
        assert!(
            directory.join("disposable-benchmark-copy").is_file(),
            "Mark the catalog copy's folder with a disposable-benchmark-copy file"
        );
        let conn = open_database(&directory.join("music-library.sqlite3")).unwrap();
        let tx = conn.unchecked_transaction().unwrap();
        let started = std::time::Instant::now();
        db::reconcile_album_chart_matches(&tx).unwrap();
        eprintln!("CHART BENCH albums {:?}", started.elapsed());
        let started = std::time::Instant::now();
        db::reconcile_track_chart_matches(&tx).unwrap();
        eprintln!("CHART BENCH tracks {:?}", started.elapsed());
    }

    #[test]
    fn move_to_inbox_and_removal_accept_an_album_sized_scope_but_intake_does_not() {
        let temp = tempdir().expect("tempdir");
        let inbox = temp.path().join("inbox");
        let library = temp.path().join("library");
        fs::create_dir_all(&inbox).expect("inbox");
        let mut plan = test_plan(&inbox, &library, &["Voices Carry"]);
        plan.albums[0].action = BatchAlbumAction::Remove;
        plan.albums[0].existing_track_count = 2;
        let marker = temp.path().join("album-removal.json");
        let scope = importer::AlbumRemovalScope {
            album_id: "album-1".to_owned(),
            source_path: plan.source_path.clone(),
            destination_path: plan.albums[0].destination_path.clone(),
            digest: "digest".to_owned(),
            track_ids: vec![1, 2],
            artist: "Artist".to_owned(),
            album: "Voices Carry".to_owned(),
            year: "2026".to_owned(),
            rated_tracks: 0,
            loved_tracks: 0,
        };
        fs::write(&marker, serde_json::to_vec(&scope).unwrap()).expect("marker");
        plan.snapshot_path = display_path(&marker);
        plan.removal_scope = Some(scope);
        let state = importer::BridgeSessionState {
            status: "removal-ready".to_owned(),
            source_path: plan.snapshot_path.clone(),
            import_run_id: None,
            backup_path: None,
            added_tracks: 0,
            changed_tracks: 0,
            removed_tracks: 2,
            added_albums: 0,
            changed_albums: 0,
            removed_albums: 1,
        };
        for operation in [PlanOperation::MoveToInbox, PlanOperation::RemoveAlbum] {
            plan.operation = operation;
            validate_plan_session_binding(&plan, &state).expect("album-sized plan");
        }
        plan.operation = PlanOperation::Intake;
        assert!(validate_plan_session_binding(&plan, &state).is_err());
    }

    #[test]
    fn removal_outside_library_preserves_all_files_until_commit_and_rejects_collisions() {
        let temp = tempdir().expect("tempdir");
        let library = temp.path().join("library");
        let destination = temp.path().join("MUSIC_NOT_ALBUMS");
        let receipt = temp.path().join("receipt");
        fs::create_dir_all(&destination).expect("destination");
        fs::create_dir_all(&receipt).expect("receipt");
        let mut plan = test_plan(&destination, &library, &["Removed Album"]);
        plan.operation = PlanOperation::RemoveAlbum;
        plan.albums[0].action = BatchAlbumAction::Remove;
        validate_apply_destinations(&destination, &plan, false).expect("free destination");
        stage_and_publish(&plan, None).expect("verified transfer");
        assert!(Path::new(&plan.albums[0].source_path).is_dir());
        assert!(validate_apply_destinations(&destination, &plan, false).is_err());
        assert_eq!(
            inventory_without_owner_marker(&destination.join("Removed Album")).unwrap(),
            plan.albums[0].inventory
        );
        let response = finish_committed_plan(&plan, &receipt, 42, None, vec![]);
        assert_eq!(response["status"], "completed");
        assert!(!Path::new(&plan.albums[0].source_path).exists());
        assert!(destination.join("Removed Album/Disc 2/02.mp3").is_file());
        assert!(destination.join("Removed Album/cover.jpg").is_file());
    }

    #[test]
    fn destination_mapping_rejects_case_insensitive_album_collisions() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let selected = temp.path().join("inbox");
        let first_parent = temp.path().join("one");
        let second_parent = temp.path().join("two");
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&selected).expect("selected");
        let first = first_parent.join("Album");
        let second = second_parent.join("ALBUM");
        fs::create_dir_all(&first).expect("first");
        fs::create_dir_all(&second).expect("second");

        let error = resolve_destination_mappings(&selected, &root, vec![first, second])
            .expect_err("case collision");

        assert!(error.to_string().contains("case-insensitive"));
    }

    #[test]
    fn destination_mapping_replaces_folders_that_differ_only_by_illegal_character_spelling() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let selected = temp.path().join("inbox");
        fs::create_dir_all(root.join("James Horner - An American Tail  Fievel Goes West (1991)"))
            .expect("existing");
        fs::create_dir_all(root.join("Lorne Balfe - Terminator Genisys (2015)")).expect("other");
        let first = selected.join("James Horner - An American Tail_ Fievel Goes West (1991)");
        let second = selected.join("Lorne Balfe - Terminator_ Genisys (2015)");
        let third = selected.join("Someone - Brand New (2020)");
        for folder in [&first, &second, &third] {
            fs::create_dir_all(folder).expect("source");
        }

        let inputs = resolve_destination_mappings(&selected, &root, vec![first, second, third])
            .expect("mappings");

        assert!(matches!(inputs[0].action, BatchAlbumAction::Replace));
        assert_eq!(
            inputs[0].destination,
            root.join("James Horner - An American Tail  Fievel Goes West (1991)")
        );
        assert!(matches!(inputs[1].action, BatchAlbumAction::Replace));
        assert!(matches!(inputs[2].action, BatchAlbumAction::Add));
    }

    #[test]
    fn destination_mapping_rejects_ambiguous_equivalent_library_folders() {
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let selected = temp.path().join("inbox");
        fs::create_dir_all(root.join("A - B  C (2000)")).expect("one");
        fs::create_dir_all(root.join("A - B_ C (2000)")).expect("two");
        let source = selected.join("A - B C (2000)");
        fs::create_dir_all(&source).expect("source");

        let error = resolve_destination_mappings(&selected, &root, vec![source])
            .expect_err("ambiguous");

        assert!(error.to_string().contains("More than one existing library folder"));
    }

    #[test]
    fn inventory_detects_source_mutation() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album");
        let track = album.join("01.mp3");
        fs::write(&track, [1_u8, 2, 3]).expect("track");
        let before = inventory_folder(&album).expect("before");
        fs::write(&track, [1_u8, 2, 4]).expect("mutate");
        let after = inventory_folder(&album).expect("after");
        assert_ne!(before, after);
    }

    #[cfg(windows)]
    #[test]
    fn published_album_is_not_left_hidden() {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
        let temp = tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let source = temp.path().join("inbox");
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&source).expect("source");
        let plan = test_plan(&root, &source, &["Visible album"]);
        stage_and_publish(&plan, None).expect("publish");
        let attributes = fs::metadata(root.join("Visible album"))
            .expect("metadata")
            .file_attributes();
        assert_eq!(attributes & FILE_ATTRIBUTE_HIDDEN, 0);
    }
}
