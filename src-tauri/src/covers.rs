use crate::db;
use crate::discogs;
use crate::models::{CoverImportProgress, CoverImportRequest, CoverImportSummary};
use anyhow::{anyhow, bail, Context, Result};
use chrono::Utc;
use id3::frame::PictureType;
use id3::Tag;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::Instant;
use tauri::{AppHandle, Manager};
use url::Url;
use tauri_specta::Event as _;

const SUPPORTED_ARCHIVE_EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "gif", "bmp"];
const COMPLETION_COVER_MAX_BYTES: usize = 5 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, PartialEq, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LibraryCompletionCoverEnrichment {
    pub candidate_id: String,
    #[specta(type = crate::wire_enums::LibraryCompletionCoverEnrichmentState)]
    pub state: String,
    #[specta(type = Option<crate::wire_enums::LibraryCompletionCoverEnrichmentProvider>)]
    pub provider: Option<String>,
    pub message: String,
    pub has_cover: bool,
    pub checked_at: String,
}

struct CompletionCoverSource {
    provider: String,
    source_id: String,
}

struct DownloadedCompletionCover {
    source_url: String,
    mime_type: String,
    extension: String,
    bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
struct AlbumCoverCandidate {
    album_id: String,
    file_path: Option<String>,
    filename: Option<String>,
}

#[derive(Debug, Clone)]
struct ArchiveCover {
    path: PathBuf,
    extension: String,
    mime_type: String,
}

#[derive(Debug, Clone)]
struct ExistingCover {
    source: String,
    cache_path: String,
}

#[derive(Debug, Clone)]
enum CoverPayload {
    ArchiveFile {
        path: PathBuf,
        extension: String,
        mime_type: String,
    },
    EmbeddedBytes {
        source_path: PathBuf,
        destination_path: PathBuf,
        extension: String,
        mime_type: String,
        bytes: Vec<u8>,
    },
}

#[derive(Debug, Clone, Default)]
struct CoverCounters {
    total_albums: u64,
    scanned_albums: u64,
    new_covers_found: u64,
    imported_covers: u64,
    relinked_covers: u64,
    skipped_existing: u64,
    missing_covers: u64,
}

pub(crate) fn import_added_album_covers_for_bridge(
    conn: &mut Connection,
    app_data_dir: &Path,
    source_path: &str,
    import_run_id: i64,
) -> Result<(u64, u64)> {
    let source_dir = resolve_source_dir(source_path)?;
    let cache_dir = app_data_dir.join("covers");
    fs::create_dir_all(&cache_dir)
        .with_context(|| format!("Could not create cover cache {}", cache_dir.display()))?;
    let albums = load_added_album_cover_candidates(conn, import_run_id)?;
    let counters = import_cover_candidates(
        conn,
        &source_dir,
        &cache_dir,
        albums,
        true,
        true,
        true,
        &mut |_| {},
    )?;
    Ok((counters.imported_covers, counters.missing_covers))
}

pub fn import_album_covers(
    app: AppHandle,
    request: CoverImportRequest,
) -> Result<CoverImportSummary> {
    let started = Instant::now();
    let result = run_cover_import(&app, request, started);
    if let Err(error) = &result {
        emit_progress(
            &app,
            "failed",
            &CoverCounters::default(),
            0.0,
            &format!("Cover import failed: {error}"),
        );
    }
    result
}

// Imported Windows catalog paths remain unchanged. Mac readers can use the
// configured archive root without reimporting the million-track catalog.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn mounted_archive_cover(root: &str, stored: &str) -> Option<PathBuf> {
    let root = Path::new(root);
    if !root.is_absolute() {
        return None;
    }
    let filename = stored.rsplit(['\\', '/']).next()?;
    if filename.is_empty() || filename == "." || filename == ".." {
        return None;
    }
    let root = root.canonicalize().ok()?;
    let candidate = root.join(filename).canonicalize().ok()?;
    (candidate.starts_with(&root) && candidate.is_file()).then_some(candidate)
}

pub fn enrich_library_completion_cover(
    app: AppHandle,
    candidate_id: String,
) -> Result<LibraryCompletionCoverEnrichment> {
    let candidate_id = validated_candidate_id(candidate_id)?;
    let (conn, _) = db::open(&app)?;
    let stored = conn
        .query_row(
            "
            SELECT outcome, musicbrainz_id, musicbrainz_outcome,
                   discogs_master_id, discogs_outcome, cover_state,
                   cover_provider, cover_cache_path, cover_message, cover_checked_at
            FROM library_completion_verifications
            WHERE candidate_key = ?1
            ",
            params![candidate_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, Option<String>>(8)?,
                    row.get::<_, Option<String>>(9)?,
                ))
            },
        )
        .optional()
        .context("Could not load the verified album for cover enrichment")?
        .context("Verify this album before enriching its cover.")?;

    if stored.0 != "verified" {
        bail!("Cover enrichment is available after the album is verified.")
    }
    if stored.5.as_deref() == Some("available") {
        if let Some(path) = stored.7.as_deref().map(Path::new) {
            if path.is_file() {
                return Ok(LibraryCompletionCoverEnrichment {
                    candidate_id,
                    state: "available".to_string(),
                    provider: stored.6,
                    message: stored
                        .8
                        .unwrap_or_else(|| "Provider artwork is cached locally.".to_string()),
                    has_cover: true,
                    checked_at: stored.9.unwrap_or_else(|| Utc::now().to_rfc3339()),
                });
            }
        }
    }

    let source = if stored.2.as_deref() == Some("verified") {
        stored.1.map(|source_id| CompletionCoverSource {
            provider: "musicbrainz".to_string(),
            source_id,
        })
    } else if stored.4.as_deref() == Some("verified") {
        stored.3.map(|source_id| CompletionCoverSource {
            provider: "discogs".to_string(),
            source_id,
        })
    } else {
        None
    }
    .context("The verified provider did not save an identifier for cover enrichment.")?;

    let checking_at = Utc::now().to_rfc3339();
    save_completion_cover_state(
        &conn,
        &candidate_id,
        "checking",
        Some(&source.provider),
        None,
        None,
        None,
        "Fetching provider artwork without changing album verification.",
        &checking_at,
    )?;
    drop(conn);

    let result = fetch_completion_cover(&source).and_then(|cover| match cover {
        Some(cover) => cache_completion_cover(&app, &candidate_id, cover).map(Some),
        None => Ok(None),
    });
    let (conn, _) = db::open(&app)?;
    let checked_at = Utc::now().to_rfc3339();
    match result {
        Ok(Some((source_url, cache_path, mime_type))) => {
            let message = match source.provider.as_str() {
                "musicbrainz" => "Cover Art Archive front artwork cached locally.",
                _ => "Discogs primary master artwork cached locally.",
            };
            save_completion_cover_state(
                &conn,
                &candidate_id,
                "available",
                Some(&source.provider),
                Some(&source_url),
                Some(&cache_path),
                Some(&mime_type),
                message,
                &checked_at,
            )?;
            crate::thumbnails::prewarm(
                app.path().app_data_dir()?.join("thumbs"),
                vec![(
                    format!("completion:{candidate_id}"),
                    PathBuf::from(&cache_path),
                    checked_at.clone(),
                )],
            );
            Ok(LibraryCompletionCoverEnrichment {
                candidate_id,
                state: "available".to_string(),
                provider: Some(source.provider),
                message: message.to_string(),
                has_cover: true,
                checked_at,
            })
        }
        Ok(None) => {
            let message = match source.provider.as_str() {
                "musicbrainz" => {
                    "Cover Art Archive has no selected front image for this release group."
                }
                _ => "Discogs has no image attached to this master.",
            };
            save_completion_cover_state(
                &conn,
                &candidate_id,
                "unavailable",
                Some(&source.provider),
                None,
                None,
                None,
                message,
                &checked_at,
            )?;
            Ok(LibraryCompletionCoverEnrichment {
                candidate_id,
                state: "unavailable".to_string(),
                provider: Some(source.provider),
                message: message.to_string(),
                has_cover: false,
                checked_at,
            })
        }
        Err(error) => {
            let message = format!("Cover enrichment failed: {error}");
            save_completion_cover_state(
                &conn,
                &candidate_id,
                "failed",
                Some(&source.provider),
                None,
                None,
                None,
                &message,
                &checked_at,
            )?;
            Ok(LibraryCompletionCoverEnrichment {
                candidate_id,
                state: "failed".to_string(),
                provider: Some(source.provider),
                message,
                has_cover: false,
                checked_at,
            })
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn save_completion_cover_state(
    conn: &Connection,
    candidate_id: &str,
    state: &str,
    provider: Option<&str>,
    source_url: Option<&str>,
    cache_path: Option<&str>,
    mime_type: Option<&str>,
    message: &str,
    checked_at: &str,
) -> Result<()> {
    let changed = conn.execute(
        "
        UPDATE library_completion_verifications
        SET cover_state = ?2,
            cover_provider = ?3,
            cover_source_url = ?4,
            cover_cache_path = ?5,
            cover_mime_type = ?6,
            cover_message = ?7,
            cover_checked_at = ?8
        WHERE candidate_key = ?1
        ",
        params![
            candidate_id,
            state,
            provider,
            source_url,
            cache_path,
            mime_type,
            message,
            checked_at,
        ],
    )?;
    if changed != 1 {
        bail!("The verified album is no longer available for cover enrichment.")
    }
    Ok(())
}

fn validated_candidate_id(candidate_id: String) -> Result<String> {
    let candidate_id = candidate_id.trim().to_string();
    if candidate_id.is_empty() || candidate_id.chars().count() > 800 {
        bail!("The Library Completion candidate identifier is invalid.")
    }
    Ok(candidate_id)
}

fn fetch_completion_cover(
    source: &CompletionCoverSource,
) -> Result<Option<DownloadedCompletionCover>> {
    let url = match source.provider.as_str() {
        "musicbrainz" => {
            if !valid_musicbrainz_id(&source.source_id) {
                bail!("The MusicBrainz release-group identifier is invalid.")
            }
            format!(
                "https://coverartarchive.org/release-group/{}/front-500",
                source.source_id
            )
        }
        "discogs" => match discogs::master_cover_url(&source.source_id)? {
            Some(url) => url,
            None => return Ok(None),
        },
        _ => bail!("The cover provider is not supported."),
    };
    download_completion_cover(&url)
}

fn download_completion_cover(url: &str) -> Result<Option<DownloadedCompletionCover>> {
    validate_remote_cover_url(url)?;
    let response = crate::http::get(url)
        .set("Accept", "image/jpeg,image/png")
        .call();
    let response = match response {
        Ok(response) => response,
        Err(ureq::Error::Status(404, _)) => return Ok(None),
        Err(ureq::Error::Status(429 | 503, _)) => {
            bail!("the artwork provider is temporarily rate limited")
        }
        Err(ureq::Error::Status(status, _)) => {
            bail!("the artwork provider returned status {status}")
        }
        Err(ureq::Error::Transport(_)) => bail!("the artwork provider could not be reached"),
    };
    validate_remote_cover_url(response.get_url())?;
    if let Some(length) = response
        .header("Content-Length")
        .and_then(|value| value.parse::<usize>().ok())
    {
        if length > COMPLETION_COVER_MAX_BYTES {
            bail!("the provider image is larger than the 5 MB safety limit")
        }
    }
    let mime_type = response
        .header("Content-Type")
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let extension = match mime_type.as_str() {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/png" => "png",
        _ => bail!("the provider returned an unsupported image type"),
    };
    let source_url = response.get_url().to_string();
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take((COMPLETION_COVER_MAX_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .context("Could not read the provider artwork")?;
    if bytes.is_empty() || bytes.len() > COMPLETION_COVER_MAX_BYTES {
        bail!("the provider image is empty or larger than the 5 MB safety limit")
    }
    Ok(Some(DownloadedCompletionCover {
        source_url,
        mime_type,
        extension: extension.to_string(),
        bytes,
    }))
}

fn cache_completion_cover(
    app: &AppHandle,
    candidate_id: &str,
    cover: DownloadedCompletionCover,
) -> Result<(String, String, String)> {
    let cache_dir = cover_cache_dir(app)?.join("library-completion");
    fs::create_dir_all(&cache_dir)
        .with_context(|| format!("Could not create cover cache {}", cache_dir.display()))?;
    let cache_stem = cover_cache_stem(candidate_id);
    let destination = cache_dir.join(format!("{cache_stem}.{}", cover.extension));
    crate::thumbnails::with_source_write(|| {
        remove_stale_cache_files(&cache_dir, &cache_stem, Some(&destination))?;
        fs::write(&destination, &cover.bytes)?;
        Ok(())
    })
        .with_context(|| format!("Could not cache cover {}", destination.display()))?;
    Ok((
        cover.source_url,
        destination.display().to_string(),
        cover.mime_type,
    ))
}

fn validate_remote_cover_url(value: &str) -> Result<()> {
    let url = Url::parse(value).context("The provider returned an invalid artwork URL")?;
    if url.scheme() != "https" {
        bail!("The provider artwork URL is not secure.")
    }
    let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
    let trusted = host == "coverartarchive.org"
        || host == "archive.org"
        || host.ends_with(".archive.org")
        || host == "i.discogs.com";
    if !trusted {
        bail!("The provider artwork URL uses an untrusted host.")
    }
    Ok(())
}

fn valid_musicbrainz_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 36
        && bytes.iter().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                *byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

fn run_cover_import(
    app: &AppHandle,
    request: CoverImportRequest,
    started: Instant,
) -> Result<CoverImportSummary> {
    let source_dir = resolve_source_dir(&request.source_path)?;
    let cache_dir = cover_cache_dir(app)?;
    fs::create_dir_all(&cache_dir)
        .with_context(|| format!("Could not create cover cache {}", cache_dir.display()))?;

    let (mut conn, _) = db::open(app)?;
    let albums = load_album_cover_candidates(&conn)?;
    let initial_counters = CoverCounters {
        total_albums: albums.len() as u64,
        ..CoverCounters::default()
    };

    emit_progress(
        app,
        "running",
        &initial_counters,
        0.0,
        "Scanning album folders for cover art.",
    );

    let counters = import_cover_candidates(
        &mut conn,
        &source_dir,
        &cache_dir,
        albums,
        request.replace_existing,
        request.extract_embedded_fallback,
        false,
        &mut |counters| maybe_emit_running_progress(app, counters),
    )?;

    let duration_ms = started.elapsed().as_millis();
    emit_progress(
        app,
        "completed",
        &counters,
        100.0,
        "Cover import completed.",
    );

    Ok(CoverImportSummary {
        total_albums: counters.total_albums,
        scanned_albums: counters.scanned_albums,
        new_covers_found: counters.new_covers_found,
        imported_covers: counters.imported_covers,
        relinked_covers: counters.relinked_covers,
        skipped_existing: counters.skipped_existing,
        missing_covers: counters.missing_covers,
        duration_ms,
    })
}

fn import_cover_candidates(
    conn: &mut Connection,
    source_dir: &Path,
    cache_dir: &Path,
    albums: Vec<AlbumCoverCandidate>,
    replace_existing: bool,
    extract_embedded_fallback: bool,
    prefer_embedded: bool,
    progress: &mut dyn FnMut(&CoverCounters),
) -> Result<CoverCounters> {
    let archive_index = build_archive_index(source_dir)?;
    let existing_covers = load_existing_covers(conn)?;
    let mut warm_sources = Vec::new();
    let mut counters = CoverCounters {
        total_albums: albums.len() as u64,
        ..CoverCounters::default()
    };

    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .context("Could not start cover import transaction")?;
    let mut upsert_cover = tx.prepare(
        "
        INSERT INTO album_covers (
            album_id, source, source_path, cache_path, mime_type, extension,
            file_size_bytes, imported_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8
        )
        ON CONFLICT(album_id) DO UPDATE SET
            source = excluded.source,
            source_path = excluded.source_path,
            cache_path = excluded.cache_path,
            mime_type = excluded.mime_type,
            extension = excluded.extension,
            file_size_bytes = excluded.file_size_bytes,
            imported_at = excluded.imported_at
        ",
    )?;

    for album in albums {
        crate::jobs::checkpoint()?;
        counters.scanned_albums += 1;

        let embedded = if prefer_embedded {
            extract_embedded_cover(&album, source_dir)?
        } else {
            None
        };
        let payload = match embedded {
            Some(payload) => Some(payload),
            None => find_cover_for_album(
                &album,
                &archive_index,
                &source_dir,
                extract_embedded_fallback,
            )?,
        };
        match payload {
            Some(payload) => {
                let existing_cover = existing_covers.get(&album.album_id);
                if !replace_existing && existing_cover_matches_payload(existing_cover, &payload) {
                    counters.skipped_existing += 1;
                    progress(&counters);
                    continue;
                }

                if existing_cover
                    .map(has_valid_existing_cover)
                    .unwrap_or(false)
                {
                    counters.relinked_covers += 1;
                } else {
                    counters.new_covers_found += 1;
                }

                let imported = import_cover_payload(&cache_dir, &album.album_id, payload)?;
                let imported_at = Utc::now().to_rfc3339();
                warm_sources.push((
                    format!("album:{}", album.album_id),
                    PathBuf::from(&imported.cache_path),
                    imported_at.clone(),
                ));
                upsert_cover.execute(params![
                    &album.album_id,
                    imported.source,
                    imported.source_path,
                    imported.cache_path,
                    imported.mime_type,
                    imported.extension,
                    imported.file_size_bytes,
                    imported_at,
                ])?;
                counters.imported_covers += 1;
            }
            None => {
                if !replace_existing
                    && existing_covers
                        .get(&album.album_id)
                        .map(has_valid_existing_cover)
                        .unwrap_or(false)
                {
                    counters.skipped_existing += 1;
                } else {
                    counters.missing_covers += 1;
                }
            }
        }

        progress(&counters);
    }

    drop(upsert_cover);
    tx.commit()
        .context("Could not commit cover import transaction")?;

    if let Some(app_data) = cache_dir.parent() {
        crate::thumbnails::prewarm(app_data.join("thumbs"), warm_sources);
    }

    Ok(counters)
}

fn cover_cache_dir(app: &AppHandle) -> Result<PathBuf> {
    Ok(app
        .path()
        .app_data_dir()
        .context("Could not resolve the app data directory")?
        .join("covers"))
}

fn resolve_source_dir(source_path: &str) -> Result<PathBuf> {
    let trimmed = source_path.trim();
    if trimmed.is_empty() {
        bail!("Choose a cover source folder before starting cover import");
    }

    let provided = PathBuf::from(trimmed);
    let candidates = if provided.is_absolute() {
        vec![provided]
    } else {
        let cwd = std::env::current_dir().context("Could not read current working directory")?;
        let mut candidates = vec![cwd.join(&provided)];
        if let Some(parent) = cwd.parent() {
            candidates.push(parent.join(&provided));
        }
        candidates
    };

    let source_dir = candidates
        .into_iter()
        .find(|candidate| candidate.is_dir())
        .map(|candidate| candidate.canonicalize().unwrap_or(candidate))
        .ok_or_else(|| anyhow!("Could not find cover source folder: {source_path}"))?;

    Ok(source_dir)
}

fn build_archive_index(source_dir: &Path) -> Result<HashMap<String, ArchiveCover>> {
    let mut index = HashMap::new();
    for entry in fs::read_dir(source_dir).with_context(|| {
        format!(
            "Could not read cover source folder {}",
            source_dir.display()
        )
    })? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }

        let path = entry.path();
        let Some(extension) = normalized_extension(&path) else {
            continue;
        };
        if !SUPPORTED_ARCHIVE_EXTENSIONS.contains(&extension.as_str()) {
            continue;
        }

        let Some(stem) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        let Some(mime_type) = mime_type_for_extension(&extension) else {
            continue;
        };

        index
            .entry(normalize_cover_key(stem))
            .or_insert(ArchiveCover {
                path,
                extension: canonical_image_extension(&extension).to_string(),
                mime_type: mime_type.to_string(),
            });
    }
    Ok(index)
}

fn load_album_cover_candidates(conn: &Connection) -> Result<Vec<AlbumCoverCandidate>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            a.id,
            t.file_path,
            t.filename
        FROM albums a
        LEFT JOIN tracks t ON t.id = (
            SELECT tx.id
            FROM tracks tx
            WHERE tx.album_id = a.id
            ORDER BY
                COALESCE(tx.disc_number, 999999),
                COALESCE(tx.track_number, 999999),
                tx.id
            LIMIT 1
        )
        ORDER BY
            a.album_artist_display COLLATE NOCASE,
            a.year,
            a.album COLLATE NOCASE,
            a.id
        ",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(AlbumCoverCandidate {
            album_id: row.get(0)?,
            file_path: row.get(1)?,
            filename: row.get(2)?,
        })
    })?;

    rows.collect::<rusqlite::Result<Vec<_>>>()
        .context("Could not load albums for cover import")
}

fn load_added_album_cover_candidates(
    conn: &Connection,
    import_run_id: i64,
) -> Result<Vec<AlbumCoverCandidate>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            a.id,
            t.file_path,
            t.filename
        FROM albums a
        LEFT JOIN tracks t ON t.id = (
            SELECT tx.id
            FROM tracks tx
            WHERE tx.album_id = a.id
            ORDER BY
                COALESCE(tx.disc_number, 999999),
                COALESCE(tx.track_number, 999999),
                tx.id
            LIMIT 1
        )
        WHERE EXISTS (
            SELECT 1
            FROM library_updates updates
            WHERE updates.import_run_id = ?1
              AND updates.change_kind IN ('new', 'changed')
              AND updates.album_id = a.id
        )
        ORDER BY a.id
        ",
    )?;
    let rows = stmt.query_map(params![import_run_id], |row| {
        Ok(AlbumCoverCandidate {
            album_id: row.get(0)?,
            file_path: row.get(1)?,
            filename: row.get(2)?,
        })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .context("Could not load newly added albums for automatic cover import")
}

fn load_existing_covers(conn: &Connection) -> Result<HashMap<String, ExistingCover>> {
    let mut stmt = conn.prepare(
        "
        SELECT album_id, source, cache_path
        FROM album_covers
        ",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            ExistingCover {
                source: row.get(1)?,
                cache_path: row.get(2)?,
            },
        ))
    })?;

    rows.collect::<rusqlite::Result<HashMap<_, _>>>()
        .context("Could not load existing cover metadata")
}

fn has_valid_existing_cover(cover: &ExistingCover) -> bool {
    Path::new(&cover.cache_path).is_file()
}

fn existing_cover_matches_payload(
    existing_cover: Option<&ExistingCover>,
    payload: &CoverPayload,
) -> bool {
    let Some(existing_cover) = existing_cover else {
        return false;
    };
    if !has_valid_existing_cover(existing_cover) {
        return false;
    }

    match payload {
        CoverPayload::ArchiveFile { path, .. } => {
            existing_cover.source == "archive"
                && paths_equal(Path::new(&existing_cover.cache_path), path)
        }
        CoverPayload::EmbeddedBytes {
            destination_path, ..
        } => {
            existing_cover.source == "embedded"
                && paths_equal(Path::new(&existing_cover.cache_path), destination_path)
        }
    }
}

fn find_cover_for_album(
    album: &AlbumCoverCandidate,
    archive_index: &HashMap<String, ArchiveCover>,
    source_dir: &Path,
    extract_embedded_fallback: bool,
) -> Result<Option<CoverPayload>> {
    if let Some(folder_name) = album.file_path.as_deref().and_then(folder_name_from_path) {
        let key = normalize_cover_key(&folder_name);
        if let Some(archive_cover) = archive_index.get(&key) {
            return Ok(Some(CoverPayload::ArchiveFile {
                path: archive_cover.path.clone(),
                extension: archive_cover.extension.clone(),
                mime_type: archive_cover.mime_type.clone(),
            }));
        }
    }

    if extract_embedded_fallback {
        return extract_embedded_cover(album, source_dir);
    }

    Ok(None)
}

fn folder_name_from_path(file_path: &str) -> Option<String> {
    let trimmed = file_path
        .trim()
        .trim_end_matches(|character| character == '\\' || character == '/');
    if trimmed.is_empty() {
        return None;
    }

    Path::new(trimmed)
        .file_name()
        .and_then(|value| value.to_str())
        .map(str::to_string)
        .or_else(|| {
            trimmed
                .rsplit(|character| character == '\\' || character == '/')
                .next()
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        })
}

fn extract_embedded_cover(
    album: &AlbumCoverCandidate,
    cover_source_dir: &Path,
) -> Result<Option<CoverPayload>> {
    let Some(folder_name) = album.file_path.as_deref().and_then(folder_name_from_path) else {
        return Ok(None);
    };
    let Some(track_path) = representative_track_path(album) else {
        return Ok(None);
    };
    if normalized_extension(&track_path).as_deref() != Some("mp3") || !track_path.is_file() {
        return Ok(None);
    }

    let tag = match Tag::read_from_path(&track_path) {
        Ok(tag) => tag,
        Err(_) => return Ok(None),
    };

    // Front covers first, then any other picture. The first intact one wins; a
    // cut-off JPEG is only used when the file has nothing better.
    let is_front = |picture: &&id3::frame::Picture| picture.picture_type == PictureType::CoverFront;
    let mut cut_off = None;
    let mut intact = None;
    for picture in tag
        .pictures()
        .filter(is_front)
        .chain(tag.pictures().filter(|picture| !is_front(picture)))
    {
        let Some(cover) = archivable_picture(&picture.data) else {
            continue;
        };
        if is_cut_off_jpeg(&picture.data) {
            cut_off.get_or_insert(cover);
        } else {
            intact = Some(cover);
            break;
        }
    }
    let Some((extension, mime_type, bytes)) = intact.or(cut_off) else {
        return Ok(None);
    };

    Ok(Some(CoverPayload::EmbeddedBytes {
        source_path: track_path,
        destination_path: cover_source_dir.join(format!("{folder_name}.{extension}")),
        extension,
        mime_type,
        bytes,
    }))
}

/// The extension, MIME type and bytes to archive for an embedded picture, or
/// `None` when it cannot be decoded. The format comes from the content, because
/// tags sometimes give the wrong type. WebP becomes JPEG, because not every app
/// that reads the archive can open WebP.
fn archivable_picture(data: &[u8]) -> Option<(String, String, Vec<u8>)> {
    use image::ImageFormat;
    let format = image::guess_format(data).ok()?;
    let (extension, mime_type) = match format {
        ImageFormat::Jpeg | ImageFormat::WebP => ("jpg", "image/jpeg"),
        ImageFormat::Png => ("png", "image/png"),
        ImageFormat::Gif => ("gif", "image/gif"),
        ImageFormat::Bmp => ("bmp", "image/bmp"),
        _ => return None,
    };
    let bytes = if format == ImageFormat::WebP {
        webp_to_jpeg(data).ok()?
    } else {
        image::load_from_memory_with_format(data, format).ok()?;
        data.to_vec()
    };
    Some((extension.to_string(), mime_type.to_string(), bytes))
}

/// Whether this is a JPEG without an end marker after its image data. The
/// decoder accepts those and leaves the missing part blank.
fn is_cut_off_jpeg(data: &[u8]) -> bool {
    if !data.starts_with(&[0xff, 0xd8]) {
        return false;
    }
    // Step over the header segments, since an EXIF thumbnail in one of them
    // has an end marker of its own.
    let mut at = 2;
    while let Some(&[0xff, marker, high, low]) = data.get(at..at + 4) {
        if marker == 0xff {
            at += 1; // Padding before a marker.
            continue;
        }
        at += 2 + usize::from(u16::from_be_bytes([high, low]));
        if marker == 0xda {
            return !data
                .get(at..)
                .is_some_and(|scan| scan.windows(2).any(|pair| pair == [0xff, 0xd9]));
        }
    }
    true
}

fn webp_to_jpeg(data: &[u8]) -> image::ImageResult<Vec<u8>> {
    let mut pixels =
        image::load_from_memory_with_format(data, image::ImageFormat::WebP)?.into_rgba8();
    // JPEG has no transparency, so show see-through areas on white.
    for pixel in pixels.pixels_mut() {
        let alpha = u32::from(pixel[3]);
        for channel in 0..3 {
            let blended = u32::from(pixel[channel]) * alpha + 255 * (255 - alpha);
            pixel[channel] = (blended / 255) as u8;
        }
    }
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 92)
        .encode_image(&image::DynamicImage::ImageRgba8(pixels).into_rgb8())?;
    Ok(jpeg)
}

fn representative_track_path(album: &AlbumCoverCandidate) -> Option<PathBuf> {
    let file_path = album.file_path.as_deref()?.trim();
    let filename = album.filename.as_deref()?.trim();
    if file_path.is_empty() || filename.is_empty() {
        return None;
    }

    Some(PathBuf::from(file_path).join(filename))
}

struct ImportedCover {
    source: String,
    source_path: String,
    cache_path: String,
    mime_type: String,
    extension: String,
    file_size_bytes: i64,
}

fn import_cover_payload(
    cache_dir: &Path,
    album_id: &str,
    payload: CoverPayload,
) -> Result<ImportedCover> {
    let cache_stem = cover_cache_stem(album_id);
    let (source, source_path, extension, mime_type, destination) = match &payload {
        CoverPayload::ArchiveFile {
            path,
            extension,
            mime_type,
        } => (
            "archive".to_string(),
            path.display().to_string(),
            extension.clone(),
            mime_type.clone(),
            path.clone(),
        ),
        CoverPayload::EmbeddedBytes {
            source_path,
            destination_path,
            extension,
            mime_type,
            ..
        } => (
            "embedded".to_string(),
            source_path.display().to_string(),
            extension.clone(),
            mime_type.clone(),
            destination_path.clone(),
        ),
    };

    crate::thumbnails::with_source_write(|| {
        remove_stale_cache_files(cache_dir, &cache_stem, Some(&destination))?;
        match payload {
            CoverPayload::ArchiveFile { .. } => {}
            CoverPayload::EmbeddedBytes { bytes, .. } => {
                let parent = destination
                    .parent()
                    .ok_or_else(|| anyhow!("Cover has no archive directory"))?;
                let mut staged = tempfile::NamedTempFile::new_in(parent)?;
                staged.write_all(&bytes)?;
                staged.as_file().sync_all()?;
                staged.persist(&destination)
                    .with_context(|| format!("Could not write cover {}", destination.display()))?;
            }
        }
        Ok(())
    })?;

    let file_size_bytes = fs::metadata(&destination)
        .with_context(|| format!("Could not read cover metadata {}", destination.display()))?
        .len() as i64;

    Ok(ImportedCover {
        source,
        source_path,
        cache_path: destination.display().to_string(),
        mime_type,
        extension,
        file_size_bytes,
    })
}

fn remove_stale_cache_files(
    cache_dir: &Path,
    cache_stem: &str,
    destination: Option<&Path>,
) -> Result<()> {
    for extension in SUPPORTED_ARCHIVE_EXTENSIONS {
        let extension = canonical_image_extension(extension);
        let stale_path = cache_dir.join(format!("{cache_stem}.{extension}"));
        let is_destination = destination
            .map(|destination| paths_equal(&stale_path, destination))
            .unwrap_or(false);
        if !is_destination && stale_path.is_file() {
            fs::remove_file(&stale_path).with_context(|| {
                format!("Could not remove stale cover {}", stale_path.display())
            })?;
        }
    }
    Ok(())
}

fn paths_equal(left: &Path, right: &Path) -> bool {
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => left == right,
    }
}

fn cover_cache_stem(album_id: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(album_id.as_bytes());
    hex::encode(hasher.finalize())
}

fn normalized_extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|value| value.to_str())
        .map(|value| value.trim_start_matches('.').to_ascii_lowercase())
        .filter(|value| !value.is_empty())
}

fn normalize_cover_key(value: &str) -> String {
    value.trim().to_lowercase()
}

fn canonical_image_extension(extension: &str) -> &str {
    match extension {
        "jpeg" => "jpg",
        other => other,
    }
}

fn mime_type_for_extension(extension: &str) -> Option<&'static str> {
    match canonical_image_extension(extension) {
        "jpg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "gif" => Some("image/gif"),
        "bmp" => Some("image/bmp"),
        _ => None,
    }
}

fn maybe_emit_running_progress(app: &AppHandle, counters: &CoverCounters) {
    if counters.scanned_albums % 250 == 0 || counters.scanned_albums == counters.total_albums {
        emit_progress(
            app,
            "running",
            counters,
            progress_percent(counters),
            "Scanning album folders for cover art.",
        );
    }
}

fn progress_percent(counters: &CoverCounters) -> f64 {
    if counters.total_albums == 0 {
        100.0
    } else {
        counters.scanned_albums as f64 / counters.total_albums as f64 * 100.0
    }
}

fn emit_progress(
    app: &AppHandle,
    status: &str,
    counters: &CoverCounters,
    percent: f64,
    message: &str,
) {
    crate::jobs::progress(counters.scanned_albums as i64,counters.total_albums as i64,message);
    let _ = crate::events::CoverImportProgressEvent(CoverImportProgress {
            status: status.to_string(),
            total_albums: counters.total_albums,
            scanned_albums: counters.scanned_albums,
            new_covers_found: counters.new_covers_found,
            imported_covers: counters.imported_covers,
            relinked_covers: counters.relinked_covers,
            skipped_existing: counters.skipped_existing,
            missing_covers: counters.missing_covers,
            percent,
            message: message.to_string(),
        }).emit(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use id3::{TagLike, Version};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn completion_cover_urls_are_limited_to_provider_hosts() {
        assert!(validate_remote_cover_url(
            "https://coverartarchive.org/release-group/48140466-cff6-3222-bd55-63c27e43190d/front-500"
        )
        .is_ok());
        assert!(
            validate_remote_cover_url("https://ia801.example.us.archive.org/cover.jpg").is_ok()
        );
        assert!(validate_remote_cover_url("https://i.discogs.com/cover.jpeg").is_ok());
        assert!(validate_remote_cover_url("http://i.discogs.com/cover.jpeg").is_err());
        assert!(validate_remote_cover_url("https://evilarchive.org/cover.jpg").is_err());
    }

    #[test]
    fn completion_cover_release_group_ids_require_uuid_shape() {
        assert!(valid_musicbrainz_id("48140466-cff6-3222-bd55-63c27e43190d"));
        assert!(!valid_musicbrainz_id("../../cover.jpg"));
        assert!(!valid_musicbrainz_id(
            "48140466-cff6-3222-bd55-63c27e43190z"
        ));
    }

    fn encoded(size: u32, format: image::ImageFormat) -> Vec<u8> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_fn(size, size, |x, y| {
            image::Rgb([(x * 7) as u8, (y * 3) as u8, (x * y) as u8])
        })
        .write_to(&mut bytes, format)
        .unwrap();
        bytes.into_inner()
    }

    fn webp(pixel: [u8; 4]) -> Vec<u8> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(8, 8, image::Rgba(pixel))
            .write_to(&mut bytes, image::ImageFormat::WebP)
            .unwrap();
        bytes.into_inner()
    }

    fn embedded_cover(pictures: &[(&str, PictureType, Vec<u8>)]) -> Option<(PathBuf, Vec<u8>)> {
        let dir = tempfile::tempdir().unwrap();
        let mut tag = Tag::new();
        for (mime_type, picture_type, data) in pictures {
            tag.add_frame(id3::frame::Picture {
                mime_type: mime_type.to_string(),
                picture_type: *picture_type,
                description: String::new(),
                data: data.clone(),
            });
        }
        fs::write(dir.path().join("01.mp3"), []).unwrap();
        tag.write_to_path(dir.path().join("01.mp3"), Version::Id3v23)
            .unwrap();
        let album = AlbumCoverCandidate {
            album_id: "album".to_string(),
            file_path: Some(dir.path().display().to_string()),
            filename: Some("01.mp3".to_string()),
        };
        match extract_embedded_cover(&album, Path::new("archive")).unwrap()? {
            CoverPayload::EmbeddedBytes {
                destination_path,
                extension,
                mime_type,
                bytes,
                ..
            } => {
                assert_eq!((extension.as_str(), mime_type.as_str()), ("jpg", "image/jpeg"));
                Some((destination_path, bytes))
            }
            CoverPayload::ArchiveFile { .. } => panic!("expected embedded art"),
        }
    }

    #[test]
    fn embedded_webp_front_cover_is_archived_as_jpeg() {
        let small_jpeg = encoded(8, image::ImageFormat::Jpeg);
        // The WebP front cover wins over another JPEG, also when mislabelled.
        for mime_type in ["image/webp", "image/jpeg"] {
            let (path, bytes) = embedded_cover(&[
                ("image/jpeg", PictureType::Other, small_jpeg.clone()),
                (mime_type, PictureType::CoverFront, webp([200, 30, 30, 255])),
            ])
            .unwrap();
            assert_eq!(path.extension().unwrap(), "jpg");
            assert_eq!(image::guess_format(&bytes).unwrap(), image::ImageFormat::Jpeg);
            let pixel = image::load_from_memory(&bytes).unwrap().into_rgb8()[(4, 4)];
            assert!(pixel[0] > 180 && pixel[1] < 50, "{pixel:?}");
        }
        // Transparent art ends up on white.
        let (_, bytes) =
            embedded_cover(&[("image/webp", PictureType::CoverFront, webp([0, 0, 0, 0]))]).unwrap();
        assert!(image::load_from_memory(&bytes).unwrap().into_rgb8()[(4, 4)][0] > 250);
    }

    #[test]
    fn unusable_front_cover_falls_back_to_another_picture() {
        let small_jpeg = encoded(8, image::ImageFormat::Jpeg);
        let broken = b"RIFF\x04\0\0\0WEBPnope".to_vec();
        let front = ("image/webp", PictureType::CoverFront, broken);
        assert!(embedded_cover(&[front.clone()]).is_none());
        let other = ("image/jpeg", PictureType::Other, small_jpeg.clone());
        assert_eq!(embedded_cover(&[front, other]).unwrap().1, small_jpeg);
    }

    #[test]
    fn intact_picture_wins_over_a_broken_jpeg_or_png_front_cover() {
        let other_jpeg = encoded(8, image::ImageFormat::Jpeg);
        let other = ("image/jpeg", PictureType::Other, other_jpeg.clone());
        let jpeg = encoded(64, image::ImageFormat::Jpeg);
        let png = encoded(64, image::ImageFormat::Png);
        let cut_jpeg = jpeg[..jpeg.len() / 2].to_vec();
        // The decoder accepts this one, so decoding alone would not catch it.
        assert!(image::load_from_memory(&cut_jpeg).is_ok());

        for broken in [
            cut_jpeg.clone(),
            jpeg[..40].to_vec(),
            png[..png.len() / 2].to_vec(),
        ] {
            let front = ("image/jpeg", PictureType::CoverFront, broken);
            let cover = embedded_cover(&[front, other.clone()]).unwrap();
            assert_eq!(cover.1, other_jpeg);
        }

        // An intact front cover still wins.
        let front = ("image/jpeg", PictureType::CoverFront, jpeg.clone());
        assert_eq!(embedded_cover(&[other, front]).unwrap().1, jpeg);

        // Alone, a partly readable cover is better than none; an unreadable one is not.
        let front = ("image/jpeg", PictureType::CoverFront, cut_jpeg.clone());
        assert_eq!(embedded_cover(&[front]).unwrap().1, cut_jpeg);
        let front = ("image/png", PictureType::CoverFront, png[..40].to_vec());
        assert!(embedded_cover(&[front]).is_none());
    }

    #[test]
    fn exif_thumbnail_end_marker_does_not_hide_a_cut_off_jpeg() {
        let jpeg = encoded(64, image::ImageFormat::Jpeg);
        let mut with_thumbnail = vec![0xff, 0xd8, 0xff, 0xe1, 0, 6, 0xff, 0xd8, 0xff, 0xd9];
        with_thumbnail.extend(&jpeg[2..]);
        assert!(!is_cut_off_jpeg(&with_thumbnail));
        assert!(is_cut_off_jpeg(&with_thumbnail[..with_thumbnail.len() / 2]));
        // Extra bytes after the image are harmless.
        with_thumbnail.extend([0; 16]);
        assert!(!is_cut_off_jpeg(&with_thumbnail));
    }

    #[test]
    fn bridge_cover_import_targets_new_albums_and_archives_embedded_art() {
        let token = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("music-library-bridge-cover-{token}"));
        let album_folder = root.join("library").join("Artist - New Album (2026)");
        let cover_archive = root.join("AlbumCovers");
        let app_data = root.join("app-data");
        fs::create_dir_all(&album_folder).expect("create album folder");
        fs::create_dir_all(&cover_archive).expect("create cover archive");
        let track_path = album_folder.join("01 - Track.mp3");
        fs::write(&track_path, []).expect("create track");
        let mut tag = Tag::new();
        tag.add_frame(id3::frame::Picture {
            mime_type: "image/jpeg".to_string(),
            picture_type: PictureType::CoverFront,
            description: String::new(),
            data: encoded(8, image::ImageFormat::Jpeg),
        });
        tag.write_to_path(&track_path, Version::Id3v24)
            .expect("write embedded cover");

        let mut conn = Connection::open_in_memory().expect("open database");
        conn.execute_batch(
            "
            CREATE TABLE albums (id TEXT PRIMARY KEY);
            CREATE TABLE tracks (
                id INTEGER PRIMARY KEY,
                album_id TEXT NOT NULL,
                file_path TEXT,
                filename TEXT,
                disc_number INTEGER,
                track_number INTEGER
            );
            CREATE TABLE library_updates (
                import_run_id INTEGER NOT NULL,
                change_kind TEXT NOT NULL,
                album_id TEXT NOT NULL
            );
            CREATE TABLE album_covers (
                album_id TEXT PRIMARY KEY,
                source TEXT NOT NULL,
                source_path TEXT NOT NULL,
                cache_path TEXT NOT NULL,
                mime_type TEXT NOT NULL,
                extension TEXT NOT NULL,
                file_size_bytes INTEGER NOT NULL,
                imported_at TEXT NOT NULL
            );
            INSERT INTO albums (id) VALUES ('new-album'), ('old-album');
            ",
        )
        .expect("create cover import schema");
        conn.execute(
            "INSERT INTO tracks (album_id, file_path, filename, disc_number, track_number) VALUES ('new-album', ?1, '01 - Track.mp3', 1, 1)",
            params![album_folder.display().to_string()],
        )
        .expect("insert new track");
        conn.execute(
            "INSERT INTO tracks (album_id, file_path, filename, disc_number, track_number) VALUES ('old-album', 'C:\\Music\\Old Album', '01.mp3', 1, 1)",
            [],
        )
        .expect("insert old track");
        conn.execute(
            "INSERT INTO library_updates (import_run_id, change_kind, album_id) VALUES (42, 'new', 'new-album'), (41, 'new', 'old-album')",
            [],
        )
        .expect("insert updates");

        let result = import_added_album_covers_for_bridge(
            &mut conn,
            &app_data,
            cover_archive.to_string_lossy().as_ref(),
            42,
        )
        .expect("import added cover");

        assert_eq!(result, (1, 0));
        assert!(cover_archive
            .join("Artist - New Album (2026).jpg")
            .is_file());
        let imported: (String, String) = conn
            .query_row("SELECT album_id, source FROM album_covers", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .expect("load imported cover");
        assert_eq!(imported, ("new-album".to_string(), "embedded".to_string()));
        let original_mp3 = fs::read(&track_path).unwrap();
        let archived = cover_archive.join("Artist - New Album (2026).jpg");
        fs::write(&archived, b"stale artwork from the replaced release").unwrap();
        conn.execute(
            "UPDATE library_updates SET change_kind='changed' WHERE import_run_id=42",
            [],
        )
        .unwrap();
        // Replacement albums must be included, and their current embedded cover
        // must win over an older, same-named archive file.
        assert_eq!(
            import_added_album_covers_for_bridge(
                &mut conn,
                &app_data,
                cover_archive.to_str().unwrap(),
                42
            )
            .unwrap(),
            (1, 0)
        );
        assert_eq!(
            fs::read(archived).unwrap(),
            encoded(8, image::ImageFormat::Jpeg)
        );
        assert_eq!(fs::read(&track_path).unwrap(), original_mp3);
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM album_covers", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            1
        );
        fs::remove_dir_all(root).expect("clean test directory");
    }
}

#[cfg(test)]
mod mac_archive_tests {
    use super::*;
    #[test]
    fn resolves_windows_archive_names_under_the_selected_native_root() {
        let dir = tempfile::tempdir().unwrap();
        let cover = dir.path().join("Björk.jpg");
        fs::write(&cover, b"cover").unwrap();
        assert_eq!(
            mounted_archive_cover(
                dir.path().to_str().unwrap(),
                r"\\?\C:\AlbumCovers\Björk.jpg"
            ),
            Some(cover.canonicalize().unwrap())
        );
        assert!(
            mounted_archive_cover(dir.path().to_str().unwrap(), r"C:\AlbumCovers\..").is_none()
        );
        assert!(mounted_archive_cover("relative", "Björk.jpg").is_none());
    }
}
