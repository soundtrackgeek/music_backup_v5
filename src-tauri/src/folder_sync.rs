use crate::importer::REQUIRED_COLUMNS;
use crate::soulseek::soundcheck;
use anyhow::{anyhow, bail, Context, Result};
use csv::{QuoteStyle, Terminator, WriterBuilder};
use id3::{Tag, TagLike};
use rusqlite::{Connection, Row};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::UNIX_EPOCH;

const SNAPSHOT_DIRECTORY: &str = "album-folder-imports";
const SNAPSHOT_FORMAT_VERSION: u32 = 1;
const BATCH_SNAPSHOT_FORMAT_VERSION: u32 = 3;
const MAX_FOLDER_DEPTH: usize = 8;
const MAX_ALBUM_TRACKS: usize = 5_000;
const MAX_SCAN_ENTRIES: usize = 20_000;
const MAX_BATCH_ALBUMS: usize = 100;
const MAX_BATCH_TRACKS: usize = 50_000;
const MUSICBEE_POPM_OWNER: &str = "MusicBee";
const LEGACY_DEFAULT_POPM_OWNER: &str = "Default";
const DISPLAY_ARTIST_DESCRIPTION: &str = "DISPLAY ARTIST";
const LOVE_RATING_DESCRIPTION: &str = "LOVE RATING";
const RELEASE_TIME_DESCRIPTION: &str = "TDRL";
const MUSICBEE_RATINGS: [(u8, f64); 10] = [
    (13, 0.5),
    (1, 1.0),
    (54, 1.5),
    (64, 2.0),
    (118, 2.5),
    (128, 3.0),
    (186, 3.5),
    (196, 4.0),
    (242, 4.5),
    (255, 5.0),
];
const LEGACY_DEFAULT_RATINGS: [(u8, f64); 5] =
    [(51, 1.0), (102, 2.0), (153, 3.0), (204, 4.0), (255, 5.0)];
const SAFE_SIDECAR_EXTENSIONS: &[&str] = &[
    "accurip", "avif", "bmp", "cue", "db", "doc", "docx", "gif", "heic", "htm", "html", "ini",
    "jpeg", "jpg", "json", "log", "lrc", "m3u", "m3u8", "md", "md5", "nfo", "par2", "pdf", "pls",
    "png", "rtf", "sfv", "sha1", "sha256", "tif", "tiff", "torrent", "txt", "url", "webp", "xmp",
    "yaml", "yml",
];
const SAFE_SIDECAR_FILENAMES: [&str; 3] = [".ds_store", "license", "readme"];

const CATALOG_TRACK_SNAPSHOT_SQL: &str = r#"
    SELECT t.display_artist,
           COALESCE(t.album_rating_raw, r.album_rating, CAST(t.album_rating AS TEXT)),
           COALESCE(r.disc_number, CAST(t.disc_number AS TEXT)),
           t.album, t.genre, t.love, t.publisher,
           COALESCE(
             t.rating_raw,
             r.rating,
             CASE
               WHEN t.normalized_rating IS NULL THEN NULL
               WHEN t.normalized_rating % 20 = 0 THEN CAST(t.normalized_rating / 20 AS TEXT)
               ELSE printf('%.1f', t.normalized_rating / 20.0)
             END
           ),
           t.title, COALESCE(r.track_number, CAST(t.track_number AS TEXT)),
           COALESCE(r.year_value, CAST(t.year AS TEXT)),
           COALESCE(r.release_year, CAST(t.release_year AS TEXT)),
           t.album_unique_id, t.file_path, t.filename, t.album_artist_display,
           COALESCE(r.time_value, CAST(t.time_seconds AS TEXT))
    FROM tracks AS t
    LEFT JOIN raw_tracks AS r
      ON r.id = t.id
     AND COALESCE(r.file_path, '') = COALESCE(t.file_path, '')
     AND COALESCE(r.filename, '') = COALESCE(t.filename, '')
    LEFT JOIN albums AS a ON a.id = t.album_id
    ORDER BY t.album_id,
             CASE WHEN t.album_rating IS a.album_rating THEN 0 ELSE 1 END,
             t.id
"#;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct FolderFingerprint {
    digest: String,
    file_count: usize,
    total_bytes: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackTagFingerprint {
    digest: String,
    size_bytes: u64,
    modified_ns: u128,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct FolderSnapshotManifest {
    format_version: u32,
    folder_path: String,
    folder_fingerprint: FolderFingerprint,
    catalog_fingerprint: CatalogFingerprint,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchSnapshotManifest {
    format_version: u32,
    source_path: String,
    catalog_fingerprint: CatalogFingerprint,
    albums: Vec<BatchSnapshotAlbumManifest>,
    /// The snapshot file holds only the new albums' rows, not the existing catalog.
    /// The catalog fingerprint still pins the catalog the preview was built against.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    additions_only: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchSnapshotAlbumManifest {
    source_path: String,
    source_fingerprint: FolderFingerprint,
    destination_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    destination_fingerprint: Option<FolderFingerprint>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum SnapshotManifest {
    Single(FolderSnapshotManifest),
    Batch(BatchSnapshotManifest),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct CatalogFingerprint {
    digest: String,
    track_count: u64,
    completed_import_revision: i64,
}

#[derive(Clone, Debug)]
pub(crate) struct SourceApplyGuard {
    data_version: i64,
    catalog_fingerprint: CatalogFingerprint,
    folders: Vec<(String, FolderFingerprint)>,
}

#[derive(Debug, thiserror::Error)]
#[error("The active catalog changed while the prepared import was waiting to apply. Prepare a new delta before importing")]
pub(crate) struct PreparedCatalogChanged;

#[derive(Clone, Debug)]
pub(crate) struct BatchAlbumInput {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub action: BatchAlbumAction,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum BatchAlbumAction {
    Add,
    Replace,
    Remove,
}

impl Default for BatchAlbumAction {
    fn default() -> Self {
        Self::Add
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatchAlbumMetadata {
    #[serde(skip)]
    pub album_unique_id: String,
    pub source_path: String,
    pub destination_path: String,
    pub artist: String,
    pub album: String,
    pub year: String,
    pub track_count: usize,
    pub action: BatchAlbumAction,
    pub existing_track_count: usize,
    pub matched_track_count: usize,
    pub existing_rated_track_count: usize,
    pub existing_loved_track_count: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct BatchSnapshotResult {
    pub albums: Vec<BatchAlbumMetadata>,
    pub track_count: usize,
}

#[derive(Clone, Debug)]
struct ScannedTrack {
    path: PathBuf,
    display_artist: String,
    album: String,
    genre: String,
    love: String,
    publisher: String,
    rating: Option<f64>,
    title: String,
    disc_number: Option<u32>,
    track_number: Option<u32>,
    year: String,
    release_year: String,
    file_path: String,
    filename: String,
    album_artist: String,
    time: String,
}

#[derive(Clone, Debug)]
struct FolderScan {
    canonical_folder: PathBuf,
    fingerprint: FolderFingerprint,
    tracks: Vec<ScannedTrack>,
}

#[derive(Clone, Debug)]
struct PreparedBatchAlbum {
    scan: FolderScan,
    requested_source: PathBuf,
    destination: PathBuf,
    action: BatchAlbumAction,
    destination_fingerprint: Option<FolderFingerprint>,
    existing_records: Vec<[String; 17]>,
}

#[derive(Clone, Debug)]
pub(crate) struct ExistingAlbumScan {
    scan: FolderScan,
}

#[derive(Clone, Debug)]
pub(crate) struct ExistingTrackScan {
    canonical_path: PathBuf,
    fingerprint: TrackTagFingerprint,
    track: ScannedTrack,
}

impl ExistingAlbumScan {
    pub(crate) fn folder(&self) -> &Path {
        &self.scan.canonical_folder
    }

    pub(crate) fn track_count(&self) -> usize {
        self.scan.tracks.len()
    }

    pub(crate) fn source_size_bytes(&self) -> u64 {
        self.scan.fingerprint.total_bytes
    }

    pub(crate) fn track_identities(&self) -> Vec<(String, String)> {
        self.scan
            .tracks
            .iter()
            .map(|track| (track.file_path.clone(), track.filename.clone()))
            .collect()
    }

    /// Uses the catalog's spelling for one scanned folder (see
    /// `importer::catalog_drive_letter_spelling`), so exact catalog lookups match.
    pub(crate) fn respell_file_path(&mut self, scanned: &str, catalog: &str) {
        for track in &mut self.scan.tracks {
            if track.file_path == scanned {
                track.file_path = catalog.to_owned();
            }
        }
    }

    pub(crate) fn records(&self, album_unique_id: Option<&str>) -> Vec<[String; 17]> {
        let album_rating = calculated_album_rating(&self.scan.tracks);
        self.scan
            .tracks
            .iter()
            .map(|track| scanned_track_record(track, album_unique_id, album_rating))
            .collect()
    }
}

impl ExistingTrackScan {
    pub(crate) fn source_size_bytes(&self) -> u64 {
        self.fingerprint.size_bytes
    }

    pub(crate) fn identity(&self) -> (String, String) {
        (self.track.file_path.clone(), self.track.filename.clone())
    }

    /// Uses the catalog's spelling of the track's folder, so exact catalog lookups match.
    pub(crate) fn respell_file_path(&mut self, catalog: &str) {
        self.track.file_path = catalog.to_owned();
    }

    pub(crate) fn record(
        &self,
        album_unique_id: Option<&str>,
        album_rating: Option<i32>,
    ) -> [String; 17] {
        scanned_track_record(&self.track, album_unique_id, album_rating)
    }
}

pub(crate) fn snapshot_path(app_data_dir: &Path, folder: &Path) -> PathBuf {
    let normalized = normalized_path(folder);
    let digest = hex::encode(Sha256::digest(normalized.as_bytes()));
    app_data_dir
        .join(SNAPSHOT_DIRECTORY)
        .join(format!("album-folder-{}.tsv", &digest[..20]))
}

pub(crate) fn ensure_batch_snapshot_bindings(
    snapshot: &Path,
    selected_source: &Path,
    albums: &[BatchAlbumInput],
) -> Result<()> {
    let SnapshotManifest::Batch(manifest) = read_snapshot_manifest(snapshot)? else {
        bail!("The prepared snapshot is not an Aurora batch snapshot");
    };
    if normalized_path(Path::new(&manifest.source_path)) != normalized_path(selected_source)
        || manifest.albums.len() != albums.len()
    {
        bail!("The Aurora intake plan does not match its prepared batch snapshot");
    }
    let expected = albums
        .iter()
        .map(|album| {
            format!(
                "{}\0{}",
                normalized_path(&album.source),
                normalized_path(&album.destination)
            )
        })
        .collect::<BTreeSet<_>>();
    let actual = manifest
        .albums
        .iter()
        .map(|album| {
            format!(
                "{}\0{}",
                normalized_path(Path::new(&album.source_path)),
                normalized_path(Path::new(&album.destination_path))
            )
        })
        .collect::<BTreeSet<_>>();
    if expected != actual {
        bail!("The Aurora intake plan album mappings do not match its prepared batch snapshot");
    }
    Ok(())
}

pub(crate) fn ensure_path_entry_is_not_linked(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path)
        .with_context(|| format!("Could not inspect filesystem entry {}", path.display()))?;
    if metadata.file_type().is_symlink() || is_reparse_point(path)? {
        bail!(
            "The album folder contains a linked or redirected entry: {}",
            path.display()
        );
    }
    Ok(())
}

pub(crate) fn discover_batch_album_sources(selected: &Path) -> Result<Vec<PathBuf>> {
    ensure_source_root_is_not_linked(selected)?;
    let canonical = selected
        .canonicalize()
        .with_context(|| format!("Could not resolve intake folder {}", selected.display()))?;
    if !canonical.is_dir() {
        bail!(
            "The selected intake path is not a folder: {}",
            selected.display()
        );
    }
    let mut direct_mp3 = false;
    let mut child_dirs = Vec::new();
    let mut child_with_mp3 = false;
    for entry in fs::read_dir(&canonical)
        .with_context(|| format!("Could not read intake folder {}", canonical.display()))?
    {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_symlink() || is_reparse_point(&entry.path())? {
            bail!(
                "The selected intake folder contains a linked file or folder: {}",
                entry.path().display()
            );
        }
        if file_type.is_dir() {
            if child_dirs.len() >= MAX_BATCH_ALBUMS {
                bail!(
                    "An Aurora intake batch can contain at most {MAX_BATCH_ALBUMS} album folders"
                );
            }
            let mut paths = Vec::new();
            let mut count = 0;
            collect_mp3_paths(&entry.path(), 0, &mut count, &mut paths)?;
            if !paths.is_empty() {
                child_with_mp3 = true;
            }
            child_dirs.push((entry.path(), !paths.is_empty()));
        } else if file_type.is_file() {
            let extension = entry
                .path()
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            if extension == "mp3" {
                direct_mp3 = true;
            } else if !is_safe_sidecar(&entry.path(), &extension) {
                bail!(
                    "The selected intake folder contains an unsupported file: {}",
                    entry.path().display()
                );
            }
        }
    }
    if direct_mp3 && child_with_mp3 {
        bail!(
            "The selected folder mixes top-level MP3 files with child album folders. Select the album itself or its parent batch folder"
        );
    }

    let cancel = AtomicBool::new(false);
    if direct_mp3 {
        let whole_scan = scan_folder(&canonical, &cancel)?;
        validate_single_album(&whole_scan.tracks)?;
        return Ok(vec![canonical]);
    }

    let populated_children = child_dirs
        .iter()
        .filter(|(_, has_mp3)| *has_mp3)
        .collect::<Vec<_>>();
    if !populated_children.is_empty()
        && populated_children
            .iter()
            .all(|(child, _)| looks_like_disc_folder(child))
    {
        let whole_scan = scan_folder(&canonical, &cancel)?;
        validate_single_album(&whole_scan.tracks)?;
        return Ok(vec![canonical]);
    }

    let mut albums = Vec::new();
    for (child, has_mp3) in child_dirs {
        if !has_mp3 {
            // Renaming can leave empty artist containers or artwork-only folders.
            // collect_mp3_paths already validated their files and link safety.
            continue;
        }
        // Artist/category containers may be nested; move only complete album roots.
        albums.extend(discover_batch_album_sources(&child)?);
        if albums.len() > MAX_BATCH_ALBUMS {
            bail!("An Aurora intake batch can contain at most {MAX_BATCH_ALBUMS} album folders");
        }
    }
    if albums.is_empty() {
        bail!("The selected folder does not contain any complete tagged albums");
    }
    albums.sort_by_key(|path| normalized_path(path));
    Ok(albums)
}

fn looks_like_disc_folder(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    let compact = name
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect::<String>();
    ["disc", "disk", "cd"].iter().any(|prefix| {
        compact.strip_prefix(prefix).is_some_and(|suffix| {
            !suffix.is_empty() && suffix.chars().all(|value| value.is_ascii_digit())
        })
    })
}

pub(crate) fn ensure_source_root_is_not_linked(folder: &Path) -> Result<()> {
    for ancestor in folder.ancestors() {
        let metadata = fs::symlink_metadata(ancestor).with_context(|| {
            format!(
                "Could not inspect album folder path component {}",
                ancestor.display()
            )
        })?;
        if metadata.file_type().is_symlink() || is_reparse_point(ancestor)? {
            bail!(
                "The selected album folder passes through a linked or redirected directory: {}. Choose its real folder path so existing catalog rows can be matched safely",
                ancestor.display()
            );
        }
    }
    Ok(())
}

pub(crate) fn source_is_unchanged(conn: &Connection, snapshot: &Path) -> Result<bool> {
    match read_snapshot_manifest(snapshot)? {
        SnapshotManifest::Single(manifest) => {
            let folder = PathBuf::from(&manifest.folder_path);
            if !folder.is_dir() {
                return Ok(false);
            }
            ensure_source_root_is_not_linked(&folder)?;
            let (current, _) = fingerprint_folder(&folder)?;
            Ok(current == manifest.folder_fingerprint
                && catalog_fingerprint(conn)? == manifest.catalog_fingerprint)
        }
        SnapshotManifest::Batch(manifest) => {
            for album in &manifest.albums {
                let folder = PathBuf::from(&album.source_path);
                if !folder.is_dir() {
                    return Ok(false);
                }
                ensure_source_root_is_not_linked(&folder)?;
                if fingerprint_folder(&folder)?.0 != album.source_fingerprint {
                    return Ok(false);
                }
                if let Some(expected) = &album.destination_fingerprint {
                    let destination = PathBuf::from(&album.destination_path);
                    if !destination.is_dir() {
                        return Ok(false);
                    }
                    ensure_source_root_is_not_linked(&destination)?;
                    if fingerprint_folder(&destination)?.0 != *expected {
                        return Ok(false);
                    }
                }
            }
            Ok(catalog_fingerprint(conn)? == manifest.catalog_fingerprint)
        }
    }
}

pub(crate) fn prepare_source_apply_guard(
    conn: &Connection,
    snapshot_source: &str,
) -> Result<Option<SourceApplyGuard>> {
    prepare_source_apply_guard_for_phase(conn, snapshot_source, false)
}

pub(crate) fn prepare_published_source_apply_guard(
    conn: &Connection,
    snapshot_source: &str,
) -> Result<Option<SourceApplyGuard>> {
    prepare_source_apply_guard_for_phase(conn, snapshot_source, true)
}

fn prepare_source_apply_guard_for_phase(
    conn: &Connection,
    snapshot_source: &str,
    destinations_are_published: bool,
) -> Result<Option<SourceApplyGuard>> {
    let snapshot = Path::new(snapshot_source);
    if !is_generated_snapshot(snapshot) {
        return Ok(None);
    }
    let manifest = read_snapshot_manifest(snapshot)?;
    let (catalog, expected_folders) = match manifest {
        SnapshotManifest::Single(manifest) => (
            manifest.catalog_fingerprint,
            vec![(manifest.folder_path, manifest.folder_fingerprint)],
        ),
        SnapshotManifest::Batch(manifest) => (
            manifest.catalog_fingerprint,
            manifest
                .albums
                .into_iter()
                .flat_map(|album| {
                    let mut folders = vec![(album.source_path, album.source_fingerprint.clone())];
                    if destinations_are_published {
                        folders.push((album.destination_path, album.source_fingerprint));
                    } else {
                        if let Some(fingerprint) = album.destination_fingerprint {
                            folders.push((album.destination_path, fingerprint));
                        }
                    }
                    folders
                })
                .collect(),
        ),
    };
    let mut folders = Vec::with_capacity(expected_folders.len());
    for (folder_path, expected_fingerprint) in expected_folders {
        let folder = PathBuf::from(&folder_path);
        if !folder.is_dir() {
            bail!(
                "The tagged album folder or active catalog changed after its delta was prepared. Prepare a new delta before importing"
            );
        }
        ensure_source_root_is_not_linked(&folder)?;
        let (folder_fingerprint, _) = fingerprint_folder(&folder)?;
        if folder_fingerprint != expected_fingerprint {
            bail!(
                "The tagged album folder or active catalog changed after its delta was prepared. Prepare a new delta before importing"
            );
        }
        folders.push((folder_path, folder_fingerprint));
    }
    let (catalog_fingerprint, data_version) = catalog_fingerprint_with_data_version(conn)?;
    if catalog_fingerprint != catalog {
        bail!(
            "The tagged album folder or active catalog changed after its delta was prepared. Prepare a new delta before importing"
        );
    }
    Ok(Some(SourceApplyGuard {
        data_version,
        catalog_fingerprint,
        folders,
    }))
}

pub(crate) fn ensure_source_apply_guard(
    conn: &Connection,
    guard: Option<&SourceApplyGuard>,
) -> Result<()> {
    let Some(guard) = guard else {
        return Ok(());
    };
    // Another connection can write caches, settings or import bookkeeping while
    // the recovery backup is being copied. data_version is only a signal to
    // recheck the catalog, not evidence that the reviewed content changed.
    // The importer holds BEGIN IMMEDIATE here, so the comparison and subsequent
    // apply share one snapshot with no intervening external writer.
    if sqlite_data_version(conn)? != guard.data_version
        && catalog_fingerprint(conn)? != guard.catalog_fingerprint
    {
        return Err(PreparedCatalogChanged.into());
    }
    for (folder_path, expected_fingerprint) in &guard.folders {
        let folder = Path::new(folder_path);
        if !folder.is_dir() {
            bail!(
                "The tagged album folder changed while the prepared import was waiting to apply. Prepare a new delta before importing"
            );
        }
        ensure_source_root_is_not_linked(folder)?;
        if fingerprint_folder(folder)?.0 != *expected_fingerprint {
            bail!(
                "The tagged album folder changed while the prepared import was waiting to apply. Prepare a new delta before importing"
            );
        }
    }
    Ok(())
}

pub(crate) fn original_folder_path(snapshot_source: &str) -> Option<String> {
    let snapshot = Path::new(snapshot_source);
    if !is_generated_snapshot(snapshot) {
        return None;
    }
    match read_snapshot_manifest(snapshot).ok()? {
        SnapshotManifest::Single(manifest) => Some(manifest.folder_path),
        SnapshotManifest::Batch(manifest) => Some(manifest.source_path),
    }
}

pub(crate) fn cleanup_generated_snapshot(snapshot_source: &str) {
    let snapshot = Path::new(snapshot_source);
    if !is_generated_snapshot(snapshot) || read_snapshot_manifest(snapshot).is_err() {
        return;
    }
    let _ = fs::remove_file(snapshot);
    let _ = fs::remove_file(manifest_path(snapshot));
}

pub(crate) fn cleanup_generated_snapshot_file(snapshot_source: &str) {
    let snapshot = Path::new(snapshot_source);
    if !is_generated_snapshot(snapshot) || read_snapshot_manifest(snapshot).is_err() {
        return;
    }
    let _ = fs::remove_file(snapshot);
}

pub(crate) fn build_snapshot(
    conn: &Connection,
    folder: &Path,
    output: &Path,
    cancel_requested: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64, &str),
) -> Result<()> {
    ensure_not_cancelled(cancel_requested)?;
    progress(0, 0, "Reading tags from the selected album folder.");
    let scan = scan_folder(folder, cancel_requested)?;
    validate_single_album(&scan.tracks)?;
    let total_catalog_rows = conn
        .query_row("SELECT COUNT(*) FROM tracks", [], |row| {
            row.get::<_, i64>(0)
        })?
        .max(0) as u64;
    let total_rows = total_catalog_rows.saturating_add(scan.tracks.len() as u64);

    let parent = output
        .parent()
        .ok_or_else(|| anyhow!("Generated album snapshot has no parent directory"))?;
    fs::create_dir_all(parent)
        .with_context(|| format!("Could not create snapshot directory {}", parent.display()))?;
    let temporary = output.with_extension("tsv.building");
    if temporary.exists() {
        fs::remove_file(&temporary).with_context(|| {
            format!(
                "Could not remove stale snapshot work file {}",
                temporary.display()
            )
        })?;
    }

    let result = (|| -> Result<()> {
        let file = File::create(&temporary).with_context(|| {
            format!(
                "Could not create generated snapshot {}",
                temporary.display()
            )
        })?;
        let mut writer = WriterBuilder::new()
            .delimiter(b'\t')
            .has_headers(false)
            .quote_style(QuoteStyle::Never)
            .terminator(Terminator::Any(b'\n'))
            .from_writer(file);
        write_record(&mut writer, REQUIRED_COLUMNS.iter().copied())?;

        let initial_data_version = sqlite_data_version(conn)?;
        let mut catalog_hasher = Sha256::new();
        let mut catalog_track_count = 0_u64;
        let mut touched_rows = 0_u64;
        let mut existing_unique_ids = BTreeSet::new();
        let mut written_rows = 0_u64;
        let mut statement = conn.prepare(CATALOG_TRACK_SNAPSHOT_SQL)?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            ensure_not_cancelled(cancel_requested)?;
            let values = catalog_track_record(row)?;
            hash_record(&mut catalog_hasher, &values);
            catalog_track_count += 1;
            if path_is_within_folder(&values[13], &scan.canonical_folder) {
                touched_rows += 1;
                let extension = Path::new(&values[14])
                    .extension()
                    .and_then(|value| value.to_str())
                    .unwrap_or_default();
                if !extension.eq_ignore_ascii_case("mp3") {
                    bail!(
                        "The selected folder already contains cataloged non-MP3 audio: {}. This first folder-sync release is MP3-only",
                        values[14]
                    );
                }
                if let Some(unique_id) = nonempty(&values[12]) {
                    existing_unique_ids.insert(unique_id.to_owned());
                }
            } else {
                write_catalog_record(&mut writer, values.iter().map(String::as_str))?;
                written_rows += 1;
            }
            if (written_rows + touched_rows).is_multiple_of(10_000) {
                progress(
                    written_rows + touched_rows,
                    total_rows,
                    "Building a complete catalog snapshot while the active library stays live.",
                );
            }
        }
        drop(rows);
        drop(statement);
        hash_authoritative_album_ratings(conn, &mut catalog_hasher)?;
        if sqlite_data_version(conn)? != initial_data_version {
            bail!("The active catalog changed while its safe snapshot was being built. Try again");
        }
        let catalog_fingerprint = CatalogFingerprint {
            digest: hex::encode(catalog_hasher.finalize()),
            track_count: catalog_track_count,
            completed_import_revision: completed_import_revision(conn)?,
        };

        if existing_unique_ids.len() > 1 {
            bail!(
                "The selected folder currently belongs to more than one catalog album. Select one complete album folder"
            );
        }
        let album_unique_id = existing_unique_ids
            .into_iter()
            .next()
            .or_else(|| (touched_rows == 0).then(|| generated_album_id(&scan.canonical_folder)));
        let album_rating = calculated_album_rating(&scan.tracks);
        for track in &scan.tracks {
            ensure_not_cancelled(cancel_requested)?;
            let values = scanned_track_record(track, album_unique_id.as_deref(), album_rating);
            write_record(&mut writer, values.iter().map(String::as_str))?;
            written_rows += 1;
        }
        writer
            .flush()
            .context("Could not flush the generated album snapshot")?;
        writer
            .get_ref()
            .sync_all()
            .context("Could not synchronize the generated album snapshot")?;
        drop(writer);

        let (final_fingerprint, _) = fingerprint_folder(&scan.canonical_folder)?;
        if final_fingerprint != scan.fingerprint {
            bail!("The selected album folder changed while it was being scanned. Try again");
        }
        replace_generated_file(&temporary, output)?;
        write_manifest(
            output,
            &FolderSnapshotManifest {
                format_version: SNAPSHOT_FORMAT_VERSION,
                folder_path: display_path(&scan.canonical_folder),
                folder_fingerprint: final_fingerprint,
                catalog_fingerprint,
            },
        )?;
        progress(
            written_rows,
            written_rows,
            "Tagged album snapshot built. Preparing the reviewable delta.",
        );
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
pub(crate) fn build_batch_snapshot(
    conn: &Connection,
    selected_source: &Path,
    albums: &[BatchAlbumInput],
    output: &Path,
    cancel_requested: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64, &str),
) -> Result<BatchSnapshotResult> {
    build_batch_snapshot_scoped(
        conn,
        selected_source,
        albums,
        output,
        cancel_requested,
        progress,
        false,
    )
}

/// True when the snapshot was built with `additions_only`: its file holds only the new
/// albums, so the importer must not read it as the complete catalog.
pub(crate) fn snapshot_is_additions_only(snapshot_source: &str) -> bool {
    let snapshot = Path::new(snapshot_source);
    is_generated_snapshot(snapshot)
        && matches!(
            read_snapshot_manifest(snapshot),
            Ok(SnapshotManifest::Batch(manifest)) if manifest.additions_only
        )
}

/// With `additions_only`, every album must be an `Add` and the snapshot omits the existing
/// catalog rows: an add leaves them unchanged by construction, and copying a million of them
/// out and back in made every preview slow. The catalog is still read in full for the
/// fingerprint that the apply step verifies, so a catalog changed in the meantime is refused.
pub(crate) fn build_batch_snapshot_scoped(
    conn: &Connection,
    selected_source: &Path,
    albums: &[BatchAlbumInput],
    output: &Path,
    cancel_requested: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64, &str),
    additions_only: bool,
) -> Result<BatchSnapshotResult> {
    ensure_not_cancelled(cancel_requested)?;
    if albums.is_empty() {
        bail!("The selected folder does not contain any complete tagged albums");
    }
    if additions_only && albums.iter().any(|album| album.action != BatchAlbumAction::Add) {
        bail!("An additions-only snapshot can only add new albums");
    }
    let canonical_selected_source = selected_source.canonicalize().with_context(|| {
        format!(
            "Could not resolve intake folder {}",
            selected_source.display()
        )
    })?;
    ensure_source_root_is_not_linked(&canonical_selected_source)?;

    let mut scans = Vec::with_capacity(albums.len());
    let mut seen_sources = BTreeSet::new();
    let mut seen_destinations = BTreeSet::new();
    for input in albums {
        ensure_not_cancelled(cancel_requested)?;
        ensure_source_root_is_not_linked(&input.source)?;
        let scan = scan_folder(&input.source, cancel_requested)?;
        validate_single_album(&scan.tracks)?;
        let source_key = normalized_path(&scan.canonical_folder);
        if !seen_sources.insert(source_key) {
            bail!("The same source album was included more than once");
        }
        let destination_key = normalized_path(&input.destination);
        if !seen_destinations.insert(destination_key) {
            bail!("Two source albums resolve to the same destination folder");
        }
        let destination_exists = input.destination.is_dir();
        match input.action {
            BatchAlbumAction::Add if destination_exists => bail!(
                "The destination album folder already exists: {}",
                input.destination.display()
            ),
            BatchAlbumAction::Replace if !destination_exists => bail!(
                "The album selected for replacement no longer exists: {}",
                input.destination.display()
            ),
            BatchAlbumAction::Remove if input.destination.exists() => bail!(
                "The Inbox destination album folder already exists: {}",
                input.destination.display()
            ),
            _ => {}
        }
        let destination_fingerprint = if input.action == BatchAlbumAction::Replace {
            ensure_source_root_is_not_linked(&input.destination)?;
            Some(fingerprint_folder(&input.destination)?.0)
        } else {
            None
        };
        scans.push(PreparedBatchAlbum {
            scan,
            requested_source: input.source.clone(),
            destination: input.destination.clone(),
            action: input.action,
            destination_fingerprint,
            existing_records: Vec::new(),
        });
    }

    let total_catalog_rows = conn
        .query_row("SELECT COUNT(*) FROM tracks", [], |row| {
            row.get::<_, i64>(0)
        })?
        .max(0) as u64;
    let added_rows = scans
        .iter()
        .filter(|album| album.action != BatchAlbumAction::Remove)
        .map(|album| album.scan.tracks.len() as u64)
        .sum::<u64>();
    if added_rows > MAX_BATCH_TRACKS as u64 {
        bail!("An Aurora intake batch can contain at most {MAX_BATCH_TRACKS} tracks");
    }
    let total_rows = total_catalog_rows.saturating_add(added_rows);
    let parent = output
        .parent()
        .ok_or_else(|| anyhow!("Generated batch snapshot has no parent directory"))?;
    fs::create_dir_all(parent)
        .with_context(|| format!("Could not create snapshot directory {}", parent.display()))?;
    let temporary = output.with_extension("tsv.building");
    if temporary.exists() {
        fs::remove_file(&temporary).with_context(|| {
            format!(
                "Could not remove stale snapshot work file {}",
                temporary.display()
            )
        })?;
    }

    let result = (|| -> Result<BatchSnapshotResult> {
        let file = File::create(&temporary).with_context(|| {
            format!(
                "Could not create generated snapshot {}",
                temporary.display()
            )
        })?;
        let mut writer = WriterBuilder::new()
            .delimiter(b'\t')
            .has_headers(false)
            .quote_style(QuoteStyle::Never)
            .terminator(Terminator::Any(b'\n'))
            .from_writer(file);
        write_record(&mut writer, REQUIRED_COLUMNS.iter().copied())?;

        let initial_data_version = sqlite_data_version(conn)?;
        let mut catalog_hasher = Sha256::new();
        let mut catalog_track_count = 0_u64;
        let mut written_rows = 0_u64;
        let mut statement = conn.prepare(CATALOG_TRACK_SNAPSHOT_SQL)?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            ensure_not_cancelled(cancel_requested)?;
            let values = catalog_track_record(row)?;
            hash_record(&mut catalog_hasher, &values);
            catalog_track_count += 1;
            let source_match = scans.iter().position(|album| {
                path_is_within_folder(&values[13], &album.scan.canonical_folder)
                    || path_is_within_folder(&values[13], &album.requested_source)
            });
            if let Some(index) = source_match {
                if scans[index].action == BatchAlbumAction::Remove {
                    scans[index].existing_records.push(values);
                    continue;
                }
                bail!(
                    "An intake source is already represented in the active catalog: {}",
                    values[13]
                );
            }
            let destination_match = scans
                .iter()
                .position(|album| path_is_within_folder(&values[13], &album.destination));
            if let Some(index) = destination_match {
                if scans[index].action == BatchAlbumAction::Replace {
                    scans[index].existing_records.push(values);
                    continue;
                }
                bail!(
                    "An intake destination is already represented in the active catalog: {}",
                    values[13]
                );
            }
            if additions_only {
                continue;
            }
            write_catalog_record(&mut writer, values.iter().map(String::as_str))?;
            written_rows += 1;
            if written_rows.is_multiple_of(10_000) {
                progress(
                    written_rows,
                    total_rows,
                    "Building one complete catalog snapshot for the album batch.",
                );
            }
        }
        drop(rows);
        drop(statement);
        hash_authoritative_album_ratings(conn, &mut catalog_hasher)?;
        if sqlite_data_version(conn)? != initial_data_version {
            bail!("The active catalog changed while its safe snapshot was being built. Try again");
        }
        let catalog_fingerprint = CatalogFingerprint {
            digest: hex::encode(catalog_hasher.finalize()),
            track_count: catalog_track_count,
            completed_import_revision: completed_import_revision(conn)?,
        };

        let mut metadata = Vec::with_capacity(scans.len());
        let mut manifest_albums = Vec::with_capacity(scans.len());
        for prepared in &scans {
            let scan = &prepared.scan;
            let destination = &prepared.destination;
            let existing_album_ids = prepared
                .existing_records
                .iter()
                .filter_map(|record| nonempty(&record[12]))
                .map(str::to_owned)
                .collect::<BTreeSet<_>>();
            if existing_album_ids.len() > 1 {
                bail!(
                    "The existing album folder contains more than one catalog album identity: {}",
                    destination.display()
                );
            }
            match prepared.action {
                BatchAlbumAction::Add if !prepared.existing_records.is_empty() => bail!(
                    "The new intake destination unexpectedly contains catalog tracks: {}",
                    destination.display()
                ),
                BatchAlbumAction::Replace | BatchAlbumAction::Remove
                    if prepared.existing_records.is_empty() =>
                {
                    bail!(
                        "The album selected for {} is not represented in the active catalog: {}",
                        match prepared.action {
                            BatchAlbumAction::Replace => "replacement",
                            BatchAlbumAction::Remove => "move-back",
                            BatchAlbumAction::Add => unreachable!(),
                        },
                        scan.canonical_folder.display()
                    )
                }
                _ => {}
            }
            if prepared.action == BatchAlbumAction::Replace {
                ensure_replacement_identity_matches(scan, &prepared.existing_records, destination)?;
            }

            let album_unique_id = existing_album_ids
                .iter()
                .next()
                .cloned()
                .unwrap_or_else(|| generated_album_id(destination));
            let album_rating = calculated_album_rating(&scan.tracks);
            if prepared.action != BatchAlbumAction::Remove {
                for track in &scan.tracks {
                    ensure_not_cancelled(cancel_requested)?;
                    let source_parent = track.path.parent().ok_or_else(|| {
                        anyhow!("MP3 has no parent directory: {}", track.path.display())
                    })?;
                    let relative_parent = source_parent
                        .strip_prefix(&scan.canonical_folder)
                        .with_context(|| {
                            format!(
                                "Could not preserve the relative disc folder for {}",
                                track.filename
                            )
                        })?;
                    let mut remapped = track.clone();
                    let remapped_parent = if relative_parent.as_os_str().is_empty() {
                        destination.clone()
                    } else {
                        destination.join(relative_parent)
                    };
                    remapped.file_path = display_path(&remapped_parent);
                    let values =
                        scanned_track_record(&remapped, Some(&album_unique_id), album_rating);
                    write_record(&mut writer, values.iter().map(String::as_str))?;
                    written_rows += 1;
                }
            }
            let first = scan
                .tracks
                .first()
                .ok_or_else(|| anyhow!("A prepared album contains no tracks"))?;
            let matched_track_count = matching_track_count(scan, &prepared.existing_records);
            metadata.push(BatchAlbumMetadata {
                album_unique_id,
                source_path: display_path(&scan.canonical_folder),
                destination_path: display_path(destination),
                artist: first.album_artist.clone(),
                album: first.album.clone(),
                year: first.year.clone(),
                track_count: scan.tracks.len(),
                action: prepared.action,
                existing_track_count: prepared.existing_records.len(),
                matched_track_count,
                existing_rated_track_count: prepared
                    .existing_records
                    .iter()
                    .filter(|record| nonempty(&record[7]).is_some())
                    .count(),
                existing_loved_track_count: prepared
                    .existing_records
                    .iter()
                    .filter(|record| record[5].trim().eq_ignore_ascii_case("L"))
                    .count(),
            });
            manifest_albums.push(BatchSnapshotAlbumManifest {
                source_path: display_path(&scan.canonical_folder),
                source_fingerprint: scan.fingerprint.clone(),
                destination_path: display_path(destination),
                destination_fingerprint: prepared.destination_fingerprint.clone(),
            });
        }
        writer
            .flush()
            .context("Could not flush the generated batch snapshot")?;
        writer
            .get_ref()
            .sync_all()
            .context("Could not synchronize the generated batch snapshot")?;
        drop(writer);

        for prepared in &scans {
            if fingerprint_folder(&prepared.scan.canonical_folder)?.0 != prepared.scan.fingerprint {
                bail!("A selected album folder changed while it was being scanned. Try again");
            }
            if let Some(expected) = &prepared.destination_fingerprint {
                if fingerprint_folder(&prepared.destination)?.0 != *expected {
                    bail!("An existing album folder changed while its replacement was being prepared. Try again");
                }
            }
        }
        replace_generated_file(&temporary, output)?;
        write_batch_manifest(
            output,
            &BatchSnapshotManifest {
                format_version: BATCH_SNAPSHOT_FORMAT_VERSION,
                source_path: display_path(&canonical_selected_source),
                catalog_fingerprint,
                albums: manifest_albums,
                additions_only,
            },
        )?;
        progress(written_rows, written_rows, "Album batch snapshot built.");
        Ok(BatchSnapshotResult {
            track_count: metadata.iter().map(|album| album.track_count).sum(),
            albums: metadata,
        })
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn catalog_fingerprint(conn: &Connection) -> Result<CatalogFingerprint> {
    catalog_fingerprint_with_data_version(conn).map(|(fingerprint, _)| fingerprint)
}

fn catalog_fingerprint_with_data_version(conn: &Connection) -> Result<(CatalogFingerprint, i64)> {
    let initial_data_version = sqlite_data_version(conn)?;
    let mut hasher = Sha256::new();
    let mut track_count = 0_u64;
    let mut statement = conn.prepare(CATALOG_TRACK_SNAPSHOT_SQL)?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let values = catalog_track_record(row)?;
        hash_record(&mut hasher, &values);
        track_count += 1;
    }
    drop(rows);
    drop(statement);
    hash_authoritative_album_ratings(conn, &mut hasher)?;
    let completed_import_revision = completed_import_revision(conn)?;
    if sqlite_data_version(conn)? != initial_data_version {
        bail!("The active catalog changed while it was being verified. Try again");
    }
    Ok((
        CatalogFingerprint {
            digest: hex::encode(hasher.finalize()),
            track_count,
            completed_import_revision,
        },
        initial_data_version,
    ))
}

fn catalog_track_record(row: &Row<'_>) -> rusqlite::Result<[String; 17]> {
    let text = |index| {
        row.get::<_, Option<String>>(index)
            .map(|value| value.unwrap_or_default())
    };
    let raw_time = text(16)?;
    let time = if raw_time.contains(':') {
        raw_time
    } else {
        raw_time
            .parse::<f64>()
            .ok()
            .map(format_duration)
            .unwrap_or_default()
    };
    Ok([
        text(0)?,
        text(1)?,
        text(2)?,
        text(3)?,
        text(4)?,
        text(5)?,
        text(6)?,
        text(7)?,
        text(8)?,
        text(9)?,
        text(10)?,
        text(11)?,
        text(12)?,
        text(13)?,
        text(14)?,
        text(15)?,
        time,
    ])
}

fn hash_record(hasher: &mut Sha256, values: &[String]) {
    for value in values {
        hasher.update((value.len() as u64).to_le_bytes());
        hasher.update(value.as_bytes());
    }
}

fn hash_authoritative_album_ratings(conn: &Connection, hasher: &mut Sha256) -> Result<()> {
    // Album ratings can be edited independently of the older per-track values.
    // Their authoritative values must not be overwritten by a prepared import.
    hasher.update(b"authoritative-album-ratings-v1");
    let mut statement = conn.prepare("SELECT id, album_rating FROM albums ORDER BY id")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        let rating: Option<i32> = row.get(1)?;
        hash_record(
            hasher,
            &[
                id,
                rating.map(|value| value.to_string()).unwrap_or_default(),
            ],
        );
    }
    Ok(())
}

fn completed_import_revision(conn: &Connection) -> Result<i64> {
    conn.query_row(
        "SELECT COALESCE(MAX(id), 0) FROM import_runs WHERE status = 'completed'",
        [],
        |row| row.get(0),
    )
    .context("Could not identify the active catalog revision")
}

fn sqlite_data_version(conn: &Connection) -> Result<i64> {
    conn.query_row("PRAGMA data_version", [], |row| row.get(0))
        .context("Could not identify concurrent catalog changes")
}

pub(crate) fn scan_existing_album(folder: &Path) -> Result<ExistingAlbumScan> {
    let cancel_requested = AtomicBool::new(false);
    let scan = scan_folder(folder, &cancel_requested)?;
    validate_single_album(&scan.tracks)?;
    Ok(ExistingAlbumScan { scan })
}

pub(crate) fn scan_existing_track(path: &Path) -> Result<ExistingTrackScan> {
    if !path.is_absolute() {
        bail!("Targeted Aurora sync requires an absolute MP3 path");
    }
    ensure_source_root_is_not_linked(path)?;
    let canonical_path = path
        .canonicalize()
        .with_context(|| format!("Could not resolve targeted MP3 {}", path.display()))?;
    ensure_source_root_is_not_linked(&canonical_path)?;
    if !canonical_path
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case("mp3"))
    {
        bail!(
            "Targeted Aurora sync only accepts MP3 files: {}",
            canonical_path.display()
        );
    }
    let fingerprint = fingerprint_track_tags(&canonical_path)?;
    let track = read_track(&canonical_path)?;
    if fingerprint_track_tags(&canonical_path)? != fingerprint {
        bail!(
            "The targeted MP3 changed while its tags were being read: {}",
            canonical_path.display()
        );
    }
    Ok(ExistingTrackScan {
        canonical_path,
        fingerprint,
        track,
    })
}

pub(crate) fn existing_album_scan_is_unchanged(scan: &ExistingAlbumScan) -> Result<bool> {
    if !scan.scan.canonical_folder.is_dir() {
        return Ok(false);
    }
    ensure_source_root_is_not_linked(&scan.scan.canonical_folder)?;
    Ok(fingerprint_folder(&scan.scan.canonical_folder)?.0 == scan.scan.fingerprint)
}

pub(crate) fn existing_track_scan_is_unchanged(scan: &ExistingTrackScan) -> Result<bool> {
    if !scan.canonical_path.is_file() {
        return Ok(false);
    }
    ensure_source_root_is_not_linked(&scan.canonical_path)?;
    Ok(fingerprint_track_tags(&scan.canonical_path)? == scan.fingerprint)
}

fn scan_folder(folder: &Path, cancel_requested: &AtomicBool) -> Result<FolderScan> {
    let canonical_folder = folder
        .canonicalize()
        .with_context(|| format!("Could not resolve album folder {}", folder.display()))?;
    let (fingerprint, paths) = fingerprint_folder(&canonical_folder)?;
    if paths.is_empty() {
        bail!("The selected folder does not contain any MP3 files");
    }
    let mut tracks = Vec::with_capacity(paths.len());
    for path in paths {
        ensure_not_cancelled(cancel_requested)?;
        tracks.push(read_track(&path)?);
    }
    Ok(FolderScan {
        canonical_folder,
        fingerprint,
        tracks,
    })
}

fn fingerprint_folder(folder: &Path) -> Result<(FolderFingerprint, Vec<PathBuf>)> {
    let mut paths = Vec::new();
    let mut scanned_entries = 0;
    collect_mp3_paths(folder, 0, &mut scanned_entries, &mut paths)?;
    paths.sort_by_key(|path| normalized_path(path));
    let mut hasher = Sha256::new();
    let mut total_bytes = 0_u64;
    for path in &paths {
        let metadata = fs::metadata(path)
            .with_context(|| format!("Could not inspect MP3 {}", path.display()))?;
        let relative = path.strip_prefix(folder).unwrap_or(path);
        let modified_ns = metadata
            .modified()
            .ok()
            .and_then(|value| value.duration_since(UNIX_EPOCH).ok())
            .map(|value| value.as_nanos())
            .unwrap_or_default();
        total_bytes = total_bytes.saturating_add(metadata.len());
        hasher.update(display_path(relative).replace('/', "\\").as_bytes());
        hasher.update([0]);
        hasher.update(metadata.len().to_le_bytes());
        hasher.update(modified_ns.to_le_bytes());
        hash_id3_regions(path, metadata.len(), &mut hasher)?;
    }
    Ok((
        FolderFingerprint {
            digest: hex::encode(hasher.finalize()),
            file_count: paths.len(),
            total_bytes,
        },
        paths,
    ))
}

fn fingerprint_track_tags(path: &Path) -> Result<TrackTagFingerprint> {
    let metadata = fs::symlink_metadata(path)
        .with_context(|| format!("Could not inspect targeted MP3 {}", path.display()))?;
    if !metadata.file_type().is_file()
        || metadata.file_type().is_symlink()
        || is_reparse_point(path)?
    {
        bail!(
            "The targeted Aurora path is not a regular unlinked MP3 file: {}",
            path.display()
        );
    }
    let modified_ns = metadata
        .modified()
        .ok()
        .and_then(|value| value.duration_since(UNIX_EPOCH).ok())
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(normalized_path(path).as_bytes());
    hasher.update([0]);
    hasher.update(metadata.len().to_le_bytes());
    hasher.update(modified_ns.to_le_bytes());
    hash_id3_regions(path, metadata.len(), &mut hasher)?;
    Ok(TrackTagFingerprint {
        digest: hex::encode(hasher.finalize()),
        size_bytes: metadata.len(),
        modified_ns,
    })
}

fn hash_id3_regions(path: &Path, file_len: u64, hasher: &mut Sha256) -> Result<()> {
    let mut file = File::open(path)
        .with_context(|| format!("Could not fingerprint MP3 tags in {}", path.display()))?;
    let mut header = [0_u8; 10];
    let header_len = file
        .read(&mut header)
        .with_context(|| format!("Could not read MP3 tag header in {}", path.display()))?;
    let leading_len = if header_len == header.len() && &header[..3] == b"ID3" {
        let size_bytes = &header[6..10];
        if size_bytes.iter().any(|value| value & 0x80 != 0) {
            bail!("{} has an invalid ID3 tag size", path.display());
        }
        let body_len = size_bytes
            .iter()
            .fold(0_u64, |size, value| (size << 7) | u64::from(*value));
        let footer_len = if header[5] & 0x10 != 0 { 10 } else { 0 };
        (10_u64.saturating_add(body_len).saturating_add(footer_len)).min(file_len)
    } else {
        header_len as u64
    };
    file.seek(SeekFrom::Start(0))?;
    hash_file_region(&mut file, leading_len, hasher)?;

    let trailing_len = file_len.min(128);
    if trailing_len > 0 {
        file.seek(SeekFrom::Start(file_len - trailing_len))?;
        hash_file_region(&mut file, trailing_len, hasher)?;
    }
    Ok(())
}

fn hash_file_region(file: &mut File, mut remaining: u64, hasher: &mut Sha256) -> Result<()> {
    let mut buffer = [0_u8; 64 * 1024];
    while remaining > 0 {
        let requested = usize::try_from(remaining.min(buffer.len() as u64)).unwrap_or(buffer.len());
        let read = file.read(&mut buffer[..requested])?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        remaining -= read as u64;
    }
    Ok(())
}

fn collect_mp3_paths(
    folder: &Path,
    depth: usize,
    scanned_entries: &mut usize,
    paths: &mut Vec<PathBuf>,
) -> Result<()> {
    if depth > MAX_FOLDER_DEPTH {
        bail!("The selected album folder is nested more than {MAX_FOLDER_DEPTH} levels deep");
    }
    let entries = fs::read_dir(folder)
        .with_context(|| format!("Could not read album folder {}", folder.display()))?;
    for entry in entries {
        let entry = entry?;
        *scanned_entries += 1;
        if *scanned_entries > MAX_SCAN_ENTRIES {
            bail!(
                "The selected folder contains more than {MAX_SCAN_ENTRIES} entries. Select one complete album folder, not a library root"
            );
        }
        let file_type = entry.file_type()?;
        if file_type.is_symlink() || is_reparse_point(&entry.path())? {
            bail!(
                "The selected album folder contains a linked file or folder: {}",
                entry.path().display()
            );
        }
        if file_type.is_dir() {
            collect_mp3_paths(&entry.path(), depth + 1, scanned_entries, paths)?;
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        let extension = entry
            .path()
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if extension == "mp3" {
            paths.push(entry.path());
            if paths.len() > MAX_ALBUM_TRACKS {
                bail!(
                    "The selected folder contains more than {MAX_ALBUM_TRACKS} MP3s. Select one complete album folder, not a library root"
                );
            }
        } else if !is_safe_sidecar(&entry.path(), &extension) {
            bail!(
                "The selected folder contains an unsupported non-MP3 file: {}. Keep only MP3 audio and recognized artwork, playlist, checksum, or liner-note sidecars in the album folder",
                entry.path().display()
            );
        }
    }
    Ok(())
}

fn is_safe_sidecar(path: &Path, extension: &str) -> bool {
    if SAFE_SIDECAR_EXTENSIONS.contains(&extension) {
        return true;
    }
    if extension == "backup" && is_safe_aurora_original_backup(path) {
        return true;
    }
    path.file_name()
        .and_then(|value| value.to_str())
        .is_some_and(|value| {
            SAFE_SIDECAR_FILENAMES
                .iter()
                .any(|allowed| value.eq_ignore_ascii_case(allowed))
        })
}

fn is_safe_aurora_original_backup(path: &Path) -> bool {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(_) => return false,
    };
    if !metadata.file_type().is_file()
        || metadata.file_type().is_symlink()
        || is_reparse_point(path).unwrap_or(true)
    {
        return false;
    }
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    let Some(body) = name
        .strip_prefix('.')
        .and_then(|value| value.strip_suffix(".original.backup"))
    else {
        return false;
    };
    let Some((mp3_filename, operation_id)) = body.rsplit_once(".aurora-") else {
        return false;
    };
    let is_mp3 = Path::new(mp3_filename)
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case("mp3"));
    let valid_operation_id = operation_id
        .parse::<i64>()
        .is_ok_and(|value| value > 0 && value.to_string() == operation_id);
    is_mp3 && valid_operation_id
}

#[cfg(windows)]
fn is_reparse_point(path: &Path) -> Result<bool> {
    use std::os::windows::fs::MetadataExt;

    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    let metadata = fs::symlink_metadata(path)
        .with_context(|| format!("Could not inspect album entry {}", path.display()))?;
    Ok(metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
}

#[cfg(not(windows))]
fn is_reparse_point(_path: &Path) -> Result<bool> {
    Ok(false)
}

fn read_track(path: &Path) -> Result<ScannedTrack> {
    let tag = Tag::read_from_path(path)
        .with_context(|| format!("Could not read ID3 tags from {}", path.display()))?;
    // Aurora edits DISPLAY ARTIST independently of the underlying TPE1 credits.
    // Validate the effective artist, since that override can be the only credit.
    let artist = tag.artist().and_then(nonempty);
    let display_artist = unique_extended_text(&tag, DISPLAY_ARTIST_DESCRIPTION)?
        .filter(|value| !value.trim().is_empty());
    let display_artist = required_tag(path, "artist", display_artist.as_deref().or(artist))?;
    let album = required_tag(path, "album", tag.album())?;
    let title = required_tag(path, "title", tag.title())?;
    let album_artist = joined_text_frame_values(&tag, "TPE2")
        .unwrap_or_else(|| artist.unwrap_or(&display_artist).to_owned());
    let publisher = tag
        .get("TPUB")
        .and_then(|frame| frame.content().text())
        .unwrap_or_default()
        .trim()
        .to_owned();
    let year = tag
        .get("TDRC")
        .and_then(|frame| frame.content().text())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .or_else(|| tag.year().map(|value| value.to_string()))
        .unwrap_or_default();
    let release_year = tag
        .get("TDRL")
        .and_then(|frame| frame.content().text())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .or(unique_extended_text(&tag, RELEASE_TIME_DESCRIPTION)?)
        .unwrap_or_default();
    let release_year = normalize_repeated_release_year(&release_year)?;
    let rating = musicbee_rating(&tag, path)?;
    let love = unique_extended_text(&tag, LOVE_RATING_DESCRIPTION)?.unwrap_or_default();
    if !matches!(love.as_str(), "" | "L" | "B") {
        bail!(
            "{} has unsupported LOVE RATING value {love:?}",
            path.display()
        );
    }
    let duration_seconds = tag
        .duration()
        .filter(|value| *value > 0)
        .map(|value| f64::from(value) / 1_000.0)
        .or_else(|| {
            soundcheck::inspect_file(path, false, 0).and_then(|result| result.duration_seconds)
        });
    let parent = path
        .parent()
        .ok_or_else(|| anyhow!("MP3 has no parent directory: {}", path.display()))?;
    let filename = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| anyhow!("MP3 filename is not valid Unicode: {}", path.display()))?;
    Ok(ScannedTrack {
        path: path.to_path_buf(),
        display_artist,
        album,
        genre: tag.genre().unwrap_or_default().trim().to_owned(),
        love,
        publisher,
        rating,
        title,
        disc_number: tag.disc(),
        track_number: tag.track(),
        year,
        release_year,
        file_path: display_path(parent),
        filename: filename.to_owned(),
        album_artist,
        time: duration_seconds.map(format_duration).unwrap_or_default(),
    })
}

fn joined_text_frame_values(tag: &Tag, id: &str) -> Option<String> {
    let values = tag
        .get(id)?
        .content()
        .text_values()?
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    (!values.is_empty()).then(|| values.join("; "))
}

fn normalize_repeated_release_year(value: &str) -> Result<String> {
    // Older ID3 writers emitted the same year more than once in TDRL.
    // Do not let the importer silently turn that valid year into NULL.
    if !value.contains(['\0', ',']) {
        return Ok(value.to_owned());
    }
    let years = value
        .split(['\0', ','])
        .map(str::trim)
        .map(|part| {
            part.parse::<id3::frame::Timestamp>()
                .map(|timestamp| timestamp.year)
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|_| {
            anyhow!("The MP3 has invalid repeated release-year values; review its TDRL tag")
        })?;
    let first = years[0];
    if !(1000..=9999).contains(&first) || years.iter().any(|year| *year != first) {
        bail!("The MP3 has conflicting repeated release-year values; review its TDRL tag");
    }
    Ok(first.to_string())
}

fn required_tag(path: &Path, name: &str, value: Option<&str>) -> Result<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| anyhow!("{} is missing its {name} tag", path.display()))
}

fn unique_extended_text(tag: &Tag, description: &str) -> Result<Option<String>> {
    let values = tag
        .extended_texts()
        .filter(|value| value.description.eq_ignore_ascii_case(description))
        .map(|value| {
            // MusicBee may terminate TXXX values with NUL. Strip only trailing
            // terminators/whitespace; embedded NULs must still fail validation.
            value
                .value
                .trim_start()
                .trim_end_matches(|character: char| character == '\0' || character.is_whitespace())
                .to_owned()
        })
        .collect::<Vec<_>>();
    if values.len() > 1 {
        bail!("The MP3 has duplicate {description} text frames");
    }
    Ok(values.into_iter().next())
}

fn musicbee_rating(tag: &Tag, path: &Path) -> Result<Option<f64>> {
    let ratings_for = |owner: &str| {
        tag.frames()
            .filter(|frame| frame.id() == "POPM")
            .filter_map(|frame| frame.content().popularimeter())
            .filter(|value| value.user == owner)
            .map(|value| value.rating)
            .collect::<Vec<_>>()
    };
    let musicbee = ratings_for(MUSICBEE_POPM_OWNER);
    let legacy_default = ratings_for(LEGACY_DEFAULT_POPM_OWNER);
    if musicbee.len() > 1 || legacy_default.len() > 1 {
        bail!(
            "{} has duplicate MusicBee-compatible rating frames",
            path.display()
        );
    }

    let (value, mapping, label) = if let Some(value) = musicbee.first().copied() {
        // Some taggers write the 5-step Windows scale (153 = 3 stars) into both
        // frames. A matching Default frame says which scale the byte uses.
        if legacy_default.first() == Some(&value)
            && !MUSICBEE_RATINGS.iter().any(|(byte, _)| *byte == value)
        {
            (value, LEGACY_DEFAULT_RATINGS.as_slice(), "legacy Default")
        } else {
            (value, MUSICBEE_RATINGS.as_slice(), "MusicBee")
        }
    } else if let Some(value) = legacy_default.first().copied() {
        (value, LEGACY_DEFAULT_RATINGS.as_slice(), "legacy Default")
    } else {
        return Ok(None);
    };
    if value == 0 {
        return Ok(None);
    }
    mapping
        .iter()
        .find(|(byte, _)| *byte == value)
        .map(|(_, rating)| Some(*rating))
        .ok_or_else(|| {
            anyhow!(
                "{} has unsupported {label} rating byte {value}",
                path.display()
            )
        })
}

fn validate_single_album(tracks: &[ScannedTrack]) -> Result<()> {
    let first = tracks
        .first()
        .ok_or_else(|| anyhow!("The selected folder does not contain any MP3 files"))?;
    let album = crate::identity::display_key(&first.album);
    let album_artist = crate::identity::display_key(&first.album_artist);
    let mismatched = tracks
        .iter()
        .filter(|track| {
            crate::identity::display_key(&track.album) != album
                || crate::identity::display_key(&track.album_artist) != album_artist
        })
        .collect::<Vec<_>>();
    let Some(example) = mismatched.first() else {
        return Ok(());
    };
    let others = match mismatched.len() {
        1 => String::new(),
        count => format!(" ({count} MP3s differ from the first one)"),
    };
    bail!(
        "The selected folder contains more than one album or album artist{others}: {} has {}, but {} has {}. Give every MP3 in the folder the same Album and Album Artist tags, then try again",
        track_file_label(first),
        album_identity_label(first),
        track_file_label(example),
        album_identity_label(example),
    );
}

fn track_file_label(track: &ScannedTrack) -> String {
    let name = track
        .path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| track.filename.clone());
    format!("\"{name}\"")
}

fn album_identity_label(track: &ScannedTrack) -> String {
    let shown = |value: &str| {
        if value.trim().is_empty() {
            "(empty)".to_owned()
        } else {
            format!("\"{}\"", value.trim())
        }
    };
    format!(
        "Album {} and Album Artist {}",
        shown(&track.album),
        shown(&track.album_artist)
    )
}

fn ensure_replacement_identity_matches(
    scan: &FolderScan,
    existing_records: &[[String; 17]],
    destination: &Path,
) -> Result<()> {
    let first = scan
        .tracks
        .first()
        .ok_or_else(|| anyhow!("A prepared replacement contains no tracks"))?;
    let expected = (
        crate::identity::display_key(&first.album_artist),
        crate::identity::display_key(&first.album),
        replacement_year_key(&first.year),
    );
    let existing = existing_records
        .iter()
        .map(|record| {
            (
                crate::identity::display_key(&record[15]),
                crate::identity::display_key(&record[3]),
                replacement_year_key(&record[10]),
            )
        })
        .collect::<BTreeSet<_>>();
    if existing.len() != 1 || !existing.contains(&expected) {
        bail!(
            "The Inbox album does not match the existing release at {}. Album artist, album, and year must match before Aurora can replace it",
            destination.display()
        );
    }
    Ok(())
}

fn replacement_year_key(value: &str) -> String {
    let trimmed = value.trim();
    if let Some(year) = crate::importer::parse_year_value(trimmed)
        .filter(|year| (1000..=9999).contains(year))
    {
        return year.to_string();
    }
    if let Some(year) = trimmed
        .parse::<id3::frame::Timestamp>()
        .ok()
        .filter(|timestamp| {
            timestamp.month.is_none_or(|month| (1..=12).contains(&month))
                && timestamp.day.is_none_or(|day| (1..=31).contains(&day))
        })
        .map(|timestamp| timestamp.year)
        .filter(|year| (1000..=9999).contains(year))
    {
        return year.to_string();
    }
    crate::identity::display_key(trimmed)
}

fn matching_track_count(scan: &FolderScan, existing_records: &[[String; 17]]) -> usize {
    let mut existing = BTreeMap::<String, usize>::new();
    for record in existing_records {
        *existing
            .entry(track_match_key(
                &record[0], &record[8], &record[2], &record[9],
            ))
            .or_default() += 1;
    }
    scan.tracks
        .iter()
        .filter(|track| {
            let disc = track
                .disc_number
                .map(|value| value.to_string())
                .unwrap_or_default();
            let number = track
                .track_number
                .map(|value| value.to_string())
                .unwrap_or_default();
            let key = track_match_key(&track.display_artist, &track.title, &disc, &number);
            let Some(remaining) = existing.get_mut(&key) else {
                return false;
            };
            if *remaining == 0 {
                return false;
            }
            *remaining -= 1;
            true
        })
        .count()
}

fn track_match_key(artist: &str, title: &str, disc: &str, track: &str) -> String {
    format!(
        "{}\0{}\0{}\0{}",
        crate::identity::display_key(artist),
        crate::identity::display_key(title),
        disc.trim().trim_start_matches('0'),
        track.trim().trim_start_matches('0')
    )
}

fn calculated_album_rating(tracks: &[ScannedTrack]) -> Option<i32> {
    let ratings = tracks
        .iter()
        .filter_map(|track| track.rating)
        .map(|rating| (rating * 20.0).round() as i32)
        .collect::<Vec<_>>();
    (!ratings.is_empty()).then(|| ratings.iter().sum::<i32>() / ratings.len() as i32)
}

fn scanned_track_record(
    track: &ScannedTrack,
    album_unique_id: Option<&str>,
    album_rating: Option<i32>,
) -> [String; 17] {
    [
        track.display_artist.clone(),
        album_rating
            .map(|value| value.to_string())
            .unwrap_or_default(),
        track
            .disc_number
            .map(|value| value.to_string())
            .unwrap_or_default(),
        track.album.clone(),
        track.genre.clone(),
        track.love.clone(),
        track.publisher.clone(),
        track.rating.map(format_rating).unwrap_or_default(),
        track.title.clone(),
        track
            .track_number
            .map(|value| value.to_string())
            .unwrap_or_default(),
        track.year.clone(),
        track.release_year.clone(),
        album_unique_id.unwrap_or_default().to_owned(),
        track.file_path.clone(),
        track.filename.clone(),
        track.album_artist.clone(),
        track.time.clone(),
    ]
}

fn write_record<'a>(
    writer: &mut csv::Writer<File>,
    values: impl Iterator<Item = &'a str>,
) -> Result<()> {
    let sanitized = values.map(sanitize_tsv_field).collect::<Vec<_>>();
    writer
        .write_record(&sanitized)
        .context("Could not write generated album snapshot row")
}

fn write_catalog_record<'a>(
    writer: &mut csv::Writer<File>,
    values: impl Iterator<Item = &'a str>,
) -> Result<()> {
    let values = values.collect::<Vec<_>>();
    if values
        .iter()
        .any(|value| value.contains(['\t', '\r', '\n']))
    {
        bail!(
            "The active catalog contains a tab or line break that cannot be represented losslessly in a MusicBee TSV snapshot"
        );
    }
    writer
        .write_record(values)
        .context("Could not write existing catalog snapshot row")
}

fn sanitize_tsv_field(value: &str) -> String {
    value
        .chars()
        .map(|character| match character {
            '\t' | '\0' | '\r' | '\n' => ' ',
            other => other,
        })
        .collect()
}

fn generated_album_id(folder: &Path) -> String {
    let digest = hex::encode(Sha256::digest(normalized_path(folder).as_bytes()));
    format!("aurora:v1:{digest}")
}

fn format_rating(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

fn format_duration(value: f64) -> String {
    let seconds = value.round().max(0.0) as u64;
    if seconds >= 3_600 {
        format!(
            "{}:{:02}:{:02}",
            seconds / 3_600,
            (seconds / 60) % 60,
            seconds % 60
        )
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

fn path_is_within_folder(candidate: &str, folder: &Path) -> bool {
    let candidate = normalized_path(Path::new(candidate));
    let folder = normalized_path(folder).trim_end_matches('\\').to_owned();
    candidate == folder || candidate.starts_with(&(folder + "\\"))
}

fn normalized_path(path: &Path) -> String {
    display_path(path)
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

/// The path without the `\\?\` prefix that `canonicalize` adds on Windows.
pub(crate) fn display_path(path: &Path) -> String {
    let value = path.display().to_string();
    if let Some(rest) = value.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else {
        value.strip_prefix(r"\\?\").unwrap_or(&value).to_owned()
    }
}

fn nonempty(value: &str) -> Option<&str> {
    let value = value.trim();
    (!value.is_empty()).then_some(value)
}

fn ensure_not_cancelled(cancel_requested: &AtomicBool) -> Result<()> {
    if cancel_requested.load(Ordering::SeqCst) {
        bail!("Album folder snapshot preparation cancelled safely");
    }
    Ok(())
}

fn is_generated_snapshot(path: &Path) -> bool {
    path.parent()
        .and_then(Path::file_name)
        .and_then(|value| value.to_str())
        .is_some_and(|value| value == SNAPSHOT_DIRECTORY)
        && path
            .file_name()
            .and_then(|value| value.to_str())
            .is_some_and(|value| value.starts_with("album-folder-") && value.ends_with(".tsv"))
}

fn manifest_path(snapshot: &Path) -> PathBuf {
    snapshot.with_extension("manifest.json")
}

fn read_snapshot_manifest(snapshot: &Path) -> Result<SnapshotManifest> {
    let path = manifest_path(snapshot);
    let bytes = fs::read(&path)
        .with_context(|| format!("Could not read album snapshot manifest {}", path.display()))?;
    let manifest: SnapshotManifest = serde_json::from_slice(&bytes)
        .with_context(|| format!("Could not parse album snapshot manifest {}", path.display()))?;
    let supported = match &manifest {
        SnapshotManifest::Single(value) => value.format_version == SNAPSHOT_FORMAT_VERSION,
        SnapshotManifest::Batch(value) => {
            (2..=BATCH_SNAPSHOT_FORMAT_VERSION).contains(&value.format_version)
        }
    };
    if !supported {
        bail!("Album snapshot manifest version is unsupported");
    }
    Ok(manifest)
}

fn write_manifest(snapshot: &Path, manifest: &FolderSnapshotManifest) -> Result<()> {
    write_manifest_value(snapshot, manifest)
}

fn write_batch_manifest(snapshot: &Path, manifest: &BatchSnapshotManifest) -> Result<()> {
    write_manifest_value(snapshot, manifest)
}

fn write_manifest_value(snapshot: &Path, manifest: &impl Serialize) -> Result<()> {
    let path = manifest_path(snapshot);
    let temporary = path.with_extension("json.building");
    let bytes = serde_json::to_vec_pretty(manifest)?;
    fs::write(&temporary, bytes).with_context(|| {
        format!(
            "Could not write album snapshot manifest {}",
            temporary.display()
        )
    })?;
    replace_generated_file(&temporary, &path)
}

fn replace_generated_file(temporary: &Path, destination: &Path) -> Result<()> {
    if destination.exists() {
        fs::remove_file(destination).with_context(|| {
            format!(
                "Could not replace generated snapshot {}",
                destination.display()
            )
        })?;
    }
    fs::rename(temporary, destination).with_context(|| {
        format!(
            "Could not publish generated snapshot {} as {}",
            temporary.display(),
            destination.display()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use id3::frame::{ExtendedText, Popularimeter};
    use id3::Version;
    use std::sync::atomic::AtomicBool;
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

    fn create_catalog(conn: &Connection) {
        conn.execute_batch(
            "
            CREATE TABLE import_runs (id INTEGER PRIMARY KEY, status TEXT NOT NULL);
            INSERT INTO import_runs VALUES (1, 'completed');
            CREATE TABLE tracks (
                id INTEGER PRIMARY KEY, display_artist TEXT,
                album_id TEXT,
                album_rating_raw TEXT, album_rating INTEGER, disc_number INTEGER,
                album TEXT, genre TEXT, love TEXT, publisher TEXT, rating TEXT,
                rating_raw TEXT, normalized_rating INTEGER, title TEXT,
                track_number INTEGER, year INTEGER, release_year INTEGER,
                album_unique_id TEXT, file_path TEXT, filename TEXT,
                album_artist_display TEXT, time_seconds INTEGER
            );
            CREATE TABLE albums (id TEXT PRIMARY KEY, album_rating INTEGER);
            CREATE TABLE raw_tracks (
                id INTEGER PRIMARY KEY, album_rating TEXT, disc_number TEXT,
                rating TEXT, track_number TEXT, year_value TEXT,
                release_year TEXT, file_path TEXT, filename TEXT,
                time_value TEXT, title TEXT
            );
            ",
        )
        .expect("schema");
    }

    fn write_tagged_mp3(path: &Path, album: &str) {
        fs::write(path, [0xFF, 0xFB, 0x90, 0x64, 0, 0, 0, 0]).expect("seed mp3");
        let mut tag = Tag::new();
        tag.set_artist("Track Artist");
        tag.set_album_artist("Album Artist");
        tag.set_album(album);
        tag.set_title("Track Title");
        tag.set_genre("Score");
        tag.set_track(1);
        tag.set_disc(1);
        tag.set_year(2026);
        tag.set_duration(125_000);
        tag.set_text("TPUB", "Label");
        tag.set_text("TDRL", "2026");
        tag.add_frame(ExtendedText {
            description: DISPLAY_ARTIST_DESCRIPTION.to_owned(),
            value: "Track Artist; Guest".to_owned(),
        });
        tag.add_frame(ExtendedText {
            description: LOVE_RATING_DESCRIPTION.to_owned(),
            value: "L".to_owned(),
        });
        tag.add_frame(Popularimeter {
            user: MUSICBEE_POPM_OWNER.to_owned(),
            rating: 186,
            counter: 0,
        });
        tag.write_to_path(path, Version::Id3v24)
            .expect("write tags");
    }

    #[test]
    fn scanner_artist_prefers_display_override_and_preserves_fallbacks() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("track.mp3");
        for version in [Version::Id3v23, Version::Id3v24] {
            for (artist, display, album_artist, expected_display, expected_album_artist) in [
                (
                    None,
                    Some("[dialogue]"),
                    Some("Various Artists"),
                    "[dialogue]",
                    "Various Artists",
                ),
                (
                    Some("  "),
                    Some(" [dialogue]\0 "),
                    Some("Various Artists"),
                    "[dialogue]",
                    "Various Artists",
                ),
                (None, Some("[dialogue]"), None, "[dialogue]", "[dialogue]"),
                (
                    Some("Performer"),
                    Some("Display credit"),
                    None,
                    "Display credit",
                    "Performer",
                ),
                (Some("Performer"), None, None, "Performer", "Performer"),
                (
                    Some(" Performer "),
                    Some(" \0 "),
                    Some("Album Artist"),
                    "Performer",
                    "Album Artist",
                ),
            ] {
                write_tagged_mp3(&path, "Album");
                let mut tag = Tag::read_from_path(&path).unwrap();
                tag.remove("TPE1");
                tag.remove("TPE2");
                tag.remove_extended_text(Some(DISPLAY_ARTIST_DESCRIPTION), None);
                if let Some(artist) = artist {
                    tag.set_artist(artist);
                }
                if let Some(display) = display {
                    tag.add_frame(ExtendedText {
                        description: DISPLAY_ARTIST_DESCRIPTION.to_owned(),
                        value: display.to_owned(),
                    });
                }
                if let Some(album_artist) = album_artist {
                    tag.set_album_artist(album_artist);
                }
                tag.write_to_path(&path, version).unwrap();
                let before = fs::read(&path).unwrap();
                let track = read_track(&path).unwrap();
                assert_eq!(track.display_artist, expected_display);
                assert_eq!(track.album_artist, expected_album_artist);
                assert_eq!(
                    fs::read(&path).unwrap(),
                    before,
                    "scanning must not rewrite tags"
                );
            }
        }
    }

    #[test]
    fn scanner_artist_rejects_missing_or_blank_artist_despite_album_artist() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("track.mp3");
        for version in [Version::Id3v23, Version::Id3v24] {
            for artist in [None, Some("  ")] {
                for display in [None, Some(" \0 ")] {
                    write_tagged_mp3(&path, "Album");
                    let mut tag = Tag::read_from_path(&path).unwrap();
                    tag.remove("TPE1");
                    tag.remove_extended_text(Some(DISPLAY_ARTIST_DESCRIPTION), None);
                    if let Some(artist) = artist {
                        tag.set_artist(artist);
                    }
                    if let Some(display) = display {
                        tag.add_frame(ExtendedText {
                            description: DISPLAY_ARTIST_DESCRIPTION.to_owned(),
                            value: display.to_owned(),
                        });
                    }
                    tag.write_to_path(&path, version).unwrap();
                    let error = read_track(&path).expect_err("a track artist is still required");
                    assert!(error.to_string().contains("is missing its artist tag"));
                }
            }
        }
    }

    #[test]
    fn scanner_accepts_musicbee_terminated_love_values_without_rewriting_files() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("track.mp3");
        for version in [Version::Id3v23, Version::Id3v24] {
            for (value, expected) in [("L\0", "L"), (" B\0 \0", "B"), ("\0 \0", "")] {
                write_tagged_mp3(&path, "Album");
                let mut tag = Tag::read_from_path(&path).unwrap();
                tag.add_frame(ExtendedText {
                    description: LOVE_RATING_DESCRIPTION.to_owned(),
                    value: value.to_owned(),
                });
                tag.write_to_path(&path, version).unwrap();
                let before = fs::read(&path).unwrap();
                assert_eq!(read_track(&path).unwrap().love, expected);
                assert_eq!(
                    fs::read(&path).unwrap(),
                    before,
                    "scanning must not rewrite tags"
                );
            }
        }
    }

    #[test]
    fn scanner_still_rejects_malformed_and_duplicate_love_values() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("track.mp3");
        for value in ["L\0B", "\0L", "Loved\0"] {
            write_tagged_mp3(&path, "Album");
            let mut tag = Tag::read_from_path(&path).unwrap();
            tag.add_frame(ExtendedText {
                description: LOVE_RATING_DESCRIPTION.to_owned(),
                value: value.to_owned(),
            });
            tag.write_to_path(&path, Version::Id3v24).unwrap();
            assert!(read_track(&path)
                .unwrap_err()
                .to_string()
                .contains("unsupported LOVE RATING"));
        }
        write_tagged_mp3(&path, "Album");
        let mut tag = Tag::read_from_path(&path).unwrap();
        tag.add_frame(ExtendedText {
            description: "love rating".to_owned(),
            value: "L\0".to_owned(),
        });
        tag.write_to_path(&path, Version::Id3v24).unwrap();
        assert!(read_track(&path)
            .unwrap_err()
            .to_string()
            .contains("duplicate LOVE RATING"));
    }

    #[test]
    fn scanner_normalizes_other_musicbee_extended_text_terminators() {
        let mut tag = Tag::new();
        for description in [DISPLAY_ARTIST_DESCRIPTION, RELEASE_TIME_DESCRIPTION] {
            tag.add_frame(ExtendedText {
                description: description.to_owned(),
                value: "  Value\0 \0".to_owned(),
            });
            assert_eq!(
                unique_extended_text(&tag, description).unwrap().as_deref(),
                Some("Value")
            );
        }
    }

    #[test]
    #[ignore = "requires MUSIC_LIBRARY_TEST_ALBUM; scans MP3s without modifying them"]
    fn scanner_reads_live_musicbee_album_without_modifying_it() {
        let folder =
            PathBuf::from(std::env::var_os("MUSIC_LIBRARY_TEST_ALBUM").expect("album path"));
        let (_, paths) = fingerprint_folder(&folder).unwrap();
        let before = paths
            .iter()
            .map(|path| Sha256::digest(fs::read(path).unwrap()))
            .collect::<Vec<_>>();
        let scan = scan_folder(&folder, &AtomicBool::new(false)).expect("scan real MusicBee album");
        for (path, digest) in paths.iter().zip(before) {
            assert_eq!(
                Sha256::digest(fs::read(path).unwrap()),
                digest,
                "source MP3 changed: {}",
                path.display()
            );
        }
        println!(
            "Read-only album scan succeeded: {} tracks",
            scan.tracks.len()
        );
    }

    #[test]
    fn scanner_reads_legacy_default_popm_and_prefers_an_explicit_musicbee_rating() {
        let path = Path::new("legacy-default-rating.mp3");
        let mut tag = Tag::new();
        tag.add_frame(Popularimeter {
            user: LEGACY_DEFAULT_POPM_OWNER.to_owned(),
            rating: 204,
            counter: 0,
        });
        assert_eq!(
            musicbee_rating(&tag, path).expect("legacy Default rating"),
            Some(4.0)
        );

        tag.add_frame(Popularimeter {
            user: MUSICBEE_POPM_OWNER.to_owned(),
            rating: 128,
            counter: 0,
        });
        assert_eq!(
            musicbee_rating(&tag, path).expect("preferred MusicBee rating"),
            Some(3.0)
        );
    }

    #[test]
    fn scanner_reads_a_five_step_byte_written_into_both_rating_frames() {
        let path = Path::new("five-step-in-both-frames.mp3");
        let both = |rating| {
            let mut tag = Tag::new();
            for user in [MUSICBEE_POPM_OWNER, LEGACY_DEFAULT_POPM_OWNER] {
                tag.add_frame(Popularimeter {
                    user: user.to_owned(),
                    rating,
                    counter: 0,
                });
            }
            tag
        };
        assert_eq!(musicbee_rating(&both(153), path).unwrap(), Some(3.0));
        assert_eq!(musicbee_rating(&both(204), path).unwrap(), Some(4.0));
        // A byte on both scales keeps its MusicBee meaning.
        assert_eq!(musicbee_rating(&both(255), path).unwrap(), Some(5.0));

        // Without a matching Default frame the MusicBee byte stays unsupported.
        let mut alone = Tag::new();
        alone.add_frame(Popularimeter {
            user: MUSICBEE_POPM_OWNER.to_owned(),
            rating: 153,
            counter: 0,
        });
        assert!(musicbee_rating(&alone, path).is_err());
        alone.add_frame(Popularimeter {
            user: LEGACY_DEFAULT_POPM_OWNER.to_owned(),
            rating: 204,
            counter: 0,
        });
        assert!(musicbee_rating(&alone, path).is_err());
    }

    #[test]
    fn scanner_rejects_an_unknown_legacy_default_rating_byte() {
        let mut tag = Tag::new();
        tag.add_frame(Popularimeter {
            user: LEGACY_DEFAULT_POPM_OWNER.to_owned(),
            rating: 77,
            counter: 0,
        });

        assert!(musicbee_rating(&tag, Path::new("unknown-default-rating.mp3")).is_err());
    }

    #[test]
    fn scanner_normalizes_identical_release_years_without_changing_mp3() {
        for value in ["2012\02012", "2012,2012", "2012, 2012", "2012\02012-09-08"] {
            let temp = tempdir().unwrap();
            let album = temp.path().join("Album");
            fs::create_dir(&album).unwrap();
            let track = album.join("01.mp3");
            write_tagged_mp3(&track, "Album");
            let mut tag = Tag::read_from_path(&track).unwrap();
            tag.set_text("TDRL", value);
            tag.write_to_path(&track, Version::Id3v24).unwrap();
            let before = fs::read(&track).unwrap();
            let scan = scan_folder(&album, &AtomicBool::new(false)).unwrap();
            assert_eq!(scan.tracks[0].release_year, "2012");
            assert_eq!(fs::read(&track).unwrap(), before);
        }
        for invalid in [
            "2012,2013",
            "2012\02013",
            "2012,bad",
            ",2012",
            "2012,2013-09-08",
        ] {
            assert!(normalize_repeated_release_year(invalid).is_err());
        }
    }

    #[test]
    fn scanner_accepts_a_missing_release_year() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album folder");
        let track = album.join("01.mp3");
        write_tagged_mp3(&track, "Album");
        let mut tag = Tag::read_from_path(&track).expect("read fixture tag");
        tag.remove("TDRL");
        tag.write_to_path(&track, Version::Id3v24)
            .expect("remove release year");

        let scan = scan_folder(&album, &AtomicBool::new(false)).expect("scan without release year");

        assert_eq!(scan.tracks.len(), 1);
        assert_eq!(scan.tracks[0].year, "2026");
        assert!(scan.tracks[0].release_year.is_empty());
    }

    #[test]
    fn tagged_folder_snapshot_preserves_outside_rows_and_replaces_inside_rows() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album folder");
        let album = album.canonicalize().expect("canonical album folder");
        let track = album.join("01 - Track.mp3");
        write_tagged_mp3(&track, "New Album");
        fs::write(album.join("cover.jpg"), [1, 2, 3]).expect("safe artwork sidecar");
        fs::write(album.join("back.webp"), [1, 2, 3]).expect("safe modern artwork sidecar");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        conn.execute(
            "INSERT INTO tracks (id, title, album_unique_id, file_path, filename) VALUES (1, 'Outside', '8', 'D:\\Music\\Other', 'outside.mp3')",
            [],
        )
        .expect("outside row");
        conn.execute(
            "INSERT INTO raw_tracks (id, title, file_path, filename) VALUES (1, 'Outside stale', 'D:\\Music\\Other', 'outside.mp3')",
            [],
        )
        .expect("outside raw row");
        conn.execute(
            "INSERT INTO tracks (id, title, album_unique_id, file_path, filename) VALUES (2, 'Old', '77', ?1, 'old.mp3')",
            [display_path(&album)],
        )
        .expect("inside row");
        conn.execute(
            "INSERT INTO raw_tracks (id, title, file_path, filename) VALUES (2, 'Old', ?1, 'old.mp3')",
            [display_path(&album)],
        )
        .expect("inside raw row");
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-test.tsv");
        build_snapshot(
            &conn,
            &album,
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("snapshot");

        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b'\t')
            .quoting(false)
            .from_path(&output)
            .expect("read snapshot");
        let rows = reader
            .records()
            .collect::<csv::Result<Vec<_>>>()
            .expect("rows");
        assert_eq!(rows.len(), 2);
        assert_eq!(&rows[0][8], "Outside");
        assert_eq!(&rows[1][0], "Track Artist; Guest");
        assert_eq!(&rows[1][1], "70");
        assert_eq!(&rows[1][5], "L");
        assert_eq!(&rows[1][6], "Label");
        assert_eq!(&rows[1][7], "3.5");
        assert_eq!(&rows[1][11], "2026");
        assert_eq!(&rows[1][12], "77");
        assert_eq!(&rows[1][15], "Album Artist");
        assert_eq!(&rows[1][16], "2:05");
        assert!(source_is_unchanged(&conn, &output).expect("source check"));
        conn.execute("UPDATE tracks SET title = 'Outside fixed' WHERE id = 1", [])
            .expect("change active catalog");
        assert!(!source_is_unchanged(&conn, &output).expect("catalog change check"));
        build_snapshot(
            &conn,
            &album,
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("rebuilt snapshot");
        fs::write(&track, [0xFF, 0xFB, 0x90, 0x64, 1, 2, 3, 4, 5]).expect("mutate source MP3");
        assert!(!source_is_unchanged(&conn, &output).expect("changed source check"));
    }

    #[test]
    fn sync_snapshot_joins_multi_value_album_artist_credits() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album folder");
        let track = album.join("01.mp3");
        write_tagged_mp3(&track, "Multi-value Album");
        let mut tag = Tag::read_from_path(&track).expect("read fixture tag");
        tag.set_text_values("TPE2", ["Primary Composer", "Score Collective"]);
        tag.write_to_path(&track, Version::Id3v24)
            .expect("write multi-value album artist");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-aurora-sync-0123456789abcdef01234567.tsv");

        build_snapshot(
            &conn,
            &album,
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("sync snapshot");

        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b'\t')
            .quoting(false)
            .from_path(output)
            .expect("read sync snapshot");
        let row = reader
            .records()
            .next()
            .expect("snapshot row")
            .expect("valid row");
        assert_eq!(&row[15], "Primary Composer; Score Collective");
        assert!(!row[15].contains('\0'));
    }

    #[test]
    fn rejects_multiple_album_identities() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album folder");
        write_tagged_mp3(&album.join("01.mp3"), "First Album");
        write_tagged_mp3(&album.join("02.mp3"), "Second Album");
        let error = scan_folder(&album, &AtomicBool::new(false))
            .and_then(|scan| validate_single_album(&scan.tracks))
            .expect_err("multiple albums should fail");
        let message = error.to_string();
        assert!(message.contains("more than one album"));
        assert!(message.contains(
            "\"01.mp3\" has Album \"First Album\" and Album Artist \"Album Artist\", but \"02.mp3\" has Album \"Second Album\" and Album Artist \"Album Artist\""
        ));
    }

    #[test]
    fn batch_discovery_uses_immediate_album_children_and_preserves_disc_roots() {
        let temp = tempdir().expect("tempdir");
        let inbox = temp.path().join("Friday intake");
        let first = inbox.join("First score");
        let second = inbox.join("Second score");
        fs::create_dir_all(&first).expect("first folder");
        fs::create_dir_all(&second).expect("second folder");
        write_tagged_mp3(&first.join("01.mp3"), "First");
        write_tagged_mp3(&second.join("01.mp3"), "Second");
        assert_eq!(
            discover_batch_album_sources(&inbox).expect("batch sources"),
            vec![
                first.canonicalize().unwrap(),
                second.canonicalize().unwrap()
            ]
        );

        let single_inbox = temp.path().join("One album inbox");
        let only_album = single_inbox.join("Actual album name");
        fs::create_dir_all(&only_album).expect("only album");
        write_tagged_mp3(&only_album.join("01.mp3"), "Only");
        assert_eq!(
            discover_batch_album_sources(&single_inbox).expect("single child batch"),
            vec![only_album.canonicalize().unwrap()]
        );

        let disc_album = temp.path().join("Multi-disc album");
        let disc_one = disc_album.join("Disc 1");
        fs::create_dir_all(&disc_one).expect("disc folder");
        write_tagged_mp3(&disc_one.join("01.mp3"), "Disc Album");
        assert_eq!(
            discover_batch_album_sources(&disc_album).expect("disc album"),
            vec![disc_album.canonicalize().unwrap()]
        );
    }

    #[test]
    fn batch_discovery_descends_artist_and_category_containers() {
        let temp = tempdir().unwrap();
        let inbox = temp.path().join("Inbox");
        let mut expected = Vec::new();
        for (relative, title) in [
            ("Greg Kihn/Next of Kihn", "Next of Kihn"),
            ("Greg Kihn/Glass House Rock", "Glass House Rock"),
            ("Greg Kihn Band/Kihntinued", "Kihntinued"),
            (
                "The Go-Go's/a - Studio Albums/Beauty and the Beat",
                "Beauty and the Beat",
            ),
            ("The Go-Go's/a - Studio Albums/Talk Show", "Talk Show"),
            ("Another Artist/Double Album/Disc 1", "Double Album"),
            ("Another Artist/Double Album/Disc 2", "Double Album"),
        ] {
            let folder = inbox.join(relative);
            fs::create_dir_all(&folder).unwrap();
            write_tagged_mp3(&folder.join("01.mp3"), title);
            let album = if looks_like_disc_folder(&folder) {
                folder.parent().unwrap().to_path_buf()
            } else {
                folder
            };
            expected.push(album.canonicalize().unwrap());
        }
        expected.sort_by_key(|path| normalized_path(path));
        expected.dedup();
        fs::create_dir_all(inbox.join("Empty artist/Studio Albums")).unwrap();
        fs::create_dir_all(inbox.join("Another Artist/Double Album/Covers")).unwrap();
        fs::write(
            inbox.join("Another Artist/Double Album/Covers/front.jpg"),
            b"cover",
        )
        .unwrap();
        assert_eq!(discover_batch_album_sources(&inbox).unwrap(), expected);
        write_tagged_mp3(&inbox.join("Greg Kihn/Next of Kihn/02.mp3"), "Wrong Album");
        assert!(discover_batch_album_sources(&inbox)
            .unwrap_err()
            .to_string()
            .contains("more than one album"));
    }

    #[test]
    fn batch_snapshot_rewrites_tracks_to_final_nested_destinations() {
        let temp = tempdir().expect("tempdir");
        let inbox = temp.path().join("Inbox");
        let album = inbox.join("Score Album");
        let disc = album.join("Disc 2");
        fs::create_dir_all(&disc).expect("disc folder");
        write_tagged_mp3(&disc.join("01.mp3"), "Score Album");
        let destination = temp.path().join("Library").join("Score Album");
        fs::create_dir(destination.parent().unwrap()).expect("library root");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-batch-test.tsv");

        let result = build_batch_snapshot(
            &conn,
            &inbox,
            &[BatchAlbumInput {
                source: album.clone(),
                destination: destination.clone(),
                action: BatchAlbumAction::Add,
            }],
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("batch snapshot");

        assert_eq!(result.albums.len(), 1);
        assert_eq!(result.track_count, 1);
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b'\t')
            .quoting(false)
            .from_path(&output)
            .expect("read snapshot");
        let rows = reader.records().collect::<csv::Result<Vec<_>>>().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(&rows[0][13], display_path(&destination.join("Disc 2")));
        assert!(source_is_unchanged(&conn, &output).expect("batch guard"));
    }

    #[test]
    fn batch_snapshot_replaces_matching_release_and_preserves_album_identity() {
        let temp = tempdir().expect("tempdir");
        let inbox = temp.path().join("Inbox");
        let source = inbox.join("Album Artist - Score Album (2026)");
        let destination = temp
            .path()
            .join("Library")
            .join("Album Artist - Score Album (2026)");
        fs::create_dir_all(&source).expect("source folder");
        fs::create_dir_all(&destination).expect("destination folder");
        write_tagged_mp3(&source.join("01.mp3"), "Score Album");
        write_tagged_mp3(&destination.join("01.mp3"), "Score Album");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        conn.execute(
            "INSERT INTO tracks (id, display_artist, album_id, disc_number, album, love, rating, normalized_rating, title, track_number, year, release_year, album_unique_id, file_path, filename, album_artist_display, time_seconds) VALUES (1, 'Track Artist; Guest', 'stable-id', 1, 'Score Album', 'L', '3.5', 70, 'Track Title', 1, 2026, 2026, 'stable-id', ?1, '01.mp3', 'Album Artist', 125)",
            [display_path(&destination)],
        )
        .expect("catalog track");
        conn.execute(
            "INSERT INTO raw_tracks (id, disc_number, rating, track_number, year_value, release_year, file_path, filename, time_value, title) VALUES (1, '1', '3.5', '1', '2026', '2026', ?1, '01.mp3', '2:05', 'Track Title')",
            [display_path(&destination)],
        )
        .expect("raw catalog track");
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-batch-replace.tsv");

        let result = build_batch_snapshot(
            &conn,
            &inbox,
            &[BatchAlbumInput {
                source,
                destination: destination.clone(),
                action: BatchAlbumAction::Replace,
            }],
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("replacement snapshot");

        assert_eq!(result.albums[0].action, BatchAlbumAction::Replace);
        assert_eq!(result.albums[0].existing_track_count, 1);
        assert_eq!(result.albums[0].matched_track_count, 1);
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b'\t')
            .quoting(false)
            .from_path(output)
            .expect("read replacement snapshot");
        let rows = reader.records().collect::<csv::Result<Vec<_>>>().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(&rows[0][12], "stable-id");
        assert_eq!(&rows[0][13], display_path(&destination));
    }

    #[test]
    fn published_replacement_guard_does_not_expect_the_original_destination() {
        let temp = tempdir().expect("tempdir");
        let inbox = temp.path().join("Inbox");
        let source = inbox.join("Album Artist - Score Album (2026)");
        let destination = temp
            .path()
            .join("Library")
            .join("Album Artist - Score Album (2026)");
        fs::create_dir_all(&source).expect("source folder");
        fs::create_dir_all(&destination).expect("destination folder");
        write_tagged_mp3(&source.join("01.mp3"), "Score Album");
        write_tagged_mp3(&source.join("02.mp3"), "Score Album");
        write_tagged_mp3(&destination.join("01.mp3"), "Score Album");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        conn.execute(
            "INSERT INTO tracks (id, album, title, album_unique_id, file_path, filename, album_artist_display, year, release_year) VALUES (1, 'Score Album', 'Track Title', 'stable-id', ?1, '01.mp3', 'Album Artist', 2026, 2026)",
            [display_path(&destination)],
        )
        .expect("catalog track");
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-batch-published-replace.tsv");

        build_batch_snapshot(
            &conn,
            &inbox,
            &[BatchAlbumInput {
                source: source.clone(),
                destination: destination.clone(),
                action: BatchAlbumAction::Replace,
            }],
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("replacement snapshot");
        prepare_source_apply_guard(&conn, output.to_string_lossy().as_ref())
            .expect("reviewed replacement guard");

        let recovery = temp.path().join("preserved-original");
        fs::rename(&destination, &recovery).expect("preserve original destination");
        fs::create_dir(&destination).expect("published destination");
        fs::copy(source.join("01.mp3"), destination.join("01.mp3")).expect("publish first track");
        fs::copy(source.join("02.mp3"), destination.join("02.mp3")).expect("publish second track");

        assert!(!source_is_unchanged(&conn, &output).expect("reviewed guard after publish"));
        assert!(
            prepare_source_apply_guard(&conn, output.to_string_lossy().as_ref()).is_err(),
            "the ordinary guard still protects the original replacement destination"
        );
        let published_guard =
            prepare_published_source_apply_guard(&conn, output.to_string_lossy().as_ref())
                .expect("published replacement guard")
                .expect("generated snapshot guard");
        ensure_source_apply_guard(&conn, Some(&published_guard))
            .expect("published replacement remains safe to commit");

        fs::write(destination.join("02.mp3"), [0xFF, 0xFB, 0x90, 0x64])
            .expect("mutate published track");
        let changed_destination = ensure_source_apply_guard(&conn, Some(&published_guard))
            .expect_err("changed published replacement must not commit");
        assert!(changed_destination
            .to_string()
            .contains("tagged album folder changed"));
    }

    #[test]
    fn batch_snapshot_removes_catalog_album_for_move_back() {
        let temp = tempdir().expect("tempdir");
        let source = temp.path().join("Library").join("Score Album");
        let inbox_destination = temp.path().join("Inbox").join("Score Album");
        fs::create_dir_all(&source).expect("source folder");
        fs::create_dir_all(inbox_destination.parent().unwrap()).expect("inbox root");
        write_tagged_mp3(&source.join("01.mp3"), "Score Album");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        conn.execute(
            "INSERT INTO tracks (id, display_artist, album_id, disc_number, album, title, track_number, year, release_year, album_unique_id, file_path, filename, album_artist_display, time_seconds) VALUES (1, 'Track Artist; Guest', 'stable-id', 1, 'Score Album', 'Track Title', 1, 2026, 2026, 'stable-id', ?1, '01.mp3', 'Album Artist', 125)",
            [display_path(&source)],
        )
        .expect("catalog track");
        conn.execute(
            "INSERT INTO raw_tracks (id, disc_number, track_number, year_value, release_year, file_path, filename, time_value, title) VALUES (1, '1', '1', '2026', '2026', ?1, '01.mp3', '2:05', 'Track Title')",
            [display_path(&source)],
        )
        .expect("raw catalog track");
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-batch-remove.tsv");

        let result = build_batch_snapshot(
            &conn,
            &source,
            &[BatchAlbumInput {
                source: source.clone(),
                destination: inbox_destination,
                action: BatchAlbumAction::Remove,
            }],
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("move-back snapshot");

        assert_eq!(result.albums[0].action, BatchAlbumAction::Remove);
        assert_eq!(result.albums[0].existing_track_count, 1);
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b'\t')
            .quoting(false)
            .from_path(output)
            .expect("read move-back snapshot");
        assert_eq!(reader.records().count(), 0);
    }

    #[test]
    fn catalog_snapshot_orders_the_authoritative_album_rating_first() {
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        conn.execute(
            "INSERT INTO albums (id, album_rating) VALUES ('album-1', 87)",
            [],
        )
        .expect("catalog album");
        for (id, rating) in [(1, 88), (2, 87)] {
            conn.execute(
                "INSERT INTO tracks (id, album_id, album_rating_raw, album_rating, title, file_path, filename) VALUES (?1, 'album-1', ?2, ?2, ?3, 'D:\\Music\\Album', ?4)",
                rusqlite::params![id, rating, format!("Track {id}"), format!("{id:02}.mp3")],
            )
            .expect("catalog track");
        }

        let mut statement = conn
            .prepare(CATALOG_TRACK_SNAPSHOT_SQL)
            .expect("catalog snapshot query");
        let ratings = statement
            .query_map([], |row| row.get::<_, String>(1))
            .expect("catalog rating rows")
            .collect::<rusqlite::Result<Vec<_>>>()
            .expect("catalog ratings");

        assert_eq!(ratings, vec!["87", "88"]);
    }

    #[test]
    fn batch_snapshot_preserves_legacy_nul_release_year_losslessly() {
        let temp = tempdir().expect("tempdir");
        let inbox = temp.path().join("Inbox");
        let album = inbox.join("New Album");
        fs::create_dir_all(&album).expect("album folder");
        write_tagged_mp3(&album.join("01.mp3"), "New Album");
        let destination = temp.path().join("Library").join("New Album");
        fs::create_dir(destination.parent().unwrap()).expect("library root");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        conn.execute(
            "INSERT INTO tracks (id, title, release_year, file_path, filename) VALUES (1, 'Legacy', 2017, 'D:\\Music\\Legacy', '01.mp3')",
            [],
        )
        .expect("legacy track");
        let legacy_release_year = "2017\02017";
        conn.execute(
            "INSERT INTO raw_tracks (id, title, release_year, file_path, filename) VALUES (1, 'Legacy', ?1, 'D:\\Music\\Legacy', '01.mp3')",
            [legacy_release_year],
        )
        .expect("legacy raw track");
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-batch-legacy-nul.tsv");

        build_batch_snapshot(
            &conn,
            &inbox,
            &[BatchAlbumInput {
                source: album,
                destination,
                action: BatchAlbumAction::Add,
            }],
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("batch snapshot");

        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b'\t')
            .quoting(false)
            .from_path(&output)
            .expect("read snapshot");
        let rows = reader.records().collect::<csv::Result<Vec<_>>>().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(&rows[0][11], legacy_release_year);
        assert_eq!(&rows[1][11], "2026");
        assert!(source_is_unchanged(&conn, &output).expect("batch guard"));
    }

    #[test]
    fn rejects_cataloged_non_mp3_audio_before_it_can_be_removed() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album folder");
        let album = album.canonicalize().expect("canonical album folder");
        write_tagged_mp3(&album.join("01.mp3"), "Album");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        conn.execute(
            "INSERT INTO tracks (id, title, album_unique_id, file_path, filename) VALUES (1, 'Lossless track', '77', ?1, '02.mpc')",
            [display_path(&album)],
        )
        .expect("cataloged non-MP3 row");
        conn.execute(
            "INSERT INTO raw_tracks (id, title, file_path, filename) VALUES (1, 'Lossless track', ?1, '02.mpc')",
            [display_path(&album)],
        )
        .expect("cataloged non-MP3 raw row");
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-mixed.tsv");

        let error = build_snapshot(
            &conn,
            &album,
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect_err("mixed catalog audio should fail");

        assert!(error.to_string().contains("cataloged non-MP3 audio"));
        assert!(!output.exists());
    }

    #[test]
    fn rejects_unrecognized_files_before_a_partial_album_can_be_staged() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album folder");
        write_tagged_mp3(&album.join("01.mp3"), "Album");
        fs::write(album.join("02.webm"), [1, 2, 3]).expect("unsupported audio");

        let error = scan_folder(&album, &AtomicBool::new(false))
            .expect_err("unrecognized physical file should fail closed");

        assert!(error.to_string().contains("unsupported non-MP3 file"));
    }

    #[test]
    fn bridge_snapshot_ignores_an_exact_retained_aurora_original_backup() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album folder");
        let track = album.join("01 - Track.mp3");
        write_tagged_mp3(&track, "Album");
        let retained = album.join(".01 - Track.mp3.aurora-42.original.backup");
        fs::copy(&track, &retained).expect("retained Aurora backup");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-aurora-sync-0123456789abcdef01234567.tsv");

        build_snapshot(
            &conn,
            &album,
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("bridge snapshot with retained Aurora backup");

        assert!(output.is_file());
        assert!(source_is_unchanged(&conn, &output).expect("apply guard fingerprint"));
    }

    #[test]
    fn ordinary_backup_files_are_not_allowed_as_album_sidecars() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album folder");
        write_tagged_mp3(&album.join("01.mp3"), "Album");
        fs::write(album.join("liner-notes.backup"), b"not Aurora owned").expect("ordinary backup");

        let error = scan_folder(&album, &AtomicBool::new(false))
            .expect_err("ordinary backup must fail closed");

        assert!(error.to_string().contains("unsupported non-MP3 file"));
    }

    #[test]
    fn aurora_backup_exception_requires_the_exact_owned_filename_grammar() {
        let temp = tempdir().expect("tempdir");
        let valid = temp.path().join(".01.mp3.aurora-42.original.backup");
        fs::write(&valid, b"backup").expect("valid fixture");
        assert!(is_safe_aurora_original_backup(&valid));

        for name in [
            "01.mp3.aurora-42.original.backup",
            ".01.flac.aurora-42.original.backup",
            ".01.mp3.aurora-0.original.backup",
            ".01.mp3.aurora-042.original.backup",
            ".01.mp3.aurora--1.original.backup",
            ".01.mp3.aurora-42.undo-current.backup",
            ".01.mp3.aurora-42.original.backup.extra",
        ] {
            let path = temp.path().join(name);
            fs::write(&path, b"near miss").expect("near-miss fixture");
            assert!(!is_safe_aurora_original_backup(&path), "{name}");
        }
    }

    #[test]
    fn apply_guard_detects_an_external_catalog_commit() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album folder");
        write_tagged_mp3(&album.join("01.mp3"), "Album");
        let database = temp.path().join("catalog.sqlite3");
        let mut conn = Connection::open(&database).expect("database");
        create_catalog(&conn);
        conn.execute(
            "INSERT INTO tracks (id, title, album_unique_id, file_path, filename) VALUES (1, 'Outside', '8', 'D:\\Music\\Other', 'outside.mp3')",
            [],
        )
        .expect("outside track");
        conn.execute(
            "INSERT INTO raw_tracks (id, title, file_path, filename) VALUES (1, 'Outside', 'D:\\Music\\Other', 'outside.mp3')",
            [],
        )
        .expect("outside raw track");
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-guard.tsv");
        build_snapshot(
            &conn,
            &album,
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("snapshot");
        let guard = prepare_source_apply_guard(&conn, output.to_string_lossy().as_ref())
            .expect("prepare guard")
            .expect("folder guard");

        conn.execute("INSERT INTO import_runs VALUES (2, 'running')", [])
            .expect("same-connection bookkeeping write");
        ensure_source_apply_guard(&conn, Some(&guard))
            .expect("same-connection bookkeeping must not invalidate catalog guard");

        let other = Connection::open(&database).expect("second connection");
        other
            .execute_batch(
                "CREATE TABLE provider_cache (value TEXT);
                 INSERT INTO provider_cache VALUES ('portrait');
                 INSERT INTO import_runs VALUES (3, 'running');
                 INSERT INTO import_runs VALUES (4, 'failed');
                 UPDATE tracks SET title = title;",
            )
            .expect("external writes that do not change the reviewed catalog");
        assert_ne!(sqlite_data_version(&conn).unwrap(), guard.data_version);
        let tx = conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .expect("immediate apply transaction");
        ensure_source_apply_guard(&tx, Some(&guard))
            .expect("external cache and bookkeeping writes must not invalidate the import");
        tx.rollback().unwrap();

        other
            .execute(
                "UPDATE tracks SET title = 'Changed elsewhere' WHERE id = 1",
                [],
            )
            .expect("external catalog change");
        let tx = conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .expect("immediate apply transaction");
        let error = ensure_source_apply_guard(&tx, Some(&guard))
            .expect_err("external catalog commit must invalidate apply guard");
        assert!(error.to_string().contains("active catalog changed"));
        assert!(error.downcast_ref::<PreparedCatalogChanged>().is_some());
        tx.rollback().unwrap();

        other
            .execute(
                "UPDATE tracks SET title = 'Outside', normalized_rating = 100 WHERE id = 1",
                [],
            )
            .expect("external rating change");
        let tx = conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .unwrap();
        assert!(ensure_source_apply_guard(&tx, Some(&guard))
            .unwrap_err()
            .downcast_ref::<PreparedCatalogChanged>()
            .is_some());
    }

    fn empty_catalog_apply_guard_fixture() -> (tempfile::TempDir, Connection, SourceApplyGuard) {
        let temp = tempdir().unwrap();
        let album = temp.path().join("Album");
        fs::create_dir(&album).unwrap();
        write_tagged_mp3(&album.join("01.mp3"), "Album");
        let conn = Connection::open(temp.path().join("catalog.sqlite3")).unwrap();
        create_catalog(&conn);
        conn.execute(
            "INSERT INTO albums (id, album_rating) VALUES ('retained', 80)",
            [],
        )
        .unwrap();
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-guard.tsv");
        build_snapshot(
            &conn,
            &album,
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .unwrap();
        let guard = prepare_source_apply_guard(&conn, output.to_string_lossy().as_ref())
            .unwrap()
            .unwrap();
        (temp, conn, guard)
    }

    #[test]
    fn apply_guard_rejects_a_completed_import_even_when_track_content_is_unchanged() {
        let (temp, mut conn, guard) = empty_catalog_apply_guard_fixture();
        let other = Connection::open(temp.path().join("catalog.sqlite3")).unwrap();
        other
            .execute("INSERT INTO import_runs VALUES (2, 'completed')", [])
            .unwrap();
        let tx = conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .unwrap();
        assert!(ensure_source_apply_guard(&tx, Some(&guard))
            .unwrap_err()
            .downcast_ref::<PreparedCatalogChanged>()
            .is_some());
    }

    #[test]
    fn apply_guard_rejects_an_independent_authoritative_album_rating_edit() {
        let (temp, mut conn, guard) = empty_catalog_apply_guard_fixture();
        let other = Connection::open(temp.path().join("catalog.sqlite3")).unwrap();
        other
            .execute(
                "UPDATE albums SET album_rating = 90 WHERE id = 'retained'",
                [],
            )
            .unwrap();
        let tx = conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .unwrap();
        assert!(ensure_source_apply_guard(&tx, Some(&guard))
            .unwrap_err()
            .downcast_ref::<PreparedCatalogChanged>()
            .is_some());
    }

    #[test]
    fn apply_guard_still_checks_source_files_after_an_unrelated_external_write() {
        let (temp, mut conn, guard) = empty_catalog_apply_guard_fixture();
        let other = Connection::open(temp.path().join("catalog.sqlite3")).unwrap();
        other
            .execute("INSERT INTO import_runs VALUES (2, 'running')", [])
            .unwrap();
        fs::write(temp.path().join("Album/01.mp3"), b"changed source").unwrap();
        let tx = conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .unwrap();
        let error = ensure_source_apply_guard(&tx, Some(&guard)).unwrap_err();
        assert!(error.to_string().contains("tagged album folder changed"));
    }

    #[test]
    fn rejects_a_linked_ancestor_of_the_selected_folder() {
        let temp = tempdir().expect("tempdir");
        let real = temp.path().join("real");
        let album = real.join("Album");
        fs::create_dir_all(&album).expect("real album folder");
        let alias = temp.path().join("alias");

        #[cfg(windows)]
        let link_result = std::os::windows::fs::symlink_dir(&real, &alias);
        #[cfg(unix)]
        let link_result = std::os::unix::fs::symlink(&real, &alias);
        #[cfg(not(any(windows, unix)))]
        return;

        if link_result.is_err() {
            return;
        }
        let selected = alias.join("Album");
        let error = ensure_source_root_is_not_linked(&selected)
            .expect_err("linked ancestor should be rejected before canonicalization");
        assert!(error.to_string().contains("passes through a linked"));
    }

    #[test]
    fn rejects_a_source_folder_replaced_with_a_link_after_snapshot() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album folder");
        write_tagged_mp3(&album.join("01.mp3"), "Album");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-replaced-root.tsv");
        build_snapshot(
            &conn,
            &album,
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("snapshot");
        let guard = prepare_source_apply_guard(&conn, output.to_string_lossy().as_ref())
            .expect("prepare guard")
            .expect("folder guard");

        let moved_album = temp.path().join("Moved album");
        fs::rename(&album, &moved_album).expect("move real album");
        #[cfg(windows)]
        let link_result = std::os::windows::fs::symlink_dir(&moved_album, &album);
        #[cfg(unix)]
        let link_result = std::os::unix::fs::symlink(&moved_album, &album);
        #[cfg(not(any(windows, unix)))]
        return;

        if link_result.is_err() {
            return;
        }
        let resume_error = source_is_unchanged(&conn, &output)
            .expect_err("resume check must reject a replacement link");
        assert!(resume_error.to_string().contains("passes through a linked"));
        let preflight_error = prepare_source_apply_guard(&conn, output.to_string_lossy().as_ref())
            .expect_err("apply preflight must reject a replacement link");
        assert!(preflight_error
            .to_string()
            .contains("passes through a linked"));
        let apply_error = ensure_source_apply_guard(&conn, Some(&guard))
            .expect_err("final apply guard must reject a replacement link");
        assert!(apply_error.to_string().contains("passes through a linked"));
    }

    #[test]
    fn path_matching_is_case_insensitive_and_directory_bounded() {
        let folder = Path::new(r"H:\Music\Album");
        assert!(path_is_within_folder(r"h:/music/album", folder));
        assert!(path_is_within_folder(r"H:\Music\Album\Disc 2", folder));
        assert!(!path_is_within_folder(r"H:\Music\Album Deluxe", folder));
    }

    #[test]
    fn partial_album_rating_uses_the_floored_musicbee_mean() {
        let fixture = |rating| ScannedTrack {
            path: PathBuf::from(r"H:\Music\Album\track.mp3"),
            display_artist: "Artist".to_owned(),
            album: "Album".to_owned(),
            genre: String::new(),
            love: String::new(),
            publisher: String::new(),
            rating,
            title: "Track".to_owned(),
            disc_number: Some(1),
            track_number: Some(1),
            year: "2026".to_owned(),
            release_year: "2026".to_owned(),
            file_path: r"H:\Music\Album".to_owned(),
            filename: "track.mp3".to_owned(),
            album_artist: "Artist".to_owned(),
            time: "3:00".to_owned(),
        };
        let tracks = vec![fixture(Some(5.0)), fixture(Some(5.0)), fixture(Some(4.0))];
        assert_eq!(calculated_album_rating(&tracks), Some(93));
    }

    #[test]
    fn cancellation_does_not_publish_a_partial_snapshot() {
        let temp = tempdir().expect("tempdir");
        let album = temp.path().join("Album");
        fs::create_dir(&album).expect("album folder");
        write_tagged_mp3(&album.join("01.mp3"), "Album");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-cancelled.tsv");
        let error = build_snapshot(
            &conn,
            &album,
            &output,
            &AtomicBool::new(true),
            &mut |_, _, _| {},
        )
        .expect_err("cancelled build");
        assert!(error.to_string().contains("cancelled safely"));
        assert!(!output.exists());
    }

    #[test]
    fn replacement_snapshot_matches_full_tdrc_date_against_catalog_year() {
        let temp = tempdir().expect("tempdir");
        let inbox = temp.path().join("Inbox");
        let source = inbox.join("Album Artist - Score Album (2026)");
        let destination = temp
            .path()
            .join("Library")
            .join("Album Artist - Score Album (2026)");
        fs::create_dir_all(&source).expect("source folder");
        fs::create_dir_all(&destination).expect("destination folder");
        let source_track = source.join("01.mp3");
        write_tagged_mp3(&source_track, "Score Album");
        let mut tag = Tag::read_from_path(&source_track).expect("read source tag");
        tag.set_text("TDRC", "2026-06-24");
        tag.write_to_path(&source_track, Version::Id3v24)
            .expect("write full tdrc");
        write_tagged_mp3(&destination.join("01.mp3"), "Score Album");
        let conn = Connection::open_in_memory().expect("database");
        create_catalog(&conn);
        conn.execute(
            "INSERT INTO tracks (id, display_artist, album_id, disc_number, album, love, rating, normalized_rating, title, track_number, year, release_year, album_unique_id, file_path, filename, album_artist_display, time_seconds) VALUES (1, 'Track Artist; Guest', 'stable-id', 1, 'Score Album', 'L', '3.5', 70, 'Track Title', 1, 2026, 2026, 'stable-id', ?1, '01.mp3', 'Album Artist', 125)",
            [display_path(&destination)],
        )
        .expect("catalog track");
        conn.execute(
            "INSERT INTO raw_tracks (id, disc_number, rating, track_number, year_value, release_year, file_path, filename, time_value, title) VALUES (1, '1', '3.5', '1', '2026', '2026', ?1, '01.mp3', '2:05', 'Track Title')",
            [display_path(&destination)],
        )
        .expect("raw catalog track");
        let output = temp
            .path()
            .join(SNAPSHOT_DIRECTORY)
            .join("album-folder-batch-replace-tdrc.tsv");

        let result = build_batch_snapshot(
            &conn,
            &inbox,
            &[BatchAlbumInput {
                source,
                destination: destination.clone(),
                action: BatchAlbumAction::Replace,
            }],
            &output,
            &AtomicBool::new(false),
            &mut |_, _, _| {},
        )
        .expect("replacement snapshot should match year from full TDRC date");

        assert_eq!(result.albums[0].action, BatchAlbumAction::Replace);
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b'\t')
            .quoting(false)
            .from_path(output)
            .expect("read replacement snapshot");
        let rows = reader.records().collect::<csv::Result<Vec<_>>>().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(&rows[0][10], "2026-06-24");
        assert_eq!(&rows[0][12], "stable-id");
    }

    #[test]
    fn replacement_year_key_normalizes_dates_and_rejects_mismatches() {
        assert_eq!(replacement_year_key("2026"), "2026");
        assert_eq!(replacement_year_key(" 2026-06-24 "), "2026");
        assert_eq!(replacement_year_key("2026-06"), "2026");
        assert_eq!(replacement_year_key("2026-06-24T12:30:00"), "2026");
        assert_eq!(replacement_year_key("2026.0"), "2026");
        assert_eq!(replacement_year_key("2025"), "2025");
        assert_eq!(replacement_year_key(""), "");
        assert_eq!(replacement_year_key("2026-00-24"), "2026-00-24");
        assert_eq!(replacement_year_key("Unknown"), "unknown");

        let make_scan = |year: &str| FolderScan {
            canonical_folder: PathBuf::from(r"C:\Inbox\Album"),
            fingerprint: FolderFingerprint {
                digest: String::new(),
                file_count: 1,
                total_bytes: 0,
            },
            tracks: vec![ScannedTrack {
                path: PathBuf::from(r"C:\Inbox\Album\01.mp3"),
                display_artist: "Artist".to_owned(),
                album: "Brothers In Arms".to_owned(),
                genre: String::new(),
                love: String::new(),
                publisher: String::new(),
                rating: None,
                title: "Track".to_owned(),
                disc_number: Some(1),
                track_number: Some(1),
                year: year.to_owned(),
                release_year: "2026".to_owned(),
                file_path: r"C:\Inbox\Album".to_owned(),
                filename: "01.mp3".to_owned(),
                album_artist: "Hideakira Kimura".to_owned(),
                time: "3:00".to_owned(),
            }],
        };
        let make_record = |year: &str| {
            let mut record = std::array::from_fn(|_| String::new());
            record[3] = "Brothers in Arms".to_owned();
            record[10] = year.to_owned();
            record[15] = "Hideakira Kimura".to_owned();
            record
        };
        let destination = Path::new(r"G:\_BACKUP\SCORES\Hideakira Kimura - Brothers in Arms (2026)");

        assert!(ensure_replacement_identity_matches(
            &make_scan("2026-06-24"),
            &[make_record("2026")],
            destination,
        )
        .is_ok());
        assert!(ensure_replacement_identity_matches(
            &make_scan("2026"),
            &[make_record("2026-06-24")],
            destination,
        )
        .is_ok());
        assert!(ensure_replacement_identity_matches(
            &make_scan("2026-06-24"),
            &[make_record("2026"), make_record("2026-06-24")],
            destination,
        )
        .is_ok());
        assert!(ensure_replacement_identity_matches(
            &make_scan("2026-06-24"),
            &[make_record("2025")],
            destination,
        )
        .is_err());
        assert!(ensure_replacement_identity_matches(
            &make_scan("2026-06-24"),
            &[make_record("")],
            destination,
        )
        .is_err());
        assert!(ensure_replacement_identity_matches(
            &make_scan("2026-00-24"),
            &[make_record("2026")],
            destination,
        )
        .is_err());
    }
}
