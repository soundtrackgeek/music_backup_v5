use anyhow::{bail, Context, Result};
use chrono::Utc;
use keyring::Entry;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const KEYRING_SERVICE: &str = "com.local.musiclibrary.deemix";
const KEYRING_USER: &str = "arl";
const DEEZER_GATEWAY_URL: &str = "https://www.deezer.com/ajax/gw-light.php";
const DEEZER_ALBUM_SEARCH_URL: &str = "https://api.deezer.com/search/album";
const MAX_SEARCH_LENGTH: usize = 300;

// ---------------------------------------------------------------------------
// Deezer's public (unauthenticated) API
// ---------------------------------------------------------------------------
//
// Album search and album metadata come from api.deezer.com without logging in. Deezer closes
// unauthenticated access to that API in January 2027. Once it answers like a closed API, every
// Deemix search and download fails fast with one clear message for an hour (then it is tried
// again), instead of each Wish List row waiting on retries and showing a bare HTTP status.

/// Shown wherever Deemix needs Deezer's public API after it has closed.
pub const PUBLIC_API_UNAVAILABLE: &str = "Deezer's public API is unavailable (Deezer closes it in January 2027), so Deemix can't search or download. Soulseek and Usenet still work.";
/// The short form for one Wish List album row.
pub const PUBLIC_API_UNAVAILABLE_SHORT: &str = "Deezer search unavailable";

const CLOSED_RECHECK_SECONDS: i64 = 60 * 60;
const STATUS_CACHE: Duration = Duration::from_secs(10 * 60);

/// Unix time Deezer's public API last answered like a closed API; 0 when it worked.
static PUBLIC_API_CLOSED_AT: AtomicI64 = AtomicI64::new(0);
static STATUS: Mutex<Option<(Instant, DeemixPublicApiStatus)>> = Mutex::new(None);

#[derive(Debug, Clone, Serialize, PartialEq, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeemixPublicApiStatus {
    /// False once Deezer's public API answers like a closed API.
    pub available: bool,
    pub message: Option<String>,
    pub checked_at: String,
}

pub(crate) fn public_api_closed() -> bool {
    let closed_at = PUBLIC_API_CLOSED_AT.load(Ordering::Relaxed);
    closed_at > 0 && Utc::now().timestamp() - closed_at < CLOSED_RECHECK_SECONDS
}

fn mark_public_api_closed() -> anyhow::Error {
    PUBLIC_API_CLOSED_AT.store(Utc::now().timestamp(), Ordering::Relaxed);
    if let Ok(mut status) = STATUS.lock() {
        *status = None;
    }
    anyhow::anyhow!(PUBLIC_API_UNAVAILABLE)
}

/// HTTP statuses that mean the endpoint is gone or refuses anonymous callers, not a passing fault.
fn is_closure_status(status: u16) -> bool {
    matches!(status, 401 | 403 | 404 | 410 | 451)
}

/// Deezer's own errors for "log in first" (OAuthException, permission 200, token 300).
/// Quota (4), busy (700) and not found (800) are ordinary failures.
fn is_closure_error(error: Option<&Value>) -> bool {
    let Some(error) = error.filter(|value| value.is_object()) else {
        return false;
    };
    let code = error.get("code").and_then(Value::as_u64);
    let kind = error.get("type").and_then(Value::as_str).unwrap_or_default();
    matches!(code, Some(200 | 300)) || kind.eq_ignore_ascii_case("OAuthException")
}

/// One unauthenticated api.deezer.com GET. `operation` names it in errors ("album search").
pub(crate) fn public_api_get(
    url: &str,
    query: &[(&str, &str)],
    operation: &str,
    timeout: Option<Duration>,
) -> Result<Value> {
    if public_api_closed() {
        bail!(PUBLIC_API_UNAVAILABLE);
    }
    let mut request = crate::http::get(url).set("Accept", "application/json");
    if let Some(timeout) = timeout {
        request = request.timeout(timeout);
    }
    for (name, value) in query {
        request = request.query(name, value);
    }
    let response = match request.call() {
        Ok(response) => response,
        Err(ureq::Error::Status(status, _)) if is_closure_status(status) => {
            return Err(mark_public_api_closed())
        }
        Err(ureq::Error::Status(status, _)) => {
            bail!("Deezer rejected the {operation} request ({status}).")
        }
        Err(ureq::Error::Transport(_)) => bail!("Could not reach Deezer for the {operation}."),
    };
    // A closed API that answers with a web page instead of JSON is closed all the same.
    let Ok(payload) = response.into_json::<Value>() else {
        return Err(mark_public_api_closed());
    };
    if is_closure_error(payload.get("error")) {
        return Err(mark_public_api_closed());
    }
    PUBLIC_API_CLOSED_AT.store(0, Ordering::Relaxed);
    Ok(payload)
}

/// Whether Deemix can use Deezer's public API, checked with one small search at most every
/// ten minutes. Being offline is not "closed": searches then report their own error.
pub fn public_api_status() -> DeemixPublicApiStatus {
    if let Some((at, status)) = STATUS.lock().ok().and_then(|s| s.clone()) {
        // Reuse a recent answer unless a search has since found the API closed (or open again).
        if at.elapsed() < STATUS_CACHE && status.available == !public_api_closed() {
            return status;
        }
    }
    if !public_api_closed() {
        let _ = public_api_get(
            DEEZER_ALBUM_SEARCH_URL,
            &[("q", "daft punk discovery"), ("limit", "1")],
            "availability check",
            Some(Duration::from_secs(15)),
        );
    }
    let available = !public_api_closed();
    let status = DeemixPublicApiStatus {
        available,
        message: (!available).then(|| PUBLIC_API_UNAVAILABLE.to_string()),
        checked_at: Utc::now().to_rfc3339(),
    };
    if let Ok(mut slot) = STATUS.lock() {
        *slot = Some((Instant::now(), status.clone()));
    }
    status
}

#[derive(Debug, Clone, Serialize, PartialEq, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeemixCredentialStatus {
    pub configured: bool,
    #[specta(type = crate::wire_enums::DeemixCredentialSource)]
    pub source: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeemixConnectionTest {
    pub account_name: String,
    pub user_id: String,
    pub country: Option<String>,
    pub can_stream_hq: bool,
    pub can_stream_lossless: bool,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeemixAlbumSearchRequest {
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, Serialize, PartialEq, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeemixAlbumMatch {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub year: Option<i32>,
    pub track_count: Option<u32>,
    pub record_type: Option<String>,
    pub explicit: bool,
    pub deezer_url: String,
    pub match_score: u8,
    #[specta(type = crate::wire_enums::DeemixAlbumMatchMatchLevel)]
    pub match_level: String,
    pub downloaded_at: Option<String>,
    pub downloaded_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeemixAlbumSearchResponse {
    pub query: String,
    pub total: usize,
    pub matches: Vec<DeemixAlbumMatch>,
    pub searched_at: String,
}

fn credential_entry() -> Result<Entry> {
    Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .context("Could not open Windows Credential Manager for Deemix")
}

fn stored_arl() -> Result<Option<Zeroizing<String>>> {
    match credential_entry()?.get_password() {
        Ok(value) if !value.trim().is_empty() => Ok(Some(Zeroizing::new(value))),
        Ok(_) | Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => {
            Err(error).context("Could not read the Deemix ARL from Windows Credential Manager")
        }
    }
}

fn require_stored_arl() -> Result<Zeroizing<String>> {
    stored_arl()?.context("No Deemix ARL is configured. Add it in Settings > Providers.")
}

pub(crate) fn stored_arl_for_download() -> Result<Zeroizing<String>> {
    require_stored_arl()
}

fn normalize_arl(value: String) -> Result<Zeroizing<String>> {
    let source = Zeroizing::new(value);
    let normalized = Zeroizing::new(
        source
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect::<String>(),
    );
    if !(32..=512).contains(&normalized.len())
        || !normalized
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        bail!("Enter a valid Deezer ARL cookie value.")
    }
    Ok(normalized)
}

fn response_json(response: ureq::Response, context: &str) -> Result<Value> {
    response
        .into_json::<Value>()
        .with_context(|| format!("{context} returned an unreadable response"))
}

fn gateway_profile_with_arl(arl: &str) -> Result<DeemixConnectionTest> {
    let cookie = Zeroizing::new(format!("arl={arl}"));
    // Keep account cookies out of the shared public-provider connection pool.
    let response = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(30))
        .timeout_connect(Duration::from_secs(10))
        .redirects(0)
        .user_agent(crate::http::BROWSER_USER_AGENT)
        .build()
        .post(DEEZER_GATEWAY_URL)
        .query("api_version", "1.0")
        .query("api_token", "null")
        .query("input", "3")
        .query("method", "deezer.getUserData")
        .set("Accept", "application/json")
        .set("Content-Type", "application/json")
        .set("Cookie", cookie.as_str())
        .send_json(json!({}))
        .map_err(|error| match error {
            ureq::Error::Status(status, _) => {
                anyhow::anyhow!("Deezer rejected the ARL validation request ({status}).")
            }
            ureq::Error::Transport(_) => {
                anyhow::anyhow!("Could not reach Deezer to validate the ARL.")
            }
        })?;
    let payload = response_json(response, "Deezer ARL validation")?;
    profile_from_gateway(&payload)
}

fn profile_from_gateway(payload: &Value) -> Result<DeemixConnectionTest> {
    if has_gateway_error(payload.get("error")) {
        bail!("Deezer rejected the ARL validation request.")
    }
    let user = payload
        .pointer("/results/USER")
        .context("Deezer did not return an account for this ARL.")?;
    let user_id = scalar_string(user.get("USER_ID")).unwrap_or_default();
    if user_id.is_empty() || user_id == "0" {
        bail!("The Deezer ARL is invalid or expired.")
    }
    let account_name = user
        .get("BLOG_NAME")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Deezer account")
        .chars()
        .take(200)
        .collect::<String>();
    let options = user.get("OPTIONS").unwrap_or(&Value::Null);
    let can_stream_hq =
        flexible_bool(options.get("web_hq")) || flexible_bool(options.get("mobile_hq"));
    let can_stream_lossless =
        flexible_bool(options.get("web_lossless")) || flexible_bool(options.get("mobile_lossless"));
    let country = options
        .get("license_country")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| value.len() == 2 && value.chars().all(|c| c.is_ascii_alphabetic()))
        .map(|value| value.to_ascii_uppercase());
    let quality = if can_stream_lossless {
        "Lossless streaming is available."
    } else if can_stream_hq {
        "High-quality streaming is available."
    } else {
        "The account connected, but high-quality streaming was not reported."
    };
    Ok(DeemixConnectionTest {
        account_name,
        user_id,
        country,
        can_stream_hq,
        can_stream_lossless,
        message: format!("Connected to Deezer. {quality}"),
    })
}

fn has_gateway_error(error: Option<&Value>) -> bool {
    match error {
        None | Some(Value::Null) => false,
        Some(Value::Array(values)) => !values.is_empty(),
        Some(Value::Object(values)) => !values.is_empty(),
        Some(Value::String(value)) => !value.trim().is_empty(),
        Some(_) => true,
    }
}

fn scalar_string(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(value) => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

fn flexible_bool(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(value)) => *value,
        Some(Value::Number(value)) => value.as_i64().is_some_and(|value| value != 0),
        Some(Value::String(value)) => matches!(value.as_str(), "1" | "true" | "TRUE"),
        _ => false,
    }
}

fn match_score(
    requested_title: &str,
    requested_artist: &str,
    requested_year: Option<i32>,
    title: &str,
    artist: &str,
    year: Option<i32>,
) -> (u8, String) {
    let requested_title = crate::identity::loose_key(requested_title);
    let requested_artist = crate::identity::loose_key(requested_artist);
    let title = crate::identity::loose_key(title);
    let artist = crate::identity::loose_key(artist);
    let title_exact = !requested_title.is_empty() && requested_title == title;
    let artist_exact = !requested_artist.is_empty() && requested_artist == artist;
    let mut score = 0u8;
    if title_exact {
        score = score.saturating_add(55);
    } else if !requested_title.is_empty()
        && !title.is_empty()
        && (title.contains(&requested_title) || requested_title.contains(&title))
    {
        score = score.saturating_add(30);
    }
    if artist_exact {
        score = score.saturating_add(30);
    } else if !requested_artist.is_empty()
        && !artist.is_empty()
        && (artist.contains(&requested_artist) || requested_artist.contains(&artist))
    {
        score = score.saturating_add(15);
    }
    if requested_year.is_some() && requested_year == year {
        score = score.saturating_add(15);
    }
    let level =
        if title_exact && artist_exact && requested_year.is_none_or(|value| year == Some(value)) {
            "exact"
        } else if title_exact && artist_exact {
            "likely"
        } else {
            "possible"
        };
    (score.min(100), level.to_string())
}

fn album_year(value: Option<&Value>) -> Option<i32> {
    let year = value?.as_str()?.get(0..4)?.parse::<i32>().ok()?;
    (1000..=3000).contains(&year).then_some(year)
}

fn parse_album_matches(
    payload: &Value,
    request: &DeemixAlbumSearchRequest,
    limit: usize,
) -> Result<(usize, Vec<DeemixAlbumMatch>)> {
    if has_gateway_error(payload.get("error")) {
        bail!("Deezer rejected the album search request.")
    }
    let data = payload
        .get("data")
        .and_then(Value::as_array)
        .context("Deezer returned an unreadable album search response")?;
    let total = payload
        .get("total")
        .and_then(Value::as_u64)
        .map(|value| value as usize)
        .unwrap_or(data.len());
    let mut matches = data
        .iter()
        .filter_map(|album| {
            let id = scalar_string(album.get("id"))?;
            if id.is_empty() || !id.chars().all(|character| character.is_ascii_digit()) {
                return None;
            }
            let title = album.get("title")?.as_str()?.trim().to_string();
            let artist = album.pointer("/artist/name")?.as_str()?.trim().to_string();
            if title.is_empty() || artist.is_empty() {
                return None;
            }
            let year = album_year(album.get("release_date"));
            let (match_score, match_level) = match_score(
                &request.title,
                &request.artist,
                request.year,
                &title,
                &artist,
                year,
            );
            Some(DeemixAlbumMatch {
                deezer_url: format!("https://www.deezer.com/album/{id}"),
                id,
                title,
                artist,
                year,
                track_count: album
                    .get("nb_tracks")
                    .and_then(Value::as_u64)
                    .and_then(|value| u32::try_from(value).ok()),
                record_type: album
                    .get("record_type")
                    .and_then(Value::as_str)
                    .map(|value| value.chars().take(80).collect()),
                explicit: flexible_bool(album.get("explicit_lyrics")),
                match_score,
                match_level,
                downloaded_at: None,
                downloaded_path: None,
            })
        })
        .collect::<Vec<_>>();
    matches.sort_by(|left, right| {
        right
            .match_score
            .cmp(&left.match_score)
            .then_with(|| left.title.cmp(&right.title))
            .then_with(|| left.id.cmp(&right.id))
    });
    matches.truncate(limit);
    Ok((total, matches))
}

fn validate_search_request(request: &mut DeemixAlbumSearchRequest) -> Result<usize> {
    request.title = request
        .title
        .trim()
        .chars()
        .take(MAX_SEARCH_LENGTH)
        .collect();
    request.artist = request
        .artist
        .trim()
        .chars()
        .take(MAX_SEARCH_LENGTH)
        .collect();
    if request.title.is_empty() || request.artist.is_empty() {
        bail!("A Deemix album search needs both an artist and album title.")
    }
    if let Some(year) = request.year {
        if !(1000..=3000).contains(&year) {
            bail!("The Deemix search year is outside the supported range.")
        }
    }
    Ok(request.limit.unwrap_or(8).clamp(1, 25))
}

pub fn credential_status() -> Result<DeemixCredentialStatus> {
    let configured = stored_arl()?.is_some();
    Ok(DeemixCredentialStatus {
        configured,
        source: if configured {
            "windowsCredentialManager".to_string()
        } else {
            "none".to_string()
        },
    })
}

pub fn save_arl(arl: String) -> Result<DeemixConnectionTest> {
    let arl = normalize_arl(arl)?;
    let profile = gateway_profile_with_arl(&arl)?;
    credential_entry()?
        .set_password(&arl)
        .context("Could not save the Deemix ARL in Windows Credential Manager")?;
    Ok(profile)
}

pub fn delete_arl() -> Result<DeemixCredentialStatus> {
    match credential_entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => credential_status(),
        Err(error) => {
            Err(error).context("Could not remove the Deemix ARL from Windows Credential Manager")
        }
    }
}

pub fn test_connection() -> Result<DeemixConnectionTest> {
    let arl = require_stored_arl()?;
    gateway_profile_with_arl(&arl)
}

pub(crate) fn validate_search_connection() -> Result<()> {
    let arl = require_stored_arl()?;
    gateway_profile_with_arl(&arl)?;
    Ok(())
}

pub(crate) fn search_albums_after_validation(
    mut request: DeemixAlbumSearchRequest,
) -> Result<DeemixAlbumSearchResponse> {
    let limit = validate_search_request(&mut request)?;
    let query = format!("{} {}", request.artist, request.title);
    let limit_text = limit.to_string();
    let payload = public_api_get(
        DEEZER_ALBUM_SEARCH_URL,
        &[("q", query.as_str()), ("index", "0"), ("limit", limit_text.as_str())],
        "album search",
        None,
    )?;
    let (total, matches) = parse_album_matches(&payload, &request, limit)?;
    Ok(DeemixAlbumSearchResponse {
        query,
        total,
        matches,
        searched_at: Utc::now().to_rfc3339(),
    })
}

pub fn search_albums(request: DeemixAlbumSearchRequest) -> Result<DeemixAlbumSearchResponse> {
    // Say so plainly before the account check: the account is fine, Deezer's API is not.
    if public_api_closed() {
        bail!(PUBLIC_API_UNAVAILABLE);
    }
    validate_search_connection()?;
    search_albums_after_validation(request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_api_answers_are_told_apart_from_passing_faults() {
        for status in [401, 403, 404, 410, 451] {
            assert!(is_closure_status(status), "{status}");
        }
        for status in [400, 429, 500, 502, 503] {
            assert!(!is_closure_status(status), "{status}");
        }
        assert!(is_closure_error(Some(&json!({ "type": "OAuthException", "message": "An active access token must be used", "code": 200 }))));
        assert!(is_closure_error(Some(&json!({ "type": "OAuthException", "code": 300 }))));
        assert!(is_closure_error(Some(&json!({ "type": "Exception", "code": 200 }))));
        assert!(!is_closure_error(Some(&json!({ "type": "Exception", "message": "Quota limit exceeded", "code": 4 }))));
        assert!(!is_closure_error(Some(&json!({ "type": "DataException", "message": "no data", "code": 800 }))));
        assert!(!is_closure_error(Some(&json!([]))));
        assert!(!is_closure_error(None));
    }

    #[test]
    fn a_closed_api_is_remembered_and_then_retried() {
        let error = mark_public_api_closed();
        assert_eq!(error.to_string(), PUBLIC_API_UNAVAILABLE);
        assert!(public_api_closed());
        // Searches fail fast with the same message, without a request.
        let failed = public_api_get(DEEZER_ALBUM_SEARCH_URL, &[("q", "x")], "album search", None)
            .expect_err("closed");
        assert_eq!(failed.to_string(), PUBLIC_API_UNAVAILABLE);
        // After an hour it is tried again.
        PUBLIC_API_CLOSED_AT.store(Utc::now().timestamp() - CLOSED_RECHECK_SECONDS - 1, Ordering::Relaxed);
        assert!(!public_api_closed());
        PUBLIC_API_CLOSED_AT.store(0, Ordering::Relaxed);
    }

    #[test]
    fn normalizes_and_validates_arl_values() {
        let arl = normalize_arl(format!("  {}\n", "aB".repeat(40))).expect("valid ARL");
        assert_eq!(arl.as_str(), "aB".repeat(40));
        assert!(normalize_arl("not-a-cookie".to_string()).is_err());
        assert!(normalize_arl("ab12".to_string()).is_err());
    }

    #[test]
    fn parses_connected_account_without_exposing_credentials() {
        let payload = json!({
            "error": [],
            "results": {
                "USER": {
                    "USER_ID": 12345,
                    "BLOG_NAME": "Paid account",
                    "OPTIONS": {
                        "web_hq": true,
                        "web_lossless": 1,
                        "license_country": "no"
                    }
                }
            }
        });
        let profile = profile_from_gateway(&payload).expect("profile");
        assert_eq!(profile.account_name, "Paid account");
        assert_eq!(profile.user_id, "12345");
        assert_eq!(profile.country.as_deref(), Some("NO"));
        assert!(profile.can_stream_hq);
        assert!(profile.can_stream_lossless);
    }

    #[test]
    fn rejects_an_expired_account_session() {
        let payload = json!({
            "error": [],
            "results": { "USER": { "USER_ID": 0 } }
        });
        assert!(profile_from_gateway(&payload).is_err());
    }

    #[test]
    fn ranks_exact_album_matches_first() {
        let request = DeemixAlbumSearchRequest {
            title: "Meantime".to_string(),
            artist: "Helmet".to_string(),
            year: Some(1992),
            limit: Some(8),
        };
        let payload = json!({
            "error": {},
            "total": 2,
            "data": [
                {
                    "id": 11,
                    "title": "Meantime (Live)",
                    "release_date": "2020-01-01",
                    "nb_tracks": 10,
                    "record_type": "album",
                    "artist": { "name": "Helmet" }
                },
                {
                    "id": 22,
                    "title": "Meantime",
                    "release_date": "1992-06-23",
                    "nb_tracks": 10,
                    "record_type": "album",
                    "explicit_lyrics": true,
                    "artist": { "name": "Helmet" }
                }
            ]
        });
        let (total, matches) = parse_album_matches(&payload, &request, 8).expect("matches");
        assert_eq!(total, 2);
        assert_eq!(matches[0].id, "22");
        assert_eq!(matches[0].match_level, "exact");
        assert_eq!(matches[0].match_score, 100);
        assert!(matches[0].explicit);
        assert_eq!(matches[0].deezer_url, "https://www.deezer.com/album/22");
    }
}
