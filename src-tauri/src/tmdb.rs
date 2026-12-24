//! TMDB (The Movie Database) integration for movie and TV score credits.
//!
//! Fetches and permanently caches directors, creators (for TV shows), writers
//! (including Screenplay and Novel/Book adaptation credits), composers, and
//! top-billed actors for non-game score albums in the local catalog database.

use anyhow::{bail, Context, Result};
use chrono::Utc;
use keyring::Entry;
use rusqlite::{params, types::Value, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
#[cfg(debug_assertions)]
use std::path::Path;
use tauri::AppHandle;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

use crate::{db, http};

const TMDB_API_BASE: &str = "https://api.themoviedb.org/3";
const KEYRING_SERVICE: &str = "com.local.musiclibrary.tmdb";
const KEYRING_ACCOUNT: &str = "api-credentials";
const MAX_TOP_BILLED_ACTORS: usize = 10;
const MAX_TV_DIRECTORS: usize = 10;
const MAX_TV_WRITERS: usize = 15;
const MAX_CANDIDATE_DETAIL_LOOKUPS: usize = 3;

/// Score genres eligible for TMDB movie/TV matching (all score genres except video games).
pub const ELIGIBLE_SCORE_GENRES: &[&str] = &[
    "action",
    "animation",
    "comedy",
    "documentary",
    "drama",
    "fantasy",
    "horror",
    "sci-fi",
    "thriller",
    "tv",
    "western",
    "anime",
    "scores",
    "score",
];

const SUFFIX_PHRASES: &[&str] = &[
    "original motion picture soundtrack",
    "original motion picture score",
    "original television soundtrack",
    "original television score",
    "original tv series soundtrack",
    "original tv soundtrack",
    "original series soundtrack",
    "original series score",
    "original soundtrack recording",
    "original soundtrack album",
    "original film score",
    "original score",
    "original soundtrack",
    "music from the original motion picture",
    "music from the motion picture",
    "music from the television series",
    "music from the original series",
    "music from the series",
    "music from the film",
    "music from",
    "motion picture soundtrack",
    "motion picture score",
    "complete motion picture score",
    "complete original score",
    "complete score",
    "expanded archival collection",
    "expanded motion picture score",
    "expanded score",
    "expanded edition",
    "deluxe edition",
    "collector's edition",
    "collectors edition",
    "anniversary edition",
    "special edition",
    "limited edition",
    "remastered edition",
    "remastered",
    "film score",
    "soundtrack",
    "score",
    "ost",
];

const BOOK_ADAPTATION_JOBS: &[&str] = &[
    "novel",
    "book",
    "short story",
    "graphic novel",
    "comic book",
    "based on novel",
    "children's book",
    "non-fiction book",
    "novella",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Credentials {
    read_access_token: Option<String>,
    api_key: Option<String>,
}

impl Drop for Credentials {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        if let Some(token) = &mut self.read_access_token {
            token.zeroize();
        }
        if let Some(key) = &mut self.api_key {
            key.zeroize();
        }
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbCredentialStatus {
    pub configured: bool,
    pub read_access_token_configured: bool,
    pub api_key_configured: bool,
    pub source: String,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SaveTmdbCredentialsRequest {
    pub read_access_token: Option<String>,
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbConnectionTestResult {
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbScoreSyncStatus {
    pub eligible_albums: i64,
    pub matched_albums: i64,
    pub unmatched_albums: i64,
    pub ignored_albums: i64,
    pub pending_albums: i64,
    pub movie_matches: i64,
    pub tv_matches: i64,
    pub based_on_book_matches: i64,
    pub total_people: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbScoreSyncSummary {
    pub checked: u32,
    pub matched: u32,
    pub unmatched: u32,
    pub failed: u32,
    pub remaining: u32,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbCreditPerson {
    pub tmdb_person_id: i64,
    pub person_name: String,
    pub profile_path: Option<String>,
    pub role_group: String,
    pub job: String,
    pub character_name: Option<String>,
    pub billing_order: i32,
    pub episode_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbAlbumMatch {
    pub album_id: String,
    pub status: String,
    pub media_type: Option<String>,
    pub tmdb_id: Option<i64>,
    pub tmdb_title: Option<String>,
    pub original_title: Option<String>,
    pub release_year: Option<i32>,
    pub poster_path: Option<String>,
    pub overview: Option<String>,
    pub based_on_book: bool,
    pub composer_matched: bool,
    pub match_confidence: Option<String>,
    pub match_note: Option<String>,
    pub manual_override: bool,
    pub matched_at: String,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AlbumTmdbCreditsResponse {
    pub album_id: String,
    pub eligible_score: bool,
    pub album_title: Option<String>,
    pub album_artist: Option<String>,
    pub album_year: Option<i32>,
    pub canonical_genre: Option<String>,
    pub match_info: Option<TmdbAlbumMatch>,
    pub directors: Vec<TmdbCreditPerson>,
    pub creators: Vec<TmdbCreditPerson>,
    pub writers: Vec<TmdbCreditPerson>,
    pub actors: Vec<TmdbCreditPerson>,
    pub composers: Vec<TmdbCreditPerson>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbSearchCandidate {
    pub media_type: String,
    pub tmdb_id: i64,
    pub title: String,
    pub original_title: Option<String>,
    pub release_year: Option<i32>,
    pub poster_path: Option<String>,
    pub overview: Option<String>,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbPersonChartRequest {
    pub role_group: Option<String>,
    pub media_type: Option<String>,
    pub based_on_book_only: Option<bool>,
    pub deduplicate_by_title: Option<bool>,
    pub search: Option<String>,
    pub composer: Option<String>,
    pub genre: Option<String>,
    pub genres: Option<Vec<String>>,
    pub excluded_genres: Option<Vec<String>>,
    pub year_from: Option<i32>,
    pub year_to: Option<i32>,
    pub completeness_min: Option<f64>,
    pub completeness_max: Option<f64>,
    pub min_albums: Option<i32>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
    pub limit: Option<i32>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbPersonChartRow {
    pub tmdb_person_id: i64,
    pub person_name: String,
    pub profile_path: Option<String>,
    pub roles: Vec<String>,
    pub album_count: i64,
    pub movie_count: i64,
    pub tv_count: i64,
    pub based_on_book_count: i64,
    pub average_album_score: Option<f64>,
    pub average_rating: Option<f64>,
    pub loved_tracks: i64,
    pub five_star_tracks: i64,
    pub total_tracks: i64,
    pub top_composers: Vec<String>,
    pub sample_titles: Vec<String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbPersonChartResponse {
    pub rows: Vec<TmdbPersonChartRow>,
    pub total_count: i64,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbScoreAlbumsRequest {
    pub tmdb_person_id: Option<i64>,
    pub person_name: Option<String>,
    pub role_group: Option<String>,
    pub media_type: Option<String>,
    pub based_on_book_only: Option<bool>,
    pub deduplicate_by_title: Option<bool>,
    pub search: Option<String>,
    pub composer: Option<String>,
    pub genre: Option<String>,
    pub genres: Option<Vec<String>>,
    pub excluded_genres: Option<Vec<String>>,
    pub year_from: Option<i32>,
    pub year_to: Option<i32>,
    pub completeness_min: Option<f64>,
    pub completeness_max: Option<f64>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
    pub limit: Option<i32>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbScoreAlbumRow {
    pub album_id: String,
    pub album: String,
    pub album_artist_display: Option<String>,
    pub canonical_genre: Option<String>,
    pub year: Option<i32>,
    pub album_score: Option<f64>,
    pub effective_album_rating: Option<i32>,
    pub rating_completeness: f64,
    pub total_tracks: i64,
    pub loved_tracks: i64,
    pub media_type: String,
    pub tmdb_id: i64,
    pub tmdb_title: String,
    pub release_year: Option<i32>,
    pub poster_path: Option<String>,
    pub based_on_book: bool,
    pub composer_matched: bool,
    pub matched_person_roles: Vec<String>,
    pub directors: Vec<String>,
    pub creators: Vec<String>,
    pub novel_authors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TmdbScoreAlbumsResponse {
    pub rows: Vec<TmdbScoreAlbumRow>,
    pub total_count: i64,
}

#[derive(Debug, Clone)]
struct EligibleAlbumRow {
    album_id: String,
    album: String,
    album_artist_display: Option<String>,
    canonical_genre: Option<String>,
    genre_normalized: Option<String>,
    year: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CleanedScoreTitle {
    pub query: String,
    pub prefer_tv: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct ExtractedMedia {
    media_type: String,
    tmdb_id: i64,
    tmdb_title: String,
    original_title: Option<String>,
    release_year: Option<i32>,
    poster_path: Option<String>,
    overview: Option<String>,
    based_on_book: bool,
    credits: Vec<TmdbCreditPerson>,
}

// ---------------------------------------------------------------------------
// Schema installation & verification (Migration 73)
// ---------------------------------------------------------------------------

pub(crate) fn install_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS tmdb_score_matches (
            album_id TEXT PRIMARY KEY,
            status TEXT NOT NULL,
            media_type TEXT,
            tmdb_id INTEGER,
            tmdb_title TEXT,
            original_title TEXT,
            release_year INTEGER,
            poster_path TEXT,
            overview TEXT,
            based_on_book INTEGER NOT NULL DEFAULT 0,
            composer_matched INTEGER NOT NULL DEFAULT 0,
            match_confidence TEXT,
            match_note TEXT,
            manual_override INTEGER NOT NULL DEFAULT 0,
            matched_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS tmdb_score_credits (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            album_id TEXT NOT NULL REFERENCES tmdb_score_matches(album_id) ON DELETE CASCADE,
            tmdb_person_id INTEGER NOT NULL,
            person_name TEXT NOT NULL,
            profile_path TEXT,
            role_group TEXT NOT NULL,
            job TEXT NOT NULL,
            character_name TEXT,
            billing_order INTEGER NOT NULL DEFAULT 999,
            episode_count INTEGER
        );

        CREATE INDEX IF NOT EXISTS idx_tmdb_score_matches_status
            ON tmdb_score_matches(status, media_type, based_on_book);
        CREATE INDEX IF NOT EXISTS idx_tmdb_score_credits_album
            ON tmdb_score_credits(album_id, role_group, billing_order);
        CREATE INDEX IF NOT EXISTS idx_tmdb_score_credits_person
            ON tmdb_score_credits(tmdb_person_id, role_group);
        CREATE INDEX IF NOT EXISTS idx_tmdb_score_credits_name
            ON tmdb_score_credits(lower(person_name), role_group);
        ",
    )
    .context("Could not create TMDB score credits tables")?;
    Ok(())
}

pub(crate) fn purge_soundtrack_matches(conn: &Connection) -> Result<()> {
    if !schema_exists(conn)? {
        return Ok(());
    }
    conn.execute(
        "DELETE FROM tmdb_score_credits
         WHERE album_id IN (
             SELECT m.album_id
             FROM tmdb_score_matches m
             INNER JOIN albums a ON a.id = m.album_id
             WHERE m.manual_override = 0
               AND lower(trim(COALESCE(a.genre_normalized, ''))) = 'soundtrack'
         )",
        [],
    )?;
    conn.execute(
        "DELETE FROM tmdb_score_matches
         WHERE manual_override = 0
           AND album_id IN (
               SELECT id FROM albums
               WHERE lower(trim(COALESCE(genre_normalized, ''))) = 'soundtrack'
           )",
        [],
    )?;
    Ok(())
}

pub(crate) fn recheck_reissue_year_matches(conn: &Connection) -> Result<()> {
    if !schema_exists(conn)? {
        return Ok(());
    }
    conn.execute(
        "DELETE FROM tmdb_score_credits
         WHERE album_id IN (
             SELECT m.album_id
             FROM tmdb_score_matches m
             INNER JOIN albums a ON a.id = m.album_id
             WHERE m.manual_override = 0
               AND a.release_year IS NOT NULL
               AND a.year IS NOT NULL
               AND a.release_year != a.year
         )",
        [],
    )?;
    conn.execute(
        "DELETE FROM tmdb_score_matches
         WHERE manual_override = 0
           AND album_id IN (
               SELECT id FROM albums
               WHERE release_year IS NOT NULL
                 AND year IS NOT NULL
                 AND release_year != year
           )",
        [],
    )?;
    Ok(())
}

pub(crate) fn schema_exists(conn: &Connection) -> Result<bool> {
    let matches_exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'tmdb_score_matches')",
        [],
        |row| row.get(0),
    )?;
    let credits_exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'tmdb_score_credits')",
        [],
        |row| row.get(0),
    )?;
    Ok(matches_exists && credits_exists)
}

// ---------------------------------------------------------------------------
// Credentials (Windows Credential Manager + dev .env fallback)
// ---------------------------------------------------------------------------

fn entry() -> Result<Entry> {
    Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)
        .context("Could not open the TMDB credential store")
}

fn clean_secret(value: Option<String>) -> Option<String> {
    value
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

fn stored_credentials() -> Result<Option<Zeroizing<String>>> {
    match entry()?.get_password() {
        Ok(value) => Ok(Some(Zeroizing::new(value))),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => bail!("Could not read the TMDB credential store."),
    }
}

fn environment_credentials() -> Option<Zeroizing<String>> {
    #[cfg(debug_assertions)]
    {
        let mut values = HashMap::new();
        for path in [Path::new(".env"), Path::new("../.env")] {
            if let Ok(iter) = dotenvy::from_path_iter(path) {
                for (key, value) in iter.flatten() {
                    if matches!(
                        key.as_str(),
                        "TMDB_API_READACCESSTOKEN" | "TMDB_READ_ACCESS_TOKEN" | "TMDB_API_KEY"
                    ) {
                        values.entry(key).or_insert(Zeroizing::new(value));
                    }
                }
            }
        }
        let read = |name: &str| {
            std::env::var(name)
                .ok()
                .map(Zeroizing::new)
                .or_else(|| values.get(name).cloned())
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        let read_access_token =
            read("TMDB_API_READACCESSTOKEN").or_else(|| read("TMDB_READ_ACCESS_TOKEN"));
        let api_key = read("TMDB_API_KEY");
        if read_access_token.is_none() && api_key.is_none() {
            return None;
        }
        let creds = Credentials {
            read_access_token,
            api_key,
        };
        serde_json::to_string(&creds).ok().map(Zeroizing::new)
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

fn load_credentials() -> Result<Option<Credentials>> {
    let raw = stored_credentials()?.or_else(environment_credentials);
    match raw {
        Some(json) => {
            let parsed: Credentials =
                serde_json::from_str(&json).context("Stored TMDB credentials are invalid")?;
            if parsed.read_access_token.is_none() && parsed.api_key.is_none() {
                Ok(None)
            } else {
                Ok(Some(parsed))
            }
        }
        None => Ok(None),
    }
}

pub fn credential_status() -> Result<TmdbCredentialStatus> {
    let stored = stored_credentials()?;
    let (raw, source) = if let Some(value) = stored {
        (Some(value), "windowsCredentialManager")
    } else if let Some(value) = environment_credentials() {
        (Some(value), "environment")
    } else {
        (None, "none")
    };
    let parsed = raw
        .as_deref()
        .and_then(|json| serde_json::from_str::<Credentials>(json).ok());
    let read_access_token_configured = parsed
        .as_ref()
        .and_then(|c| c.read_access_token.as_ref())
        .is_some();
    let api_key_configured = parsed.as_ref().and_then(|c| c.api_key.as_ref()).is_some();
    Ok(TmdbCredentialStatus {
        configured: read_access_token_configured || api_key_configured,
        read_access_token_configured,
        api_key_configured,
        source: source.to_owned(),
    })
}

fn tmdb_get_json(creds: &Credentials, path: &str, query_params: &[(&str, &str)]) -> Result<serde_json::Value> {
    let mut url = url::Url::parse(&format!("{TMDB_API_BASE}{path}"))
        .with_context(|| format!("Invalid TMDB path: {path}"))?;
    {
        let mut pairs = url.query_pairs_mut();
        for (k, v) in query_params {
            pairs.append_pair(k, v);
        }
        if creds.read_access_token.is_none() {
            if let Some(api_key) = &creds.api_key {
                pairs.append_pair("api_key", api_key);
            }
        }
    }

    let mut req = http::get(url.as_str()).set("Accept", "application/json");
    if let Some(token) = &creds.read_access_token {
        req = req.set("Authorization", &format!("Bearer {token}"));
    }

    let response = req.call().map_err(|err| match err {
        ureq::Error::Status(401, _) => anyhow::anyhow!(
            "TMDB rejected the credentials (HTTP 401). Check your Read Access Token or API key."
        ),
        ureq::Error::Status(404, _) => anyhow::anyhow!("TMDB resource not found (HTTP 404)."),
        ureq::Error::Status(code, _) => anyhow::anyhow!("TMDB request failed with HTTP {code}."),
        ureq::Error::Transport(transport) => {
            anyhow::anyhow!("TMDB network request failed: {transport}")
        }
    })?;

    response
        .into_json::<serde_json::Value>()
        .context("Could not parse TMDB JSON response")
}

fn verify_credentials(creds: &Credentials) -> Result<TmdbConnectionTestResult> {
    let value = tmdb_get_json(creds, "/authentication", &[])?;
    let ok = value
        .get("success")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !ok {
        bail!("TMDB authentication check did not succeed.");
    }
    Ok(TmdbConnectionTestResult {
        ok: true,
        message: "Connected to TMDB successfully.".to_owned(),
    })
}

pub fn save_credentials(input: SaveTmdbCredentialsRequest) -> Result<TmdbCredentialStatus> {
    let read_access_token = clean_secret(input.read_access_token);
    let api_key = clean_secret(input.api_key);
    if read_access_token.is_none() && api_key.is_none() {
        bail!("Enter a TMDB API Read Access Token or API Key.");
    }
    let creds = Credentials {
        read_access_token,
        api_key,
    };
    verify_credentials(&creds)?;
    let serialized = Zeroizing::new(serde_json::to_string(&creds)?);
    entry()?
        .set_password(&serialized)
        .context("Could not save TMDB credentials in Windows Credential Manager")?;
    credential_status()
}

pub fn delete_credentials() -> Result<TmdbCredentialStatus> {
    match entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => {}
        Err(_) => bail!("Could not remove stored TMDB credentials."),
    }
    credential_status()
}

pub fn test_connection() -> Result<TmdbConnectionTestResult> {
    let creds = load_credentials()?.ok_or_else(|| {
        anyhow::anyhow!("TMDB credentials are not configured. Add them in Settings > Providers.")
    })?;
    verify_credentials(&creds)
}

// ---------------------------------------------------------------------------
// Eligibility & Title Cleaning
// ---------------------------------------------------------------------------

pub(crate) fn is_eligible_score_genre(genre_normalized: Option<&str>) -> bool {
    let Some(genre) = genre_normalized else {
        return false;
    };
    let normalized = genre.trim().to_ascii_lowercase();
    if normalized == "video game" {
        return false;
    }
    ELIGIBLE_SCORE_GENRES.contains(&normalized.as_str())
}

fn eligible_genre_sql_in_list() -> String {
    ELIGIBLE_SCORE_GENRES
        .iter()
        .map(|g| format!("'{g}'"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Normalize text for fuzzy title/person comparison (NFD -> strip diacritics -> lowercase alnum + spaces).
pub(crate) fn normalize_compare(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_space = true;
    for ch in input.nfd() {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
            last_space = false;
        } else if !last_space && (ch.is_whitespace() || ch == '-' || ch == ':' || ch == '/' || ch == '&') {
            out.push(' ');
            last_space = true;
        }
    }
    out.trim().to_owned()
}

fn strip_season_suffix(input: &str) -> (String, bool) {
    let trimmed = input.trim();
    let lower = trimmed.to_ascii_lowercase();
    for marker in [
        " - season ",
        ": season ",
        " (season ",
        " [season ",
        " season ",
        " - series ",
        ": series ",
        " (series ",
        " series ",
    ] {
        if let Some(pos) = lower.rfind(marker) {
            let after = &trimmed[pos + marker.len()..];
            let starts_with_digit = after
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit());
            if starts_with_digit && pos > 0 {
                return (trimmed[..pos].trim().to_owned(), true);
            }
        }
    }
    (trimmed.to_owned(), false)
}

fn strip_bracketed_suffixes(input: &str) -> (String, bool) {
    let mut current = input.trim().to_owned();
    let mut tv_hint = false;
    loop {
        let mut changed = false;
        for (open, close) in [('(', ')'), ('[', ']')] {
            if current.ends_with(close) {
                if let Some(start) = current.rfind(open) {
                    let inner = current[start + 1..current.len() - 1].trim();
                    let inner_lower = inner.to_ascii_lowercase();
                    let is_soundtrack_tag = SUFFIX_PHRASES
                        .iter()
                        .any(|phrase| inner_lower.contains(phrase))
                        || inner_lower.starts_with("season ")
                        || inner_lower.starts_with("series ")
                        || inner_lower.starts_with("disc ")
                        || inner_lower.starts_with("vol");
                    if is_soundtrack_tag && start > 0 {
                        if inner_lower.contains("television")
                            || inner_lower.contains("tv")
                            || inner_lower.contains("series")
                            || inner_lower.starts_with("season ")
                        {
                            tv_hint = true;
                        }
                        current = current[..start].trim().to_owned();
                        changed = true;
                        break;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    (current, tv_hint)
}

fn strip_delimited_suffixes(input: &str) -> (String, bool) {
    let mut current = input.trim().to_owned();
    let mut tv_hint = false;
    loop {
        let mut changed = false;
        let lower = current.to_ascii_lowercase();
        for sep in [" - ", ": ", " — ", " – "] {
            if let Some(pos) = lower.rfind(sep) {
                let tail = lower[pos + sep.len()..].trim();
                let is_suffix = SUFFIX_PHRASES.iter().any(|phrase| {
                    tail == *phrase || tail.starts_with(phrase) || tail.ends_with(phrase)
                });
                if is_suffix && pos > 0 {
                    if tail.contains("television") || tail.contains("tv") || tail.contains("series")
                    {
                        tv_hint = true;
                    }
                    current = current[..pos].trim().to_owned();
                    changed = true;
                    break;
                }
            }
        }
        if !changed {
            break;
        }
    }
    (current, tv_hint)
}

/// Strip common soundtrack/score/edition/season suffixes from an album title before searching TMDB.
pub(crate) fn clean_score_title(raw_title: &str, genre_normalized: Option<&str>) -> CleanedScoreTitle {
    let mut prefer_tv = genre_normalized
        .map(|g| g.trim().eq_ignore_ascii_case("tv"))
        .unwrap_or(false);

    let (s1, h1) = strip_bracketed_suffixes(raw_title);
    let (s2, h2) = strip_delimited_suffixes(&s1);
    let (s3, h3) = strip_season_suffix(&s2);
    let (s4, h4) = strip_bracketed_suffixes(&s3);
    let (s5, h5) = strip_delimited_suffixes(&s4);

    if h1 || h2 || h3 || h4 || h5 {
        prefer_tv = true;
    }

    let query = s5.trim_matches(|c: char| c.is_whitespace() || c == '-' || c == ':').trim().to_owned();
    let query = if query.is_empty() {
        raw_title.trim().to_owned()
    } else {
        query
    };

    CleanedScoreTitle { query, prefer_tv }
}

pub(crate) fn is_book_adaptation_job(job: &str) -> bool {
    let lower = job.trim().to_ascii_lowercase();
    BOOK_ADAPTATION_JOBS
        .iter()
        .any(|needle| lower == *needle || lower.contains("novel") || lower == "book")
}

fn parse_year(date_str: Option<&str>) -> Option<i32> {
    // `get`, not a slice: a slice panics when byte 4 falls inside a character.
    date_str?.trim().get(..4)?.parse::<i32>().ok()
}

fn title_similarity_score(query_norm: &str, candidate_title: &str, original_title: Option<&str>) -> i32 {
    let cand_norm = normalize_compare(candidate_title);
    let orig_norm = original_title.map(normalize_compare);

    let best_match = |target: &str| -> i32 {
        if target.is_empty() || query_norm.is_empty() {
            return 0;
        }
        if target == query_norm {
            return 60;
        }
        // Ignore leading "the "
        let q_no_the = query_norm.strip_prefix("the ").unwrap_or(query_norm);
        let t_no_the = target.strip_prefix("the ").unwrap_or(target);
        if q_no_the == t_no_the {
            return 56;
        }
        if target.starts_with(query_norm) || query_norm.starts_with(target) {
            return 40;
        }
        let q_tokens: HashSet<&str> = q_no_the.split_whitespace().collect();
        let t_tokens: HashSet<&str> = t_no_the.split_whitespace().collect();
        if q_tokens.is_empty() || t_tokens.is_empty() {
            return 0;
        }
        let intersection = q_tokens.intersection(&t_tokens).count();
        let union = q_tokens.union(&t_tokens).count();
        let jaccard = (intersection as f64) / (union as f64);
        (jaccard * 45.0).round() as i32
    };

    let mut score = best_match(&cand_norm);
    if let Some(orig) = &orig_norm {
        score = score.max(best_match(orig));
    }
    score
}

fn year_proximity_score(album_year: Option<i32>, candidate_year: Option<i32>) -> i32 {
    match (album_year, candidate_year) {
        (Some(ay), Some(cy)) => match (ay - cy).abs() {
            0 => 40,
            1 => 30,
            2 => 10,
            3..=5 => -5,
            _ => -25,
        },
        _ => 0,
    }
}

pub(crate) fn composer_matches_album_artist(
    album_artist: Option<&str>,
    composers: &[TmdbCreditPerson],
) -> bool {
    let Some(artist_raw) = album_artist else {
        return false;
    };
    let artist_norm = normalize_compare(artist_raw);
    if artist_norm.is_empty() || artist_norm == "various artists" || artist_norm == "soundtrack" {
        return false;
    }
    let artist_tokens: HashSet<&str> = artist_norm
        .split_whitespace()
        .filter(|t| t.len() >= 2)
        .collect();

    for composer in composers {
        let comp_norm = normalize_compare(&composer.person_name);
        if comp_norm.is_empty() {
            continue;
        }
        if artist_norm == comp_norm
            || artist_norm.contains(&comp_norm)
            || comp_norm.contains(&artist_norm)
        {
            return true;
        }
        let comp_tokens: Vec<&str> = comp_norm
            .split_whitespace()
            .filter(|t| t.len() >= 2)
            .collect();
        if comp_tokens.len() >= 2 && comp_tokens.iter().all(|t| artist_tokens.contains(t)) {
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// TMDB API Fetching & Parsing
// ---------------------------------------------------------------------------

fn search_tmdb_endpoint(
    creds: &Credentials,
    media_type: &str,
    query: &str,
    year: Option<i32>,
) -> Result<Vec<TmdbSearchCandidate>> {
    let path = if media_type == "tv" {
        "/search/tv"
    } else {
        "/search/movie"
    };
    let year_str = year.map(|y| y.to_string());
    let mut params: Vec<(&str, &str)> = vec![("query", query), ("include_adult", "false")];
    if let Some(ref y) = year_str {
        if media_type == "tv" {
            params.push(("first_air_date_year", y));
        } else {
            params.push(("year", y));
        }
    }

    let json = tmdb_get_json(creds, path, &params)?;
    let results = json
        .get("results")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut candidates = Vec::new();
    for item in results.into_iter().take(12) {
        let Some(id) = item.get("id").and_then(|v| v.as_i64()) else {
            continue;
        };
        let title = if media_type == "tv" {
            item.get("name").and_then(|v| v.as_str())
        } else {
            item.get("title").and_then(|v| v.as_str())
        };
        let Some(title) = title.map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        let original_title = if media_type == "tv" {
            item.get("original_name").and_then(|v| v.as_str())
        } else {
            item.get("original_title").and_then(|v| v.as_str())
        }
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != title)
        .map(str::to_owned);

        let date_str = if media_type == "tv" {
            item.get("first_air_date").and_then(|v| v.as_str())
        } else {
            item.get("release_date").and_then(|v| v.as_str())
        };
        let poster_path = item
            .get("poster_path")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let overview = item
            .get("overview")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);

        candidates.push(TmdbSearchCandidate {
            media_type: media_type.to_owned(),
            tmdb_id: id,
            title: title.to_owned(),
            original_title,
            release_year: parse_year(date_str),
            poster_path,
            overview,
        });
    }
    Ok(candidates)
}

fn fetch_tmdb_media_details(
    creds: &Credentials,
    media_type: &str,
    tmdb_id: i64,
) -> Result<ExtractedMedia> {
    if media_type == "tv" {
        let json = tmdb_get_json(
            creds,
            &format!("/tv/{tmdb_id}"),
            &[("append_to_response", "aggregate_credits")],
        )?;
        extract_tv_media(&json)
    } else {
        let json = tmdb_get_json(
            creds,
            &format!("/movie/{tmdb_id}"),
            &[("append_to_response", "credits")],
        )?;
        extract_movie_media(&json)
    }
}

pub(crate) fn extract_movie_media(json: &serde_json::Value) -> Result<ExtractedMedia> {
    let tmdb_id = json
        .get("id")
        .and_then(|v| v.as_i64())
        .context("TMDB movie response missing id")?;
    let tmdb_title = json
        .get("title")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .context("TMDB movie response missing title")?
        .to_owned();
    let original_title = json
        .get("original_title")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != tmdb_title)
        .map(str::to_owned);
    let release_year = parse_year(json.get("release_date").and_then(|v| v.as_str()));
    let poster_path = json
        .get("poster_path")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let overview = json
        .get("overview")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let mut credits = Vec::new();
    let mut based_on_book = false;
    let mut seen: HashSet<(i64, String, String)> = HashSet::new();

    if let Some(cast) = json
        .get("credits")
        .and_then(|c| c.get("cast"))
        .and_then(|c| c.as_array())
    {
        let mut sorted_cast: Vec<&serde_json::Value> = cast.iter().collect();
        sorted_cast.sort_by_key(|item| {
            item.get("order")
                .and_then(|v| v.as_i64())
                .unwrap_or(9999)
        });
        for (idx, item) in sorted_cast.into_iter().take(MAX_TOP_BILLED_ACTORS).enumerate() {
            let Some(person_id) = item.get("id").and_then(|v| v.as_i64()) else {
                continue;
            };
            let Some(name) = item
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            let key = (person_id, "actor".to_owned(), "Actor".to_owned());
            if !seen.insert(key) {
                continue;
            }
            credits.push(TmdbCreditPerson {
                tmdb_person_id: person_id,
                person_name: name.to_owned(),
                profile_path: item
                    .get("profile_path")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
                role_group: "actor".to_owned(),
                job: "Actor".to_owned(),
                character_name: item
                    .get("character")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
                billing_order: item
                    .get("order")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(idx as i64) as i32,
                episode_count: None,
            });
        }
    }

    if let Some(crew) = json
        .get("credits")
        .and_then(|c| c.get("crew"))
        .and_then(|c| c.as_array())
    {
        for (idx, item) in crew.iter().enumerate() {
            let Some(person_id) = item.get("id").and_then(|v| v.as_i64()) else {
                continue;
            };
            let Some(name) = item
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            let job = item
                .get("job")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .unwrap_or("");
            let department = item
                .get("department")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .unwrap_or("");

            let job_lower = job.to_ascii_lowercase();
            let role_group = if job_lower == "director" {
                Some("director")
            } else if department.eq_ignore_ascii_case("writing")
                || is_book_adaptation_job(job)
                || matches!(
                    job_lower.as_str(),
                    "screenplay" | "writer" | "story" | "teleplay" | "adaptation" | "dialogue"
                )
            {
                if is_book_adaptation_job(job) {
                    based_on_book = true;
                }
                Some("writer")
            } else if matches!(
                job_lower.as_str(),
                "original music composer"
                    | "music"
                    | "composer"
                    | "main title theme composer"
                    | "theme music"
            ) {
                Some("composer")
            } else {
                None
            };

            let Some(role_group) = role_group else {
                continue;
            };
            let job_clean = if job.is_empty() {
                role_group.to_owned()
            } else {
                job.to_owned()
            };
            let key = (person_id, role_group.to_owned(), job_clean.to_ascii_lowercase());
            if !seen.insert(key) {
                continue;
            }
            credits.push(TmdbCreditPerson {
                tmdb_person_id: person_id,
                person_name: name.to_owned(),
                profile_path: item
                    .get("profile_path")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
                role_group: role_group.to_owned(),
                job: job_clean,
                character_name: None,
                billing_order: idx as i32,
                episode_count: None,
            });
        }
    }

    Ok(ExtractedMedia {
        media_type: "movie".to_owned(),
        tmdb_id,
        tmdb_title,
        original_title,
        release_year,
        poster_path,
        overview,
        based_on_book,
        credits,
    })
}

pub(crate) fn extract_tv_media(json: &serde_json::Value) -> Result<ExtractedMedia> {
    let tmdb_id = json
        .get("id")
        .and_then(|v| v.as_i64())
        .context("TMDB TV response missing id")?;
    let tmdb_title = json
        .get("name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .context("TMDB TV response missing name")?
        .to_owned();
    let original_title = json
        .get("original_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != tmdb_title)
        .map(str::to_owned);
    let release_year = parse_year(json.get("first_air_date").and_then(|v| v.as_str()));
    let poster_path = json
        .get("poster_path")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let overview = json
        .get("overview")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let mut credits = Vec::new();
    let mut based_on_book = false;
    let mut seen: HashSet<(i64, String, String)> = HashSet::new();

    // Creators (showrunners)
    if let Some(created_by) = json.get("created_by").and_then(|v| v.as_array()) {
        for (idx, item) in created_by.iter().enumerate() {
            let Some(person_id) = item.get("id").and_then(|v| v.as_i64()) else {
                continue;
            };
            let Some(name) = item
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            if seen.insert((person_id, "creator".to_owned(), "creator".to_owned())) {
                credits.push(TmdbCreditPerson {
                    tmdb_person_id: person_id,
                    person_name: name.to_owned(),
                    profile_path: item
                        .get("profile_path")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned),
                    role_group: "creator".to_owned(),
                    job: "Creator".to_owned(),
                    character_name: None,
                    billing_order: idx as i32,
                    episode_count: None,
                });
            }
        }
    }

    // Top-billed cast from aggregate_credits
    if let Some(cast) = json
        .get("aggregate_credits")
        .and_then(|c| c.get("cast"))
        .and_then(|c| c.as_array())
    {
        let mut sorted_cast: Vec<&serde_json::Value> = cast.iter().collect();
        sorted_cast.sort_by_key(|item| {
            let order = item.get("order").and_then(|v| v.as_i64()).unwrap_or(9999);
            let eps = item
                .get("total_episode_count")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            (order, -eps)
        });
        for (idx, item) in sorted_cast.into_iter().take(MAX_TOP_BILLED_ACTORS).enumerate() {
            let Some(person_id) = item.get("id").and_then(|v| v.as_i64()) else {
                continue;
            };
            let Some(name) = item
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            if !seen.insert((person_id, "actor".to_owned(), "actor".to_owned())) {
                continue;
            }
            let character_name = item
                .get("roles")
                .and_then(|r| r.as_array())
                .and_then(|arr| arr.first())
                .and_then(|r| r.get("character"))
                .and_then(|c| c.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let episode_count = item
                .get("total_episode_count")
                .and_then(|v| v.as_i64())
                .map(|v| v as i32);
            credits.push(TmdbCreditPerson {
                tmdb_person_id: person_id,
                person_name: name.to_owned(),
                profile_path: item
                    .get("profile_path")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
                role_group: "actor".to_owned(),
                job: "Actor".to_owned(),
                character_name,
                billing_order: item
                    .get("order")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(idx as i64) as i32,
                episode_count,
            });
        }
    }

    // Crew from aggregate_credits
    if let Some(crew) = json
        .get("aggregate_credits")
        .and_then(|c| c.get("crew"))
        .and_then(|c| c.as_array())
    {
        let mut directors: Vec<(i32, TmdbCreditPerson)> = Vec::new();
        let mut writers: Vec<(bool, i32, TmdbCreditPerson)> = Vec::new();
        let mut composers: Vec<(i32, TmdbCreditPerson)> = Vec::new();

        for item in crew {
            let Some(person_id) = item.get("id").and_then(|v| v.as_i64()) else {
                continue;
            };
            let Some(name) = item
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            let profile_path = item
                .get("profile_path")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let department = item
                .get("department")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .unwrap_or("");
            let jobs = item
                .get("jobs")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();

            for job_obj in jobs {
                let job = job_obj
                    .get("job")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .unwrap_or("");
                let eps = job_obj
                    .get("episode_count")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let job_lower = job.to_ascii_lowercase();

                if job_lower == "director" || job_lower == "series director" {
                    if seen.insert((person_id, "director".to_owned(), job_lower.clone())) {
                        directors.push((
                            eps,
                            TmdbCreditPerson {
                                tmdb_person_id: person_id,
                                person_name: name.to_owned(),
                                profile_path: profile_path.clone(),
                                role_group: "director".to_owned(),
                                job: job.to_owned(),
                                character_name: None,
                                billing_order: 0,
                                episode_count: Some(eps),
                            },
                        ));
                    }
                } else if department.eq_ignore_ascii_case("writing")
                    || is_book_adaptation_job(job)
                    || matches!(
                        job_lower.as_str(),
                        "writer" | "screenplay" | "teleplay" | "story" | "series composition"
                    )
                {
                    let is_book = is_book_adaptation_job(job);
                    if is_book {
                        based_on_book = true;
                    }
                    if seen.insert((person_id, "writer".to_owned(), job_lower.clone())) {
                        writers.push((
                            is_book,
                            eps,
                            TmdbCreditPerson {
                                tmdb_person_id: person_id,
                                person_name: name.to_owned(),
                                profile_path: profile_path.clone(),
                                role_group: "writer".to_owned(),
                                job: if job.is_empty() {
                                    "Writer".to_owned()
                                } else {
                                    job.to_owned()
                                },
                                character_name: None,
                                billing_order: 0,
                                episode_count: Some(eps),
                            },
                        ));
                    }
                } else if matches!(
                    job_lower.as_str(),
                    "original music composer"
                        | "music"
                        | "composer"
                        | "main title theme composer"
                        | "theme music"
                ) && seen.insert((person_id, "composer".to_owned(), job_lower.clone()))
                {
                    composers.push((
                        eps,
                        TmdbCreditPerson {
                            tmdb_person_id: person_id,
                            person_name: name.to_owned(),
                            profile_path: profile_path.clone(),
                            role_group: "composer".to_owned(),
                            job: job.to_owned(),
                            character_name: None,
                            billing_order: 0,
                            episode_count: Some(eps),
                        },
                    ));
                }
            }
        }

        directors.sort_by(|a, b| b.0.cmp(&a.0));
        for (idx, (_, mut person)) in directors.into_iter().take(MAX_TV_DIRECTORS).enumerate() {
            person.billing_order = idx as i32;
            credits.push(person);
        }

        // Prioritize book/novel credits first, then by episode count
        writers.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
        for (idx, (_, _, mut person)) in writers.into_iter().take(MAX_TV_WRITERS).enumerate() {
            person.billing_order = idx as i32;
            credits.push(person);
        }

        composers.sort_by(|a, b| b.0.cmp(&a.0));
        for (idx, (_, mut person)) in composers.into_iter().take(8).enumerate() {
            person.billing_order = idx as i32;
            credits.push(person);
        }
    }

    Ok(ExtractedMedia {
        media_type: "tv".to_owned(),
        tmdb_id,
        tmdb_title,
        original_title,
        release_year,
        poster_path,
        overview,
        based_on_book,
        credits,
    })
}

fn match_album_against_tmdb(
    creds: &Credentials,
    album: &EligibleAlbumRow,
) -> Result<Option<(ExtractedMedia, bool, String, String)>> {
    let cleaned = clean_score_title(&album.album, album.genre_normalized.as_deref());
    let query_norm = normalize_compare(&cleaned.query);
    if query_norm.is_empty() {
        return Ok(None);
    }

    let primary_type = if cleaned.prefer_tv { "tv" } else { "movie" };
    let secondary_type = if cleaned.prefer_tv { "movie" } else { "tv" };

    // Search primary media type without strict year filter first so ±1 year matches are always returned.
    let mut candidates = search_tmdb_endpoint(creds, primary_type, &cleaned.query, None)?;
    // If primary had no strong title+year hit, also search secondary media type.
    let has_strong_primary = candidates.iter().any(|c| {
        title_similarity_score(&query_norm, &c.title, c.original_title.as_deref()) >= 45
            && year_proximity_score(album.year, c.release_year) >= 20
    });
    if !has_strong_primary {
        if let Ok(secondary) = search_tmdb_endpoint(creds, secondary_type, &cleaned.query, None) {
            candidates.extend(secondary);
        }
    }

    if candidates.is_empty() {
        return Ok(None);
    }

    let mut ranked: Vec<(i32, TmdbSearchCandidate)> = candidates
        .into_iter()
        .map(|cand| {
            let mut score =
                title_similarity_score(&query_norm, &cand.title, cand.original_title.as_deref())
                    + year_proximity_score(album.year, cand.release_year);
            if cand.media_type == primary_type {
                score += 8;
            }
            (score, cand)
        })
        .filter(|(score, _)| *score >= 25)
        .collect();

    ranked.sort_by(|a, b| b.0.cmp(&a.0));
    ranked.truncate(MAX_CANDIDATE_DETAIL_LOOKUPS);

    let mut best: Option<(i32, ExtractedMedia, bool, String, String)> = None;
    for (base_score, cand) in ranked {
        let Ok(media) = fetch_tmdb_media_details(creds, &cand.media_type, cand.tmdb_id) else {
            continue;
        };
        let composers: Vec<TmdbCreditPerson> = media
            .credits
            .iter()
            .filter(|c| c.role_group == "composer")
            .cloned()
            .collect();
        let composer_matched =
            composer_matches_album_artist(album.album_artist_display.as_deref(), &composers);
        let total_score = base_score + if composer_matched { 60 } else { 0 };
        let year_close = match (album.year, media.release_year) {
            (Some(ay), Some(cy)) => (ay - cy).abs() <= 1,
            _ => false,
        };
        let title_strong = title_similarity_score(
            &query_norm,
            &media.tmdb_title,
            media.original_title.as_deref(),
        ) >= 48;

        // Require either composer verification + reasonable title, OR strong title + close year (±1).
        let accepted = (composer_matched && base_score >= 30)
            || (title_strong && year_close)
            || (title_strong && album.year.is_none() && total_score >= 60);

        if !accepted {
            continue;
        }

        let confidence = if composer_matched || (title_strong && year_close) {
            "high".to_owned()
        } else {
            "medium".to_owned()
        };
        let mut note_parts = vec![format!(
            "Matched {} \"{}\"",
            if media.media_type == "tv" {
                "TV series"
            } else {
                "movie"
            },
            media.tmdb_title
        )];
        if let Some(y) = media.release_year {
            note_parts.push(format!("({y})"));
        }
        if composer_matched {
            note_parts.push("· composer verified".to_owned());
        }
        let note = note_parts.join(" ");

        if best.as_ref().is_none_or(|b| total_score > b.0) {
            best = Some((total_score, media, composer_matched, confidence, note));
        }
    }

    Ok(best.map(|(_, media, comp, conf, note)| (media, comp, conf, note)))
}

// ---------------------------------------------------------------------------
// Database persistence & queries
// ---------------------------------------------------------------------------

fn save_match(
    conn: &Connection,
    album_id: &str,
    media: &ExtractedMedia,
    composer_matched: bool,
    confidence: &str,
    note: &str,
    manual_override: bool,
) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO tmdb_score_matches (
            album_id, status, media_type, tmdb_id, tmdb_title, original_title,
            release_year, poster_path, overview, based_on_book, composer_matched,
            match_confidence, match_note, manual_override, matched_at
         ) VALUES (?1, 'matched', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
         ON CONFLICT(album_id) DO UPDATE SET
            status = excluded.status,
            media_type = excluded.media_type,
            tmdb_id = excluded.tmdb_id,
            tmdb_title = excluded.tmdb_title,
            original_title = excluded.original_title,
            release_year = excluded.release_year,
            poster_path = excluded.poster_path,
            overview = excluded.overview,
            based_on_book = excluded.based_on_book,
            composer_matched = excluded.composer_matched,
            match_confidence = excluded.match_confidence,
            match_note = excluded.match_note,
            manual_override = excluded.manual_override,
            matched_at = excluded.matched_at",
        params![
            album_id,
            media.media_type,
            media.tmdb_id,
            media.tmdb_title,
            media.original_title,
            media.release_year,
            media.poster_path,
            media.overview,
            i32::from(media.based_on_book),
            i32::from(composer_matched),
            confidence,
            note,
            i32::from(manual_override),
            now,
        ],
    )?;

    conn.execute(
        "DELETE FROM tmdb_score_credits WHERE album_id = ?1",
        params![album_id],
    )?;
    let mut stmt = conn.prepare(
        "INSERT INTO tmdb_score_credits (
            album_id, tmdb_person_id, person_name, profile_path,
            role_group, job, character_name, billing_order, episode_count
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )?;
    for credit in &media.credits {
        stmt.execute(params![
            album_id,
            credit.tmdb_person_id,
            credit.person_name,
            credit.profile_path,
            credit.role_group,
            credit.job,
            credit.character_name,
            credit.billing_order,
            credit.episode_count,
        ])?;
    }
    Ok(())
}

fn save_status_only(
    conn: &Connection,
    album_id: &str,
    status: &str,
    note: &str,
    manual_override: bool,
) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO tmdb_score_matches (
            album_id, status, media_type, tmdb_id, tmdb_title, original_title,
            release_year, poster_path, overview, based_on_book, composer_matched,
            match_confidence, match_note, manual_override, matched_at
         ) VALUES (?1, ?2, NULL, NULL, NULL, NULL, NULL, NULL, NULL, 0, 0, NULL, ?3, ?4, ?5)
         ON CONFLICT(album_id) DO UPDATE SET
            status = excluded.status,
            media_type = NULL,
            tmdb_id = NULL,
            tmdb_title = NULL,
            original_title = NULL,
            release_year = NULL,
            poster_path = NULL,
            overview = NULL,
            based_on_book = 0,
            composer_matched = 0,
            match_confidence = NULL,
            match_note = excluded.match_note,
            manual_override = excluded.manual_override,
            matched_at = excluded.matched_at",
        params![album_id, status, note, i32::from(manual_override), now],
    )?;
    conn.execute(
        "DELETE FROM tmdb_score_credits WHERE album_id = ?1",
        params![album_id],
    )?;
    Ok(())
}

fn load_album_row(conn: &Connection, album_id: &str) -> Result<Option<EligibleAlbumRow>> {
    conn.query_row(
        "SELECT id, COALESCE(album, ''), album_artist_display, canonical_genre, genre_normalized, year
         FROM albums
         WHERE id = ?1",
        params![album_id],
        |row| {
            Ok(EligibleAlbumRow {
                album_id: row.get(0)?,
                album: row.get(1)?,
                album_artist_display: row.get(2)?,
                canonical_genre: row.get(3)?,
                genre_normalized: row.get(4)?,
                year: row.get(5)?,
            })
        },
    )
    .optional()
    .context("Could not load album metadata")
}

pub(crate) fn read_album_credits(conn: &Connection, album_id: &str) -> Result<AlbumTmdbCreditsResponse> {
    let album = load_album_row(conn, album_id)?
        .ok_or_else(|| anyhow::anyhow!("Album not found: {album_id}"))?;
    let eligible_score = is_eligible_score_genre(album.genre_normalized.as_deref());

    let match_info = conn
        .query_row(
            "SELECT album_id, status, media_type, tmdb_id, tmdb_title, original_title,
                    release_year, poster_path, overview, based_on_book, composer_matched,
                    match_confidence, match_note, manual_override, matched_at
             FROM tmdb_score_matches
             WHERE album_id = ?1",
            params![album_id],
            |row| {
                Ok(TmdbAlbumMatch {
                    album_id: row.get(0)?,
                    status: row.get(1)?,
                    media_type: row.get(2)?,
                    tmdb_id: row.get(3)?,
                    tmdb_title: row.get(4)?,
                    original_title: row.get(5)?,
                    release_year: row.get(6)?,
                    poster_path: row.get(7)?,
                    overview: row.get(8)?,
                    based_on_book: row.get::<_, i64>(9)? != 0,
                    composer_matched: row.get::<_, i64>(10)? != 0,
                    match_confidence: row.get(11)?,
                    match_note: row.get(12)?,
                    manual_override: row.get::<_, i64>(13)? != 0,
                    matched_at: row.get(14)?,
                })
            },
        )
        .optional()?;

    let mut directors = Vec::new();
    let mut creators = Vec::new();
    let mut writers = Vec::new();
    let mut actors = Vec::new();
    let mut composers = Vec::new();

    let mut stmt = conn.prepare(
        "SELECT tmdb_person_id, person_name, profile_path, role_group, job,
                character_name, billing_order, episode_count
         FROM tmdb_score_credits
         WHERE album_id = ?1
         ORDER BY billing_order ASC, id ASC",
    )?;
    let rows = stmt.query_map(params![album_id], |row| {
        Ok(TmdbCreditPerson {
            tmdb_person_id: row.get(0)?,
            person_name: row.get(1)?,
            profile_path: row.get(2)?,
            role_group: row.get(3)?,
            job: row.get(4)?,
            character_name: row.get(5)?,
            billing_order: row.get(6)?,
            episode_count: row.get(7)?,
        })
    })?;

    for row in rows {
        let person = row?;
        match person.role_group.as_str() {
            "director" => directors.push(person),
            "creator" => creators.push(person),
            "writer" => writers.push(person),
            "actor" => actors.push(person),
            "composer" => composers.push(person),
            _ => {}
        }
    }

    Ok(AlbumTmdbCreditsResponse {
        album_id: album.album_id,
        eligible_score,
        album_title: Some(album.album),
        album_artist: album.album_artist_display,
        album_year: album.year,
        canonical_genre: album.canonical_genre,
        match_info,
        directors,
        creators,
        writers,
        actors,
        composers,
    })
}

pub(crate) fn read_sync_status(conn: &Connection) -> Result<TmdbScoreSyncStatus> {
    let in_list = eligible_genre_sql_in_list();
    let eligible_albums: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM albums WHERE lower(trim(COALESCE(genre_normalized, ''))) IN ({in_list})"),
        [],
        |row| row.get(0),
    )?;
    let matched_albums: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tmdb_score_matches m INNER JOIN albums a ON a.id = m.album_id WHERE m.status = 'matched'",
        [],
        |row| row.get(0),
    )?;
    let unmatched_albums: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tmdb_score_matches m INNER JOIN albums a ON a.id = m.album_id WHERE m.status = 'unmatched'",
        [],
        |row| row.get(0),
    )?;
    let ignored_albums: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tmdb_score_matches m INNER JOIN albums a ON a.id = m.album_id WHERE m.status = 'ignored'",
        [],
        |row| row.get(0),
    )?;
    let pending_albums: i64 = conn.query_row(
        &format!(
            "SELECT COUNT(*) FROM albums a
             LEFT JOIN tmdb_score_matches m ON m.album_id = a.id
             WHERE lower(trim(COALESCE(a.genre_normalized, ''))) IN ({in_list})
               AND m.album_id IS NULL"
        ),
        [],
        |row| row.get(0),
    )?;
    let movie_matches: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tmdb_score_matches m INNER JOIN albums a ON a.id = m.album_id WHERE m.status = 'matched' AND m.media_type = 'movie'",
        [],
        |row| row.get(0),
    )?;
    let tv_matches: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tmdb_score_matches m INNER JOIN albums a ON a.id = m.album_id WHERE m.status = 'matched' AND m.media_type = 'tv'",
        [],
        |row| row.get(0),
    )?;
    let based_on_book_matches: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tmdb_score_matches m INNER JOIN albums a ON a.id = m.album_id WHERE m.status = 'matched' AND m.based_on_book = 1",
        [],
        |row| row.get(0),
    )?;
    let total_people: i64 = conn.query_row(
        "SELECT COUNT(DISTINCT c.tmdb_person_id) FROM tmdb_score_credits c INNER JOIN tmdb_score_matches m ON m.album_id = c.album_id INNER JOIN albums a ON a.id = m.album_id WHERE m.status = 'matched' AND c.role_group != 'composer'",
        [],
        |row| row.get(0),
    )?;

    Ok(TmdbScoreSyncStatus {
        eligible_albums,
        matched_albums,
        unmatched_albums,
        ignored_albums,
        pending_albums,
        movie_matches,
        tv_matches,
        based_on_book_matches,
        total_people,
    })
}

fn parse_search_terms(raw: &str) -> Vec<String> {
    let mut terms = Vec::new();
    for part in raw.split([',', ';']) {
        let normalized = part.trim().to_lowercase();
        if !normalized.is_empty() && !terms.contains(&normalized) {
            terms.push(normalized);
        }
    }
    terms
}

fn escape_like_term(term: &str) -> String {
    term.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

fn push_like_any_term_clause(
    column_expr: &str,
    raw: Option<&str>,
    clauses: &mut Vec<String>,
    bound: &mut Vec<Value>,
) {
    let Some(raw) = raw else {
        return;
    };
    let terms = parse_search_terms(raw);
    if terms.is_empty() {
        return;
    }
    let mut term_clauses = Vec::with_capacity(terms.len());
    for term in terms {
        bound.push(Value::Text(format!("%{}%", escape_like_term(&term))));
        term_clauses.push(format!(
            "{column_expr} LIKE ?{} ESCAPE '\\'",
            bound.len()
        ));
    }
    if term_clauses.len() == 1 {
        clauses.push(term_clauses.remove(0));
    } else {
        clauses.push(format!("({})", term_clauses.join(" OR ")));
    }
}

fn push_role_filter_clause_for(
    alias: &str,
    role_group: Option<&str>,
    clauses: &mut Vec<String>,
) {
    match role_group.unwrap_or("all").trim().to_ascii_lowercase().as_str() {
        "" | "all" => {
            clauses.push(format!("{alias}.role_group != 'composer'"));
        }
        "actor" => {
            clauses.push(format!("{alias}.role_group = 'actor'"));
        }
        "director" => {
            clauses.push(format!("{alias}.role_group = 'director'"));
        }
        "creator" => {
            clauses.push(format!("{alias}.role_group = 'creator'"));
        }
        "writer" => {
            clauses.push(format!("{alias}.role_group = 'writer'"));
        }
        "screenplay" => {
            clauses.push(format!(
                "{alias}.role_group = 'writer' AND lower({alias}.job) LIKE '%screenplay%'"
            ));
        }
        "novel" => {
            clauses.push(format!(
                "{alias}.role_group = 'writer' AND (lower({alias}.job) LIKE '%novel%' OR lower({alias}.job) IN ('book', 'short story', 'graphic novel', 'comic book', 'novella'))"
            ));
        }
        _ => {
            clauses.push(format!("{alias}.role_group != 'composer'"));
        }
    }
}

fn push_role_filter_clause(role_group: Option<&str>, clauses: &mut Vec<String>) {
    push_role_filter_clause_for("c", role_group, clauses);
}

fn push_album_filter_clauses(
    genre: Option<&str>,
    genres: Option<&[String]>,
    excluded_genres: Option<&[String]>,
    year_from: Option<i32>,
    year_to: Option<i32>,
    completeness_min: Option<f64>,
    completeness_max: Option<f64>,
    clauses: &mut Vec<String>,
    bound: &mut Vec<Value>,
) {
    let mut include_genres: Vec<String> = genres
        .unwrap_or(&[])
        .iter()
        .map(|g| g.trim().to_lowercase())
        .filter(|g| !g.is_empty())
        .collect();
    if let Some(single) = genre.map(str::trim).filter(|s| !s.is_empty()) {
        let lower = single.to_lowercase();
        if !include_genres.contains(&lower) {
            include_genres.push(lower);
        }
    }
    if !include_genres.is_empty() {
        let mut placeholders = Vec::with_capacity(include_genres.len());
        for g in include_genres {
            bound.push(Value::Text(g));
            placeholders.push(format!("?{}", bound.len()));
        }
        clauses.push(format!(
            "lower(COALESCE(a.genre_normalized, '')) IN ({})",
            placeholders.join(", ")
        ));
    }

    let exclude_list: Vec<String> = excluded_genres
        .unwrap_or(&[])
        .iter()
        .map(|g| g.trim().to_lowercase())
        .filter(|g| !g.is_empty())
        .collect();
    if !exclude_list.is_empty() {
        let mut placeholders = Vec::with_capacity(exclude_list.len());
        for g in exclude_list {
            bound.push(Value::Text(g));
            placeholders.push(format!("?{}", bound.len()));
        }
        clauses.push(format!(
            "lower(COALESCE(a.genre_normalized, '')) NOT IN ({})",
            placeholders.join(", ")
        ));
    }

    if let Some(yf) = year_from {
        bound.push(Value::Integer(i64::from(yf)));
        clauses.push(format!(
            "COALESCE(m.release_year, a.year) >= ?{}",
            bound.len()
        ));
    }

    if let Some(yt) = year_to {
        bound.push(Value::Integer(i64::from(yt)));
        clauses.push(format!(
            "COALESCE(m.release_year, a.year) <= ?{}",
            bound.len()
        ));
    }

    if let Some(min_pct) = completeness_min.filter(|v| v.is_finite() && *v > 0.0) {
        let ratio = (min_pct.clamp(0.0, 100.0) / 100.0) - 1e-9;
        bound.push(Value::Real(ratio));
        clauses.push(format!("a.rating_completeness >= ?{}", bound.len()));
    }

    if let Some(max_pct) = completeness_max.filter(|v| v.is_finite() && *v < 100.0) {
        let ratio = (max_pct.clamp(0.0, 100.0) / 100.0) + 1e-9;
        bound.push(Value::Real(ratio));
        clauses.push(format!("a.rating_completeness <= ?{}", bound.len()));
    }
}

pub(crate) fn query_person_chart(
    conn: &Connection,
    request: &TmdbPersonChartRequest,
) -> Result<TmdbPersonChartResponse> {
    let mut clauses = vec!["m.status = 'matched'".to_owned()];
    let mut bound: Vec<Value> = Vec::new();

    push_role_filter_clause(request.role_group.as_deref(), &mut clauses);

    if let Some(media_type) = request
        .media_type
        .as_deref()
        .map(str::trim)
        .filter(|s| *s == "movie" || *s == "tv")
    {
        bound.push(Value::Text(media_type.to_owned()));
        clauses.push(format!("m.media_type = ?{}", bound.len()));
    }

    if request.based_on_book_only.unwrap_or(false) {
        clauses.push("m.based_on_book = 1".to_owned());
    }

    push_like_any_term_clause(
        "lower(c.person_name)",
        request.search.as_deref(),
        &mut clauses,
        &mut bound,
    );

    push_like_any_term_clause(
        "lower(COALESCE(a.album_artist_display, ''))",
        request.composer.as_deref(),
        &mut clauses,
        &mut bound,
    );

    push_album_filter_clauses(
        request.genre.as_deref(),
        request.genres.as_deref(),
        request.excluded_genres.as_deref(),
        request.year_from,
        request.year_to,
        request.completeness_min,
        request.completeness_max,
        &mut clauses,
        &mut bound,
    );

    let where_sql = clauses.join(" AND ");
    let min_albums = request.min_albums.unwrap_or(1).max(1) as i64;
    let limit = request.limit.unwrap_or(150).clamp(1, 500) as usize;

    // Fetch distinct (person, album) pairs with album stats and roles, then aggregate in Rust
    // for accurate multi-role deduplication per album (e.g., someone who both directed & wrote a film).
    let sql = format!(
        "SELECT
            c.tmdb_person_id,
            c.person_name,
            c.profile_path,
            c.role_group,
            c.job,
            a.id,
            COALESCE(m.tmdb_title, a.album, ''),
            a.album_artist_display,
            m.media_type,
            m.based_on_book,
            a.album_score,
            a.effective_album_rating,
            a.loved_tracks,
            a.total_tracks,
            (SELECT COUNT(*) FROM tracks t WHERE t.album_id = a.id AND t.normalized_rating = 100),
            COALESCE(m.tmdb_id, 0)
         FROM tmdb_score_credits c
         INNER JOIN tmdb_score_matches m ON m.album_id = c.album_id
         INNER JOIN albums a ON a.id = m.album_id
         WHERE {where_sql}"
    );

    #[derive(Default)]
    struct PersonAcc {
        tmdb_person_id: i64,
        person_name: String,
        profile_path: Option<String>,
        roles: HashSet<String>,
        albums: HashMap<String, AlbumContrib>,
    }

    struct AlbumContrib {
        title: String,
        composer: Option<String>,
        media_type: String,
        based_on_book: bool,
        album_score: Option<f64>,
        rating: Option<i32>,
        loved_tracks: i64,
        five_star_tracks: i64,
        total_tracks: i64,
    }

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(bound.iter()), |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, Option<String>>(7)?,
            row.get::<_, Option<String>>(8)?,
            row.get::<_, i64>(9)? != 0,
            row.get::<_, Option<f64>>(10)?,
            row.get::<_, Option<i32>>(11)?,
            row.get::<_, i64>(12)?,
            row.get::<_, i64>(13)?,
            row.get::<_, i64>(14)?,
            row.get::<_, i64>(15)?,
        ))
    })?;

    let deduplicate = request.deduplicate_by_title.unwrap_or(false);
    let mut people: HashMap<i64, PersonAcc> = HashMap::new();
    for row in rows {
        let (
            person_id,
            person_name,
            profile_path,
            role_group,
            job,
            album_id,
            title,
            composer,
            media_type,
            based_on_book,
            album_score,
            rating,
            loved_tracks,
            total_tracks,
            five_star_tracks,
            tmdb_id,
        ) = row?;

        let acc = people.entry(person_id).or_insert_with(|| PersonAcc {
            tmdb_person_id: person_id,
            person_name: person_name.clone(),
            profile_path: profile_path.clone(),
            ..Default::default()
        });
        if acc.profile_path.is_none() && profile_path.is_some() {
            acc.profile_path = profile_path;
        }
        let role_label = match role_group.as_str() {
            "actor" => "Actor".to_owned(),
            "director" => "Director".to_owned(),
            "creator" => "Creator".to_owned(),
            "writer" => {
                if is_book_adaptation_job(&job) {
                    format!("Writer ({job})")
                } else if job.eq_ignore_ascii_case("screenplay") {
                    "Screenplay".to_owned()
                } else {
                    "Writer".to_owned()
                }
            }
            other => other.to_owned(),
        };
        acc.roles.insert(role_label);
        let media_type_str = media_type.unwrap_or_else(|| "movie".to_owned());
        let group_key = if deduplicate && tmdb_id > 0 {
            format!("{media_type_str}:{tmdb_id}")
        } else {
            album_id
        };
        let contrib = AlbumContrib {
            title,
            composer,
            media_type: media_type_str,
            based_on_book,
            album_score,
            rating,
            loved_tracks,
            five_star_tracks,
            total_tracks,
        };
        match acc.albums.get_mut(&group_key) {
            Some(existing) => {
                // Keep the highest-scoring (then highest-rated) representative album for this title.
                let better = (
                    contrib.album_score.unwrap_or(-1.0),
                    contrib.rating.unwrap_or(-1),
                    contrib.loved_tracks,
                ) > (
                    existing.album_score.unwrap_or(-1.0),
                    existing.rating.unwrap_or(-1),
                    existing.loved_tracks,
                );
                if better {
                    *existing = contrib;
                }
            }
            None => {
                acc.albums.insert(group_key, contrib);
            }
        }
    }

    let mut result_rows: Vec<TmdbPersonChartRow> = people
        .into_values()
        .filter(|acc| (acc.albums.len() as i64) >= min_albums)
        .map(|acc| {
            let album_count = acc.albums.len() as i64;
            let mut movie_count = 0_i64;
            let mut tv_count = 0_i64;
            let mut based_on_book_count = 0_i64;
            let mut score_sum = 0.0_f64;
            let mut score_n = 0_i64;
            let mut rating_sum = 0.0_f64;
            let mut rating_n = 0_i64;
            let mut loved_tracks = 0_i64;
            let mut five_star_tracks = 0_i64;
            let mut total_tracks = 0_i64;
            let mut composer_counts: HashMap<String, i64> = HashMap::new();
            let mut scored_titles: Vec<(f64, String)> = Vec::new();

            for contrib in acc.albums.values() {
                if contrib.media_type == "tv" {
                    tv_count += 1;
                } else {
                    movie_count += 1;
                }
                if contrib.based_on_book {
                    based_on_book_count += 1;
                }
                if let Some(s) = contrib.album_score {
                    score_sum += s;
                    score_n += 1;
                }
                if let Some(r) = contrib.rating {
                    rating_sum += f64::from(r);
                    rating_n += 1;
                }
                loved_tracks += contrib.loved_tracks;
                five_star_tracks += contrib.five_star_tracks;
                total_tracks += contrib.total_tracks;
                if let Some(c) = contrib.composer.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                    *composer_counts.entry(c.to_owned()).or_insert(0) += 1;
                }
                scored_titles.push((contrib.album_score.unwrap_or(-1.0), contrib.title.clone()));
            }

            let mut top_composers: Vec<(String, i64)> = composer_counts.into_iter().collect();
            top_composers.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            let top_composers: Vec<String> = top_composers.into_iter().take(3).map(|(c, _)| c).collect();

            scored_titles.sort_by(|a, b| {
                b.0.partial_cmp(&a.0)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.1.cmp(&b.1))
            });
            let sample_titles: Vec<String> = scored_titles.into_iter().take(3).map(|(_, t)| t).collect();

            let mut roles: Vec<String> = acc.roles.into_iter().collect();
            roles.sort();

            TmdbPersonChartRow {
                tmdb_person_id: acc.tmdb_person_id,
                person_name: acc.person_name,
                profile_path: acc.profile_path,
                roles,
                album_count,
                movie_count,
                tv_count,
                based_on_book_count,
                average_album_score: if score_n > 0 {
                    Some(score_sum / (score_n as f64))
                } else {
                    None
                },
                average_rating: if rating_n > 0 {
                    Some(rating_sum / (rating_n as f64))
                } else {
                    None
                },
                loved_tracks,
                five_star_tracks,
                total_tracks,
                top_composers,
                sample_titles,
            }
        })
        .collect();

    let desc = !request
        .sort_direction
        .as_deref()
        .is_some_and(|d| d.eq_ignore_ascii_case("asc"));
    let sort_by = request.sort_by.as_deref().unwrap_or("albumCount");

    result_rows.sort_by(|a, b| {
        let ord = match sort_by {
            "averageAlbumScore" => a
                .average_album_score
                .unwrap_or(-1.0)
                .partial_cmp(&b.average_album_score.unwrap_or(-1.0))
                .unwrap_or(std::cmp::Ordering::Equal),
            "averageRating" => a
                .average_rating
                .unwrap_or(-1.0)
                .partial_cmp(&b.average_rating.unwrap_or(-1.0))
                .unwrap_or(std::cmp::Ordering::Equal),
            "lovedTracks" => a.loved_tracks.cmp(&b.loved_tracks),
            "fiveStarTracks" => a.five_star_tracks.cmp(&b.five_star_tracks),
            "totalTracks" => a.total_tracks.cmp(&b.total_tracks),
            "basedOnBookCount" => a.based_on_book_count.cmp(&b.based_on_book_count),
            "name" => a.person_name.to_lowercase().cmp(&b.person_name.to_lowercase()),
            _ => a.album_count.cmp(&b.album_count),
        };
        let ordered = if desc { ord.reverse() } else { ord };
        ordered
            .then_with(|| b.album_count.cmp(&a.album_count))
            .then_with(|| {
                b.average_album_score
                    .unwrap_or(-1.0)
                    .partial_cmp(&a.average_album_score.unwrap_or(-1.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.person_name.cmp(&b.person_name))
    });

    let total_count = result_rows.len() as i64;
    result_rows.truncate(limit);

    Ok(TmdbPersonChartResponse {
        rows: result_rows,
        total_count,
    })
}

fn cmp_opt_f64_nulls_last(a: Option<f64>, b: Option<f64>, desc: bool) -> std::cmp::Ordering {
    match (a, b) {
        (Some(va), Some(vb)) => {
            let ord = va.total_cmp(&vb);
            if desc {
                ord.reverse()
            } else {
                ord
            }
        }
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

fn cmp_opt_ord_nulls_last<T: Ord>(a: Option<T>, b: Option<T>, desc: bool) -> std::cmp::Ordering {
    match (a, b) {
        (Some(va), Some(vb)) => {
            let ord = va.cmp(&vb);
            if desc {
                ord.reverse()
            } else {
                ord
            }
        }
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

fn is_better_representative_album(
    cand_score: Option<f64>,
    cand_rating: Option<i32>,
    cand_loved: i64,
    curr_score: Option<f64>,
    curr_rating: Option<i32>,
    curr_loved: i64,
) -> bool {
    cmp_opt_f64_nulls_last(cand_score, curr_score, true)
        .then_with(|| cmp_opt_ord_nulls_last(cand_rating, curr_rating, true))
        .then_with(|| cand_loved.cmp(&curr_loved).reverse())
        == std::cmp::Ordering::Less
}

fn sort_score_album_rows(rows: &mut [TmdbScoreAlbumRow], sort_by: &str, desc: bool) {
    rows.sort_by(|a, b| {
        let ord = match sort_by {
            "rating" => cmp_opt_ord_nulls_last(
                a.effective_album_rating,
                b.effective_album_rating,
                desc,
            )
            .then_with(|| cmp_opt_f64_nulls_last(a.album_score, b.album_score, true)),
            "year" => cmp_opt_ord_nulls_last(
                a.release_year.or(a.year),
                b.release_year.or(b.year),
                desc,
            )
            .then_with(|| a.album.cmp(&b.album)),
            "title" => {
                let primary = a.tmdb_title.to_lowercase().cmp(&b.tmdb_title.to_lowercase());
                if desc {
                    primary.reverse()
                } else {
                    primary
                }
            }
            "lovedTracks" => {
                let primary = a.loved_tracks.cmp(&b.loved_tracks);
                let primary = if desc { primary.reverse() } else { primary };
                primary.then_with(|| cmp_opt_f64_nulls_last(a.album_score, b.album_score, true))
            }
            _ => cmp_opt_f64_nulls_last(a.album_score, b.album_score, desc).then_with(|| {
                cmp_opt_ord_nulls_last(a.effective_album_rating, b.effective_album_rating, true)
            }),
        };
        ord.then_with(|| a.album_id.cmp(&b.album_id))
    });
}

pub(crate) fn query_score_albums(
    conn: &Connection,
    request: &TmdbScoreAlbumsRequest,
) -> Result<TmdbScoreAlbumsResponse> {
    let mut clauses = vec!["m.status = 'matched'".to_owned()];
    let mut bound: Vec<Value> = Vec::new();

    if let Some(media_type) = request
        .media_type
        .as_deref()
        .map(str::trim)
        .filter(|s| *s == "movie" || *s == "tv")
    {
        bound.push(Value::Text(media_type.to_owned()));
        clauses.push(format!("m.media_type = ?{}", bound.len()));
    }

    if request.based_on_book_only.unwrap_or(false) {
        clauses.push("m.based_on_book = 1".to_owned());
    }

    push_like_any_term_clause(
        "lower(COALESCE(a.album_artist_display, ''))",
        request.composer.as_deref(),
        &mut clauses,
        &mut bound,
    );

    push_album_filter_clauses(
        request.genre.as_deref(),
        request.genres.as_deref(),
        request.excluded_genres.as_deref(),
        request.year_from,
        request.year_to,
        request.completeness_min,
        request.completeness_max,
        &mut clauses,
        &mut bound,
    );

    if let Some(search) = request.search.as_deref() {
        let terms = parse_search_terms(search);
        if !terms.is_empty() {
            let mut role_clauses = Vec::new();
            push_role_filter_clause_for("c2", request.role_group.as_deref(), &mut role_clauses);
            let role_sql = role_clauses.join(" AND ");
            let mut term_clauses = Vec::with_capacity(terms.len());
            for term in terms {
                bound.push(Value::Text(format!("%{}%", escape_like_term(&term))));
                let p = bound.len();
                term_clauses.push(format!(
                    "(lower(COALESCE(a.album, '')) LIKE ?{p} ESCAPE '\\'
                      OR lower(COALESCE(m.tmdb_title, '')) LIKE ?{p} ESCAPE '\\'
                      OR lower(COALESCE(a.album_artist_display, '')) LIKE ?{p} ESCAPE '\\'
                      OR EXISTS (
                          SELECT 1 FROM tmdb_score_credits c2
                          WHERE c2.album_id = a.id AND {role_sql} AND lower(c2.person_name) LIKE ?{p} ESCAPE '\\'
                      ))"
                ));
            }
            clauses.push(format!("({})", term_clauses.join(" OR ")));
        }
    }

    // Person filter (by exact TMDB person ID or person name)
    let mut person_subclauses: Vec<String> = Vec::new();
    if let Some(person_id) = request.tmdb_person_id {
        bound.push(Value::Integer(person_id));
        person_subclauses.push(format!("c.tmdb_person_id = ?{}", bound.len()));
    } else {
        push_like_any_term_clause(
            "lower(c.person_name)",
            request.person_name.as_deref(),
            &mut person_subclauses,
            &mut bound,
        );
    }

    if !person_subclauses.is_empty() {
        push_role_filter_clause(request.role_group.as_deref(), &mut person_subclauses);
        clauses.push(format!(
            "EXISTS (SELECT 1 FROM tmdb_score_credits c WHERE c.album_id = a.id AND {})",
            person_subclauses.join(" AND ")
        ));
    }

    let where_sql = clauses.join(" AND ");
    let sort_by = request.sort_by.as_deref().unwrap_or("albumScore");
    let desc = !request
        .sort_direction
        .as_deref()
        .is_some_and(|d| d.eq_ignore_ascii_case("asc"));
    let dir = if desc { "DESC" } else { "ASC" };
    let order_sql = match sort_by {
        "rating" => format!("a.effective_album_rating {dir} NULLS LAST, a.album_score DESC NULLS LAST"),
        "year" => format!("COALESCE(m.release_year, a.year) {dir} NULLS LAST, a.album ASC"),
        "title" => format!("lower(COALESCE(m.tmdb_title, a.album, '')) {dir}"),
        "lovedTracks" => format!("a.loved_tracks {dir}, a.album_score DESC NULLS LAST"),
        _ => format!("a.album_score {dir} NULLS LAST, a.effective_album_rating DESC NULLS LAST"),
    };

    let limit = request.limit.unwrap_or(200).clamp(1, 1000) as i64;
    let deduplicate = request.deduplicate_by_title.unwrap_or(false);
    let mut total_count: i64 = if deduplicate {
        0
    } else {
        conn.query_row(
            &format!(
                "SELECT COUNT(*) FROM tmdb_score_matches m INNER JOIN albums a ON a.id = m.album_id WHERE {where_sql}"
            ),
            rusqlite::params_from_iter(bound.iter()),
            |row| row.get(0),
        )?
    };

    let sql = if deduplicate {
        format!(
            "SELECT
                a.id,
                COALESCE(a.album, ''),
                a.album_artist_display,
                a.canonical_genre,
                a.year,
                a.album_score,
                a.effective_album_rating,
                a.rating_completeness,
                a.total_tracks,
                a.loved_tracks,
                COALESCE(m.media_type, 'movie'),
                COALESCE(m.tmdb_id, 0),
                COALESCE(m.tmdb_title, a.album, ''),
                m.release_year,
                m.poster_path,
                m.based_on_book,
                m.composer_matched
             FROM tmdb_score_matches m
             INNER JOIN albums a ON a.id = m.album_id
             WHERE {where_sql}
             ORDER BY a.id ASC"
        )
    } else {
        bound.push(Value::Integer(limit));
        let limit_param = bound.len();
        format!(
            "SELECT
                a.id,
                COALESCE(a.album, ''),
                a.album_artist_display,
                a.canonical_genre,
                a.year,
                a.album_score,
                a.effective_album_rating,
                a.rating_completeness,
                a.total_tracks,
                a.loved_tracks,
                COALESCE(m.media_type, 'movie'),
                COALESCE(m.tmdb_id, 0),
                COALESCE(m.tmdb_title, a.album, ''),
                m.release_year,
                m.poster_path,
                m.based_on_book,
                m.composer_matched
             FROM tmdb_score_matches m
             INNER JOIN albums a ON a.id = m.album_id
             WHERE {where_sql}
             ORDER BY {order_sql}
             LIMIT ?{limit_param}"
        )
    };

    let mut stmt = conn.prepare(&sql)?;
    let mut rows: Vec<TmdbScoreAlbumRow> = stmt
        .query_map(rusqlite::params_from_iter(bound.iter()), |row| {
            Ok(TmdbScoreAlbumRow {
                album_id: row.get(0)?,
                album: row.get(1)?,
                album_artist_display: row.get(2)?,
                canonical_genre: row.get(3)?,
                year: row.get(4)?,
                album_score: row.get(5)?,
                effective_album_rating: row.get(6)?,
                rating_completeness: row.get(7)?,
                total_tracks: row.get(8)?,
                loved_tracks: row.get(9)?,
                media_type: row.get(10)?,
                tmdb_id: row.get(11)?,
                tmdb_title: row.get(12)?,
                release_year: row.get(13)?,
                poster_path: row.get(14)?,
                based_on_book: row.get::<_, i64>(15)? != 0,
                composer_matched: row.get::<_, i64>(16)? != 0,
                matched_person_roles: Vec::new(),
                directors: Vec::new(),
                creators: Vec::new(),
                novel_authors: Vec::new(),
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    if deduplicate {
        let mut best_index: HashMap<(String, i64), usize> = HashMap::new();
        let mut deduped: Vec<TmdbScoreAlbumRow> = Vec::new();
        for row in rows {
            if row.tmdb_id <= 0 {
                deduped.push(row);
                continue;
            }
            let key = (row.media_type.clone(), row.tmdb_id);
            match best_index.get(&key).copied() {
                Some(idx) => {
                    let existing = &deduped[idx];
                    if is_better_representative_album(
                        row.album_score,
                        row.effective_album_rating,
                        row.loved_tracks,
                        existing.album_score,
                        existing.effective_album_rating,
                        existing.loved_tracks,
                    ) {
                        deduped[idx] = row;
                    }
                }
                None => {
                    best_index.insert(key, deduped.len());
                    deduped.push(row);
                }
            }
        }
        sort_score_album_rows(&mut deduped, sort_by, desc);
        total_count = deduped.len() as i64;
        deduped.truncate(limit as usize);
        rows = deduped;
    }

    if !rows.is_empty() {
        let mut credit_stmt = conn.prepare(
            "SELECT tmdb_person_id, person_name, role_group, job, character_name
             FROM tmdb_score_credits
             WHERE album_id = ?1
             ORDER BY billing_order ASC, id ASC",
        )?;
        let person_name_needles = request
            .person_name
            .as_deref()
            .map(parse_search_terms)
            .unwrap_or_default();

        for album_row in &mut rows {
            let credits = credit_stmt.query_map(params![&album_row.album_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(4)?,
                ))
            })?;
            for item in credits {
                let (pid, pname, role_group, job, character_name) = item?;
                if role_group == "director" && !album_row.directors.contains(&pname) {
                    album_row.directors.push(pname.clone());
                } else if role_group == "creator" && !album_row.creators.contains(&pname) {
                    album_row.creators.push(pname.clone());
                } else if role_group == "writer" && is_book_adaptation_job(&job) {
                    let entry = format!("{pname} ({job})");
                    if !album_row.novel_authors.contains(&entry) {
                        album_row.novel_authors.push(entry);
                    }
                }

                let pname_lower = pname.to_lowercase();
                let is_target_person = request
                    .tmdb_person_id
                    .is_some_and(|target| target == pid)
                    || person_name_needles
                        .iter()
                        .any(|needle| pname_lower.contains(needle));
                if is_target_person {
                    let role_desc = if role_group == "actor" {
                        match character_name {
                            Some(ch) if !ch.is_empty() => format!("Actor ({ch})"),
                            _ => "Actor".to_owned(),
                        }
                    } else {
                        job.clone()
                    };
                    if !album_row.matched_person_roles.contains(&role_desc) {
                        album_row.matched_person_roles.push(role_desc);
                    }
                }
            }
        }
    }

    Ok(TmdbScoreAlbumsResponse { rows, total_count })
}

// ---------------------------------------------------------------------------
// Sync & Single-Album Operations
// ---------------------------------------------------------------------------

pub fn fetch_album(app: &AppHandle, album_id: &str, force_refresh: bool) -> Result<AlbumTmdbCreditsResponse> {
    if !force_refresh {
        let (conn, _) = db::open_read(app)?;
        let existing = read_album_credits(&conn, album_id)?;
        if existing.match_info.is_some() {
            return Ok(existing);
        }
    }

    let creds = load_credentials()?.ok_or_else(|| {
        anyhow::anyhow!("TMDB credentials are not configured. Add them in Settings > Providers.")
    })?;

    let album = {
        let (conn, _) = db::open_read(app)?;
        load_album_row(&conn, album_id)?
            .ok_or_else(|| anyhow::anyhow!("Album not found: {album_id}"))?
    };

    match match_album_against_tmdb(&creds, &album)? {
        Some((media, composer_matched, confidence, note)) => {
            let (conn, _) = db::open(app)?;
            save_match(
                &conn,
                album_id,
                &media,
                composer_matched,
                &confidence,
                &note,
                false,
            )?;
            read_album_credits(&conn, album_id)
        }
        None => {
            let (conn, _) = db::open(app)?;
            save_status_only(
                &conn,
                album_id,
                "unmatched",
                "No confident TMDB movie or TV match found.",
                false,
            )?;
            read_album_credits(&conn, album_id)
        }
    }
}

pub fn set_manual_match(
    app: &AppHandle,
    album_id: &str,
    media_type: &str,
    tmdb_id: i64,
) -> Result<AlbumTmdbCreditsResponse> {
    if media_type != "movie" && media_type != "tv" {
        bail!("media_type must be 'movie' or 'tv'");
    }
    let creds = load_credentials()?.ok_or_else(|| {
        anyhow::anyhow!("TMDB credentials are not configured. Add them in Settings > Providers.")
    })?;
    let album = {
        let (conn, _) = db::open_read(app)?;
        load_album_row(&conn, album_id)?
            .ok_or_else(|| anyhow::anyhow!("Album not found: {album_id}"))?
    };
    let media = fetch_tmdb_media_details(&creds, media_type, tmdb_id)?;
    let composers: Vec<TmdbCreditPerson> = media
        .credits
        .iter()
        .filter(|c| c.role_group == "composer")
        .cloned()
        .collect();
    let composer_matched =
        composer_matches_album_artist(album.album_artist_display.as_deref(), &composers);
    let note = format!(
        "Manually matched {} \"{}\"",
        if media_type == "tv" { "TV series" } else { "movie" },
        media.tmdb_title
    );

    let (conn, _) = db::open(app)?;
    save_match(&conn, album_id, &media, composer_matched, "manual", &note, true)?;
    read_album_credits(&conn, album_id)
}

pub fn clear_match(app: &AppHandle, album_id: &str, ignore: bool) -> Result<AlbumTmdbCreditsResponse> {
    let (conn, _) = db::open(app)?;
    if ignore {
        save_status_only(
            &conn,
            album_id,
            "ignored",
            "Marked as not a movie or TV score.",
            true,
        )?;
    } else {
        conn.execute(
            "DELETE FROM tmdb_score_credits WHERE album_id = ?1",
            params![album_id],
        )?;
        conn.execute(
            "DELETE FROM tmdb_score_matches WHERE album_id = ?1",
            params![album_id],
        )?;
    }
    read_album_credits(&conn, album_id)
}

pub fn search_titles(
    query: &str,
    media_type: Option<&str>,
    year: Option<i32>,
) -> Result<Vec<TmdbSearchCandidate>> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let creds = load_credentials()?.ok_or_else(|| {
        anyhow::anyhow!("TMDB credentials are not configured. Add them in Settings > Providers.")
    })?;
    let mut results = Vec::new();
    match media_type.unwrap_or("all") {
        "movie" => {
            results.extend(search_tmdb_endpoint(&creds, "movie", query, year)?);
        }
        "tv" => {
            results.extend(search_tmdb_endpoint(&creds, "tv", query, year)?);
        }
        _ => {
            if let Ok(movies) = search_tmdb_endpoint(&creds, "movie", query, year) {
                results.extend(movies);
            }
            if let Ok(tvs) = search_tmdb_endpoint(&creds, "tv", query, year) {
                results.extend(tvs);
            }
        }
    }
    Ok(results)
}

pub fn sync(app: &AppHandle, limit: u32, retry_unmatched: bool) -> Result<TmdbScoreSyncSummary> {
    let creds = load_credentials()?.ok_or_else(|| {
        anyhow::anyhow!("TMDB credentials are not configured. Add them in Settings > Providers.")
    })?;

    let in_list = eligible_genre_sql_in_list();
    let max_items = if limit == 0 { 1_000_000 } else { limit.min(1_000_000) } as i64;

    let albums: Vec<EligibleAlbumRow> = {
        let (conn, _) = db::open_read(app)?;
        let filter = if retry_unmatched {
            "(m.album_id IS NULL OR (m.status = 'unmatched' AND m.manual_override = 0))"
        } else {
            "m.album_id IS NULL"
        };
        let sql = format!(
            "SELECT a.id, COALESCE(a.album, ''), a.album_artist_display, a.canonical_genre, a.genre_normalized, a.year
             FROM albums a
             LEFT JOIN tmdb_score_matches m ON m.album_id = a.id
             WHERE lower(trim(COALESCE(a.genre_normalized, ''))) IN ({in_list})
               AND {filter}
             ORDER BY a.album_score DESC NULLS LAST, a.id ASC
             LIMIT ?1"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt
            .query_map(params![max_items], |row| {
                Ok(EligibleAlbumRow {
                    album_id: row.get(0)?,
                    album: row.get(1)?,
                    album_artist_display: row.get(2)?,
                    canonical_genre: row.get(3)?,
                    genre_normalized: row.get(4)?,
                    year: row.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows
    };

    let mut summary = TmdbScoreSyncSummary::default();
    let total = albums.len() as i64;
    let started = std::time::Instant::now();

    if total > 0 {
        crate::jobs::progress_with_eta(
            0,
            total,
            &format!("Starting TMDB sync for {} scores…", total),
            None,
        );
    }

    for album in &albums {
        crate::jobs::checkpoint()?;
        let step_outcome = match match_album_against_tmdb(&creds, album) {
            Ok(Some((media, composer_matched, confidence, note))) => {
                let (conn, _) = db::open(app)?;
                if save_match(
                    &conn,
                    &album.album_id,
                    &media,
                    composer_matched,
                    &confidence,
                    &note,
                    false,
                )
                .is_ok()
                {
                    summary.matched += 1;
                    match media.release_year {
                        Some(y) => format!("Matched \"{}\" ({})", media.tmdb_title, y),
                        None => format!("Matched \"{}\"", media.tmdb_title),
                    }
                } else {
                    summary.failed += 1;
                    format!("Failed saving \"{}\"", album.album)
                }
            }
            Ok(None) => {
                let (conn, _) = db::open(app)?;
                let _ = save_status_only(
                    &conn,
                    &album.album_id,
                    "unmatched",
                    "No confident TMDB movie or TV match found.",
                    false,
                );
                summary.unmatched += 1;
                format!("No match for \"{}\"", album.album)
            }
            Err(_) => {
                summary.failed += 1;
                format!("Error looking up \"{}\"", album.album)
            }
        };
        summary.checked += 1;
        let remaining = (total - i64::from(summary.checked)).max(0) as f64;
        let eta_seconds = if summary.checked >= 3 && remaining > 0.0 {
            let secs_per_album = started.elapsed().as_secs_f64() / f64::from(summary.checked);
            Some((secs_per_album * remaining).round() as i64)
        } else {
            None
        };
        crate::jobs::progress_with_eta(
            i64::from(summary.checked),
            total,
            &format!(
                "{} · {} matched, {} unmatched",
                step_outcome, summary.matched, summary.unmatched
            ),
            eta_seconds,
        );
    }

    let status = {
        let (conn, _) = db::open_read(app)?;
        read_sync_status(&conn)?
    };
    summary.remaining = status.pending_albums.max(0) as u32;
    summary.message = format!(
        "Checked {} scores: {} matched, {} unmatched{}. {} pending.",
        summary.checked,
        summary.matched,
        summary.unmatched,
        if summary.failed > 0 {
            format!(", {} failed", summary.failed)
        } else {
            String::new()
        },
        summary.remaining
    );
    Ok(summary)
}

// ---------------------------------------------------------------------------
// Tauri Commands
// ---------------------------------------------------------------------------

#[tauri::command]
#[specta::specta]
pub async fn get_tmdb_credential_status() -> Result<TmdbCredentialStatus, String> {
    tokio::task::spawn_blocking(credential_status)
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn save_tmdb_credentials(
    input: SaveTmdbCredentialsRequest,
) -> Result<TmdbCredentialStatus, String> {
    tokio::task::spawn_blocking(move || save_credentials(input))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn delete_tmdb_credentials() -> Result<TmdbCredentialStatus, String> {
    tokio::task::spawn_blocking(delete_credentials)
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn test_tmdb_connection() -> Result<TmdbConnectionTestResult, String> {
    tokio::task::spawn_blocking(test_connection)
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn get_tmdb_score_sync_status(app: AppHandle) -> Result<TmdbScoreSyncStatus, String> {
    tokio::task::spawn_blocking(move || {
        let (conn, _) = db::open_read(&app)?;
        read_sync_status(&conn)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[cfg(not(test))]
#[tauri::command]
#[specta::specta]
pub async fn start_tmdb_score_credits(
    app: AppHandle,
    limit: u32,
    retry_unmatched: bool,
) -> Result<i64, String> {
    tokio::task::spawn_blocking(move || {
        let running = crate::jobs::list_for_app(&app)
            .map_err(|error| error.to_string())?
            .into_iter()
            .find(|job| {
                job.kind == "tmdbScoreCredits"
                    && matches!(
                        job.state.as_str(),
                        "queued" | "running" | "pausing" | "paused" | "cancelling"
                    )
            });
        if running.is_some() {
            return Err(
                "TMDB score sync is already in progress. Pause, continue, or cancel it first."
                    .to_string(),
            );
        }
        crate::jobs::submit(
            &app,
            "tmdbScoreCredits",
            serde_json::json!({ "limit": limit, "retryUnmatched": retry_unmatched }),
        )
        .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("TMDB score sync task failed: {error}"))?
}

#[cfg(not(test))]
#[tauri::command]
#[specta::specta]
pub async fn sync_tmdb_score_credits(
    app: AppHandle,
    limit: u32,
    retry_unmatched: bool,
) -> Result<crate::jobs::JobOutput<TmdbScoreSyncSummary>, String> {
    crate::jobs::execute_typed(
        app,
        "tmdbScoreCredits",
        serde_json::json!({ "limit": limit, "retryUnmatched": retry_unmatched }),
    )
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn get_album_tmdb_credits(
    app: AppHandle,
    album_id: String,
) -> Result<AlbumTmdbCreditsResponse, String> {
    tokio::task::spawn_blocking(move || {
        let (conn, _) = db::open_read(&app)?;
        read_album_credits(&conn, &album_id)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn fetch_album_tmdb_credits(
    app: AppHandle,
    album_id: String,
    force_refresh: bool,
) -> Result<AlbumTmdbCreditsResponse, String> {
    tokio::task::spawn_blocking(move || fetch_album(&app, &album_id, force_refresh))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn search_tmdb_titles(
    query: String,
    media_type: Option<String>,
    year: Option<i32>,
) -> Result<Vec<TmdbSearchCandidate>, String> {
    tokio::task::spawn_blocking(move || search_titles(&query, media_type.as_deref(), year))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn set_album_tmdb_match(
    app: AppHandle,
    album_id: String,
    media_type: String,
    tmdb_id: i64,
) -> Result<AlbumTmdbCreditsResponse, String> {
    tokio::task::spawn_blocking(move || set_manual_match(&app, &album_id, &media_type, tmdb_id))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn clear_album_tmdb_match(
    app: AppHandle,
    album_id: String,
    ignore: bool,
) -> Result<AlbumTmdbCreditsResponse, String> {
    tokio::task::spawn_blocking(move || clear_match(&app, &album_id, ignore))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn get_tmdb_person_chart(
    app: AppHandle,
    request: TmdbPersonChartRequest,
) -> Result<TmdbPersonChartResponse, String> {
    tokio::task::spawn_blocking(move || {
        let (conn, _) = db::open_read(&app)?;
        query_person_chart(&conn, &request)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn get_tmdb_score_albums(
    app: AppHandle,
    request: TmdbScoreAlbumsRequest,
) -> Result<TmdbScoreAlbumsResponse, String> {
    tokio::task::spawn_blocking(move || {
        let (conn, _) = db::open_read(&app)?;
        query_score_albums(&conn, &request)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn malformed_dates_have_no_year() {
        assert_eq!(parse_year(Some("1987-05-01")), Some(1987));
        for value in ["198\u{ff1f}-05", "87", ""] {
            assert_eq!(parse_year(Some(value)), None, "{value}");
        }
    }

    #[test]
    fn cleans_soundtrack_and_season_suffixes() {
        let a = clean_score_title("First Blood (Original Motion Picture Soundtrack)", Some("action"));
        assert_eq!(a.query, "First Blood");
        assert!(!a.prefer_tv);

        let b = clean_score_title("Game of Thrones: Season 1 (Music from the HBO Series)", Some("tv"));
        assert_eq!(b.query, "Game of Thrones");
        assert!(b.prefer_tv);

        let c = clean_score_title("Jurassic Park - 20th Anniversary Edition", Some("sci-fi"));
        assert_eq!(c.query, "Jurassic Park");
        assert!(!c.prefer_tv);

        let d = clean_score_title("Dune: Original Motion Picture Score [Deluxe Edition]", Some("sci-fi"));
        assert_eq!(d.query, "Dune");
        assert!(!d.prefer_tv);
    }

    #[test]
    fn excludes_video_game_scores_from_eligible_genres() {
        assert!(is_eligible_score_genre(Some("action")));
        assert!(is_eligible_score_genre(Some("tv")));
        assert!(is_eligible_score_genre(Some("sci-fi")));
        assert!(!is_eligible_score_genre(Some("video game")));
        assert!(!is_eligible_score_genre(Some("soundtrack")));
        assert!(!is_eligible_score_genre(Some("rock")));
        assert!(!is_eligible_score_genre(None));
    }

    #[test]
    fn extracts_movie_credits_including_screenplay_and_novel() {
        let payload = json!({
            "id": 1368,
            "title": "First Blood",
            "original_title": "First Blood",
            "release_date": "1982-10-22",
            "poster_path": "/first-blood.jpg",
            "overview": "A veteran Green Beret...",
            "credits": {
                "cast": [
                    { "id": 16483, "name": "Sylvester Stallone", "character": "John Rambo", "order": 0, "profile_path": "/sly.jpg" },
                    { "id": 16484, "name": "Richard Crenna", "character": "Col. Samuel Trautman", "order": 1 }
                ],
                "crew": [
                    { "id": 100, "name": "Ted Kotcheff", "department": "Directing", "job": "Director" },
                    { "id": 200, "name": "Michael Kozoll", "department": "Writing", "job": "Screenplay" },
                    { "id": 201, "name": "David Morrell", "department": "Writing", "job": "Novel" },
                    { "id": 300, "name": "Jerry Goldsmith", "department": "Sound", "job": "Original Music Composer" }
                ]
            }
        });

        let media = extract_movie_media(&payload).expect("extract movie");
        assert_eq!(media.media_type, "movie");
        assert_eq!(media.release_year, Some(1982));
        assert!(media.based_on_book);
        assert!(media.credits.iter().any(|c| c.role_group == "actor" && c.person_name == "Sylvester Stallone"));
        assert!(media.credits.iter().any(|c| c.role_group == "director" && c.person_name == "Ted Kotcheff"));
        assert!(media.credits.iter().any(|c| c.role_group == "writer" && c.job == "Screenplay" && c.person_name == "Michael Kozoll"));
        assert!(media.credits.iter().any(|c| c.role_group == "writer" && c.job == "Novel" && c.person_name == "David Morrell"));
        let composers: Vec<_> = media.credits.iter().filter(|c| c.role_group == "composer").cloned().collect();
        assert!(composer_matches_album_artist(Some("Jerry Goldsmith"), &composers));
    }

    #[test]
    fn extracts_tv_creators_and_aggregate_credits() {
        let payload = json!({
            "id": 1399,
            "name": "Game of Thrones",
            "first_air_date": "2011-04-17",
            "created_by": [
                { "id": 9813, "name": "David Benioff" },
                { "id": 228068, "name": "D. B. Weiss" }
            ],
            "aggregate_credits": {
                "cast": [
                    { "id": 22970, "name": "Peter Dinklage", "order": 0, "total_episode_count": 67, "roles": [{ "character": "Tyrion Lannister" }] }
                ],
                "crew": [
                    { "id": 500, "name": "George R. R. Martin", "department": "Writing", "jobs": [{ "job": "Novel", "episode_count": 73 }] },
                    { "id": 600, "name": "Ramin Djawadi", "department": "Sound", "jobs": [{ "job": "Original Music Composer", "episode_count": 73 }] }
                ]
            }
        });

        let media = extract_tv_media(&payload).expect("extract tv");
        assert_eq!(media.media_type, "tv");
        assert!(media.based_on_book);
        assert_eq!(media.credits.iter().filter(|c| c.role_group == "creator").count(), 2);
        assert!(media.credits.iter().any(|c| c.role_group == "actor" && c.person_name == "Peter Dinklage" && c.character_name.as_deref() == Some("Tyrion Lannister")));
        assert!(media.credits.iter().any(|c| c.role_group == "writer" && c.job == "Novel" && c.person_name == "George R. R. Martin"));
    }

    #[test]
    fn queries_person_charts_and_book_filtered_scores() {
        let conn = Connection::open_in_memory().expect("open in-memory db");
        db::configure(&conn).expect("configure");
        db::migrate(&conn).expect("migrate");

        conn.execute_batch(
            "INSERT INTO import_runs (id, source_path, started_at, completed_at, status, track_rows, album_count)
             VALUES (1, 'lib.tsv', '2026-12-01', '2026-12-01', 'completed', 20, 3);
             INSERT INTO albums (
                 id, import_run_id, album, album_artist_display, canonical_genre, genre_normalized,
                 year, release_year, total_tracks, rated_tracks, rating_completeness, total_seconds,
                 loved_tracks, tmoe_seconds, ae_ratio, album_rating, calculated_album_rating,
                 effective_album_rating, album_score
             ) VALUES
             ('alb:rambo', 1, 'First Blood', 'Jerry Goldsmith', 'Action', 'action', 1982, 1982, 10, 10, 1.0, 2400, 4, 900, 0.375, 90, 90, 90, 18.5),
             ('alb:rocky', 1, 'Rocky', 'Bill Conti', 'Drama', 'drama', 1976, 1976, 10, 10, 1.0, 2100, 5, 1100, 0.52, 95, 95, 95, 21.0),
             ('alb:game', 1, 'Halo', 'Martin O''Donnell', 'Video Game', 'video game', 2001, 2001, 10, 10, 1.0, 2500, 3, 800, 0.32, 85, 85, 85, 16.0);"
        )
        .expect("seed albums");

        let rambo = ExtractedMedia {
            media_type: "movie".to_owned(),
            tmdb_id: 1368,
            tmdb_title: "First Blood".to_owned(),
            original_title: None,
            release_year: Some(1982),
            poster_path: None,
            overview: None,
            based_on_book: true,
            credits: vec![
                TmdbCreditPerson {
                    tmdb_person_id: 16483,
                    person_name: "Sylvester Stallone".to_owned(),
                    profile_path: None,
                    role_group: "actor".to_owned(),
                    job: "Actor".to_owned(),
                    character_name: Some("John Rambo".to_owned()),
                    billing_order: 0,
                    episode_count: None,
                },
                TmdbCreditPerson {
                    tmdb_person_id: 201,
                    person_name: "David Morrell".to_owned(),
                    profile_path: None,
                    role_group: "writer".to_owned(),
                    job: "Novel".to_owned(),
                    character_name: None,
                    billing_order: 1,
                    episode_count: None,
                },
            ],
        };
        let rocky = ExtractedMedia {
            media_type: "movie".to_owned(),
            tmdb_id: 1366,
            tmdb_title: "Rocky".to_owned(),
            original_title: None,
            release_year: Some(1976),
            poster_path: None,
            overview: None,
            based_on_book: false,
            credits: vec![TmdbCreditPerson {
                tmdb_person_id: 16483,
                person_name: "Sylvester Stallone".to_owned(),
                profile_path: None,
                role_group: "actor".to_owned(),
                job: "Actor".to_owned(),
                character_name: Some("Rocky Balboa".to_owned()),
                billing_order: 0,
                episode_count: None,
            }],
        };

        save_match(&conn, "alb:rambo", &rambo, true, "high", "matched", false).unwrap();
        save_match(&conn, "alb:rocky", &rocky, true, "high", "matched", false).unwrap();

        let status = read_sync_status(&conn).unwrap();
        assert_eq!(status.eligible_albums, 2); // video game excluded
        assert_eq!(status.matched_albums, 2);
        assert_eq!(status.based_on_book_matches, 1);

        let chart = query_person_chart(
            &conn,
            &TmdbPersonChartRequest {
                role_group: Some("actor".to_owned()),
                media_type: None,
                based_on_book_only: None,
                deduplicate_by_title: None,
                search: Some("Stallone".to_owned()),
                composer: None,
                genre: None,
                genres: None,
                excluded_genres: None,
                year_from: None,
                year_to: None,
                completeness_min: None,
                completeness_max: None,
                min_albums: None,
                sort_by: None,
                sort_direction: None,
                limit: None,
            },
        )
        .unwrap();
        assert_eq!(chart.rows.len(), 1);
        assert_eq!(chart.rows[0].person_name, "Sylvester Stallone");
        assert_eq!(chart.rows[0].album_count, 2);
        assert_eq!(chart.rows[0].based_on_book_count, 1);

        // Verify genres + excluded_genres + completeness filters
        let action_only = query_person_chart(
            &conn,
            &TmdbPersonChartRequest {
                role_group: Some("actor".to_owned()),
                media_type: None,
                based_on_book_only: None,
                deduplicate_by_title: None,
                search: Some("Stallone".to_owned()),
                composer: None,
                genre: None,
                genres: Some(vec!["Action".to_owned(), "Drama".to_owned()]),
                excluded_genres: Some(vec!["Drama".to_owned()]),
                year_from: Some(1980),
                year_to: Some(1990),
                completeness_min: Some(100.0),
                completeness_max: Some(100.0),
                min_albums: None,
                sort_by: None,
                sort_direction: None,
                limit: None,
            },
        )
        .unwrap();
        assert_eq!(action_only.rows.len(), 1);
        assert_eq!(action_only.rows[0].album_count, 1);

        let book_scores = query_score_albums(
            &conn,
            &TmdbScoreAlbumsRequest {
                tmdb_person_id: Some(16483),
                person_name: None,
                role_group: Some("actor".to_owned()),
                media_type: None,
                based_on_book_only: Some(true),
                deduplicate_by_title: None,
                search: None,
                composer: None,
                genre: None,
                genres: None,
                excluded_genres: None,
                year_from: None,
                year_to: None,
                completeness_min: None,
                completeness_max: None,
                sort_by: None,
                sort_direction: None,
                limit: None,
            },
        )
        .unwrap();
        assert_eq!(book_scores.rows.len(), 1);
        assert_eq!(book_scores.rows[0].album_id, "alb:rambo");
        assert!(book_scores.rows[0].based_on_book);
        assert_eq!(book_scores.rows[0].novel_authors, vec!["David Morrell (Novel)"]);
    }

    #[test]
    fn parses_and_queries_multiple_people_for_comparison() {
        assert_eq!(
            parse_search_terms("arnold schwarzenegger,sylvester stallone,bruce willis"),
            vec![
                "arnold schwarzenegger".to_owned(),
                "sylvester stallone".to_owned(),
                "bruce willis".to_owned(),
            ]
        );
        assert_eq!(
            parse_search_terms(" Sylvester Stallone ; Arnold Schwarzenegger,  , sylvester stallone "),
            vec![
                "sylvester stallone".to_owned(),
                "arnold schwarzenegger".to_owned(),
            ]
        );

        let conn = Connection::open_in_memory().expect("open in-memory db");
        db::configure(&conn).expect("configure");
        db::migrate(&conn).expect("migrate");

        conn.execute_batch(
            "INSERT INTO import_runs (id, source_path, started_at, completed_at, status, track_rows, album_count)
             VALUES (1, 'lib.tsv', '2026-12-03', '2026-12-03', 'completed', 40, 4);
             INSERT INTO albums (
                 id, import_run_id, album, album_artist_display, canonical_genre, genre_normalized,
                 year, release_year, total_tracks, rated_tracks, rating_completeness, total_seconds,
                 loved_tracks, tmoe_seconds, ae_ratio, album_rating, calculated_album_rating,
                 effective_album_rating, album_score
             ) VALUES
             ('alb:rambo', 1, 'First Blood', 'Jerry Goldsmith', 'Action', 'action', 1982, 1982, 10, 10, 1.0, 2400, 4, 900, 0.375, 90, 90, 90, 18.5),
             ('alb:predator', 1, 'Predator', 'Alan Silvestri', 'Action', 'action', 1987, 1987, 10, 10, 1.0, 2200, 6, 1000, 0.45, 95, 95, 95, 22.0),
             ('alb:t2', 1, 'Terminator 2', 'Brad Fiedel', 'Sci-Fi', 'sci-fi', 1991, 1991, 10, 10, 1.0, 2600, 5, 1100, 0.42, 92, 92, 92, 20.5),
             ('alb:diehard', 1, 'Die Hard', 'Michael Kamen', 'Action', 'action', 1988, 1988, 10, 10, 1.0, 2500, 3, 850, 0.34, 88, 88, 88, 17.5);"
        )
        .expect("seed albums");

        let make_actor = |id: i64, name: &str| TmdbCreditPerson {
            tmdb_person_id: id,
            person_name: name.to_owned(),
            profile_path: None,
            role_group: "actor".to_owned(),
            job: "Actor".to_owned(),
            character_name: None,
            billing_order: 0,
            episode_count: None,
        };
        let make_movie = |tmdb_id: i64, title: &str, year: i32, credits: Vec<TmdbCreditPerson>| {
            ExtractedMedia {
                media_type: "movie".to_owned(),
                tmdb_id,
                tmdb_title: title.to_owned(),
                original_title: None,
                release_year: Some(year),
                poster_path: None,
                overview: None,
                based_on_book: false,
                credits,
            }
        };

        save_match(
            &conn,
            "alb:rambo",
            &make_movie(1368, "First Blood", 1982, vec![make_actor(16483, "Sylvester Stallone")]),
            true,
            "high",
            "matched",
            false,
        )
        .unwrap();
        save_match(
            &conn,
            "alb:predator",
            &make_movie(106, "Predator", 1987, vec![make_actor(1100, "Arnold Schwarzenegger")]),
            true,
            "high",
            "matched",
            false,
        )
        .unwrap();
        save_match(
            &conn,
            "alb:t2",
            &make_movie(280, "Terminator 2", 1991, vec![make_actor(1100, "Arnold Schwarzenegger")]),
            true,
            "high",
            "matched",
            false,
        )
        .unwrap();
        save_match(
            &conn,
            "alb:diehard",
            &make_movie(562, "Die Hard", 1988, vec![make_actor(62, "Bruce Willis")]),
            true,
            "high",
            "matched",
            false,
        )
        .unwrap();

        let comparison = query_person_chart(
            &conn,
            &TmdbPersonChartRequest {
                role_group: Some("actor".to_owned()),
                media_type: Some("movie".to_owned()),
                based_on_book_only: None,
                deduplicate_by_title: None,
                search: Some("arnold schwarzenegger,sylvester stallone,bruce willis".to_owned()),
                composer: None,
                genre: None,
                genres: None,
                excluded_genres: None,
                year_from: None,
                year_to: None,
                completeness_min: None,
                completeness_max: None,
                min_albums: Some(1),
                sort_by: Some("albumCount".to_owned()),
                sort_direction: Some("desc".to_owned()),
                limit: None,
            },
        )
        .unwrap();

        assert_eq!(comparison.total_count, 3);
        let names: Vec<&str> = comparison.rows.iter().map(|r| r.person_name.as_str()).collect();
        assert_eq!(
            names,
            vec!["Arnold Schwarzenegger", "Sylvester Stallone", "Bruce Willis"]
        );
        assert_eq!(comparison.rows[0].album_count, 2);

        // Multi-composer filter narrows the same comparison cleanly
        let filtered_composers = query_person_chart(
            &conn,
            &TmdbPersonChartRequest {
                role_group: Some("actor".to_owned()),
                media_type: Some("movie".to_owned()),
                based_on_book_only: None,
                deduplicate_by_title: None,
                search: Some("arnold schwarzenegger, sylvester stallone, bruce willis,".to_owned()),
                composer: Some("Jerry Goldsmith, Michael Kamen".to_owned()),
                genre: None,
                genres: None,
                excluded_genres: None,
                year_from: None,
                year_to: None,
                completeness_min: None,
                completeness_max: None,
                min_albums: Some(1),
                sort_by: Some("name".to_owned()),
                sort_direction: Some("asc".to_owned()),
                limit: None,
            },
        )
        .unwrap();
        let composer_filtered_names: Vec<&str> = filtered_composers
            .rows
            .iter()
            .map(|r| r.person_name.as_str())
            .collect();
        assert_eq!(composer_filtered_names, vec!["Bruce Willis", "Sylvester Stallone"]);

        // Matched Scores tab also matches multiple comma-separated actors and respects role_group
        let albums_by_actors = query_score_albums(
            &conn,
            &TmdbScoreAlbumsRequest {
                tmdb_person_id: None,
                person_name: None,
                role_group: Some("actor".to_owned()),
                media_type: Some("movie".to_owned()),
                based_on_book_only: None,
                deduplicate_by_title: None,
                search: Some("sylvester stallone, bruce willis".to_owned()),
                composer: None,
                genre: None,
                genres: None,
                excluded_genres: None,
                year_from: None,
                year_to: None,
                completeness_min: None,
                completeness_max: None,
                sort_by: Some("title".to_owned()),
                sort_direction: Some("asc".to_owned()),
                limit: None,
            },
        )
        .unwrap();
        let album_ids: Vec<&str> = albums_by_actors.rows.iter().map(|r| r.album_id.as_str()).collect();
        assert_eq!(album_ids, vec!["alb:diehard", "alb:rambo"]);

        let albums_as_directors = query_score_albums(
            &conn,
            &TmdbScoreAlbumsRequest {
                tmdb_person_id: None,
                person_name: None,
                role_group: Some("director".to_owned()),
                media_type: Some("movie".to_owned()),
                based_on_book_only: None,
                deduplicate_by_title: None,
                search: Some("sylvester stallone, bruce willis".to_owned()),
                composer: None,
                genre: None,
                genres: None,
                excluded_genres: None,
                year_from: None,
                year_to: None,
                completeness_min: None,
                completeness_max: None,
                sort_by: None,
                sort_direction: None,
                limit: None,
            },
        )
        .unwrap();
        assert_eq!(albums_as_directors.rows.len(), 0);
    }

    #[test]
    fn deduplicated_score_albums_sort_selected_representatives_before_limit() {
        let conn = Connection::open_in_memory().expect("open in-memory db");
        db::configure(&conn).expect("configure");
        db::migrate(&conn).expect("migrate");

        conn.execute_batch(
            "INSERT INTO import_runs (id, source_path, started_at, completed_at, status, track_rows, album_count)
             VALUES (1, 'lib.tsv', '2026-12-04', '2026-12-04', 'completed', 30, 3);
             INSERT INTO albums (
                 id, import_run_id, album, album_artist_display, canonical_genre, genre_normalized,
                 year, release_year, total_tracks, rated_tracks, rating_completeness, total_seconds,
                 loved_tracks, tmoe_seconds, ae_ratio, album_rating, calculated_album_rating,
                 effective_album_rating, album_score
             ) VALUES
             ('alb:tv-s1', 1, 'Chronicle: Season 1', 'Composer A', 'TV', 'tv', 2024, 2024, 10, 10, 1.0, 2400, 10, 900, 0.375, 98, 98, 98, 15.0),
             ('alb:tv-s2', 1, 'Chronicle: Season 2', 'Composer A', 'TV', 'tv', 2020, 2020, 10, 10, 1.0, 2400, 1, 900, 0.375, 80, 80, 80, 25.0),
             ('alb:movie', 1, 'Solo Feature', 'Composer B', 'Drama', 'drama', 2022, 2022, 10, 10, 1.0, 2400, 5, 900, 0.375, 90, 90, 90, 20.0);"
        )
        .expect("seed albums");

        let tv_show = ExtractedMedia {
            media_type: "tv".to_owned(),
            tmdb_id: 9001,
            tmdb_title: "Chronicle".to_owned(),
            original_title: None,
            release_year: None,
            poster_path: None,
            overview: None,
            based_on_book: false,
            credits: vec![],
        };
        let movie = ExtractedMedia {
            media_type: "movie".to_owned(),
            tmdb_id: 9002,
            tmdb_title: "Solo Feature".to_owned(),
            original_title: None,
            release_year: Some(2022),
            poster_path: None,
            overview: None,
            based_on_book: false,
            credits: vec![],
        };

        save_match(&conn, "alb:tv-s1", &tv_show, true, "high", "matched", false).unwrap();
        save_match(&conn, "alb:tv-s2", &tv_show, true, "high", "matched", false).unwrap();
        save_match(&conn, "alb:movie", &movie, true, "high", "matched", false).unwrap();

        let base_req = |sort_by: &str, sort_direction: &str, limit: Option<i32>| {
            TmdbScoreAlbumsRequest {
                tmdb_person_id: None,
                person_name: None,
                role_group: None,
                media_type: None,
                based_on_book_only: None,
                deduplicate_by_title: Some(true),
                search: None,
                composer: None,
                genre: None,
                genres: None,
                excluded_genres: None,
                year_from: None,
                year_to: None,
                completeness_min: None,
                completeness_max: None,
                sort_by: Some(sort_by.to_owned()),
                sort_direction: Some(sort_direction.to_owned()),
                limit,
            }
        };

        // Highest-scoring TV season (alb:tv-s2, loved_tracks = 1) must not inherit alb:tv-s1's slot.
        // Movie (5 loved tracks) must appear before the TV series (1 loved track).
        let loved_desc = query_score_albums(&conn, &base_req("lovedTracks", "desc", None)).unwrap();
        assert_eq!(loved_desc.total_count, 2);
        let loved_ids: Vec<(&str, i64)> = loved_desc
            .rows
            .iter()
            .map(|r| (r.album_id.as_str(), r.loved_tracks))
            .collect();
        assert_eq!(loved_ids, vec![("alb:movie", 5), ("alb:tv-s2", 1)]);

        // With limit = 1, only the movie (5 loved tracks) should be returned.
        let loved_top_one =
            query_score_albums(&conn, &base_req("lovedTracks", "desc", Some(1))).unwrap();
        assert_eq!(loved_top_one.total_count, 2);
        assert_eq!(loved_top_one.rows.len(), 1);
        assert_eq!(loved_top_one.rows[0].album_id, "alb:movie");
        assert_eq!(loved_top_one.rows[0].loved_tracks, 5);

        // Other sort modes must also sort the chosen representatives, not the replaced season.
        let rating_desc = query_score_albums(&conn, &base_req("rating", "desc", None)).unwrap();
        assert_eq!(
            rating_desc.rows.iter().map(|r| r.album_id.as_str()).collect::<Vec<_>>(),
            vec!["alb:movie", "alb:tv-s2"]
        );

        let score_asc = query_score_albums(&conn, &base_req("albumScore", "asc", None)).unwrap();
        assert_eq!(
            score_asc.rows.iter().map(|r| r.album_id.as_str()).collect::<Vec<_>>(),
            vec!["alb:movie", "alb:tv-s2"]
        );

        let year_desc = query_score_albums(&conn, &base_req("year", "desc", None)).unwrap();
        assert_eq!(
            year_desc.rows.iter().map(|r| r.album_id.as_str()).collect::<Vec<_>>(),
            vec!["alb:movie", "alb:tv-s2"]
        );
    }

    #[test]
    #[ignore = "Explicit live test using the developer's ignored .env TMDB credentials"]
    fn live_tmdb_lookup_first_blood() {
        let creds = load_credentials()
            .expect("load creds")
            .expect("TMDB credentials must be in .env");
        let album = EligibleAlbumRow {
            album_id: "test:1".to_owned(),
            album: "First Blood (Original Motion Picture Soundtrack)".to_owned(),
            album_artist_display: Some("Jerry Goldsmith".to_owned()),
            canonical_genre: Some("Action".to_owned()),
            genre_normalized: Some("action".to_owned()),
            year: Some(1982),
        };
        let (media, composer_matched, confidence, _note) = match_album_against_tmdb(&creds, &album)
            .expect("tmdb call")
            .expect("should match First Blood");
        assert_eq!(media.tmdb_title, "First Blood");
        assert_eq!(media.release_year, Some(1982));
        assert!(composer_matched);
        assert_eq!(confidence, "high");
        assert!(media.based_on_book);
        assert!(media
            .credits
            .iter()
            .any(|c| c.role_group == "actor" && c.person_name == "Sylvester Stallone"));
    }
}
