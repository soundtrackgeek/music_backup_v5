"""Private JSON-lines worker. Only the parent holds persistent credentials."""
import json
import logging
import os
import shutil
import subprocess
import sys
import time
import webbrowser
from pathlib import Path
from urllib.parse import urlsplit

import requests
from requests.adapters import HTTPAdapter
from mutagen import File
import tidalapi

logging.disable(logging.CRITICAL)
sys.stdin.reconfigure(encoding="utf-8")
sys.stdout.reconfigure(encoding="utf-8")
# (connect, read) seconds. The read limit applies to each wait for data, not to a whole download.
API_TIMEOUT = (15, 30)
MEDIA_TIMEOUT = (15, 60)
TRACK_ATTEMPTS = 3
RETRY_WAITS = (2, 6)
MAX_RETRY_WAIT = 60


class TimeoutAdapter(HTTPAdapter):
    """tidalapi sends its requests without a timeout, so a stalled one would wait forever."""

    def send(self, request, stream=False, timeout=None, **kwargs):
        return super().send(request, stream=stream, timeout=timeout or API_TIMEOUT, **kwargs)


session = tidalapi.Session()
session.request_session.mount("https://", TimeoutAdapter())
session.request_session.mount("http://", TimeoutAdapter())
session.audio_quality = tidalapi.Quality.hi_res_lossless
tracks = {}


class Failure(Exception):
    pass


class Interrupted(Failure):
    """A failure that a fresh attempt may get past."""


def still_working():
    """Tell the parent, which stops a silent worker, that a long operation is progressing."""
    print(json.dumps(dict(working=True)), flush=True)


def retry_wait(error, attempt):
    """Seconds to wait before another attempt, or None when trying again cannot help."""
    if isinstance(error, tidalapi.exceptions.TooManyRequests):
        wait = max(error.retry_after, RETRY_WAITS[attempt])
        return wait if wait <= MAX_RETRY_WAIT else None
    if isinstance(error, requests.HTTPError) and error.response is not None:
        if error.response.status_code < 500 and error.response.status_code != 408:
            return None
    if isinstance(error, (Interrupted, requests.RequestException)):
        return RETRY_WAITS[attempt]
    return None


def save_track(track, path, quality, allow_aac=False):
    """Save one track, starting over with a new stream address after a passing failure."""
    for attempt in range(TRACK_ATTEMPTS):
        still_working()
        try:
            return save_audio(track, path, quality, allow_aac)
        except Exception as error:
            wait = retry_wait(error, attempt) if attempt + 1 < TRACK_ATTEMPTS else None
            if wait is None:
                raise
        path.unlink(missing_ok=True)
        path.with_suffix(".source").unlink(missing_ok=True)
        time.sleep(wait)


def card(album):
    return dict(id=str(album.id), title=album.name, artist=dict(name=album.artist.name),
                release_date=str(album.available_release_date or "")[:10],
                record_type=str(album.type or "").lower(), nb_tracks=album.num_tracks,
                explicit_lyrics=album.explicit,
                cover=album.image(640) if album.cover else "")


def album_data(album):
    items = []
    while len(items) < album.num_tracks <= 500:
        batch = album.tracks(limit=100, offset=len(items))
        if not batch:
            break
        items.extend(batch)
    if not items or len(items) != album.num_tracks or len({(t.volume_num,t.track_num) for t in items}) != len(items):
        raise Failure("Tidal returned an incomplete track list.")
    rows = []
    for track in items:
        tracks[str(track.id)] = track
        rows.append(dict(id=str(track.id), title=track.name,
                         artists=[a.name for a in track.artists], track_number=track.track_num,
                         disc_number=track.volume_num or 1, duration_seconds=track.duration,
                         isrc=track.isrc, explicit=bool(track.explicit),
                         copyright=getattr(track, "copyright", None), composers=[], involved_people=[]))
    return dict(id="t-" + str(album.id), title=album.name, artist=album.artist.name,
                album_artists=[a.name for a in album.artists], year=album.year,
                release_date=card(album)["release_date"] or None, genres=[],
                label=getattr(album, "record_label", None), upc=album.upc,
                copyright=album.copyright, cover_url=album.image(1280) if album.cover else None,
                disc_total=max(t["disc_number"] for t in rows), tracks=rows)


def source_format(track):
    stream = track.get_stream()
    manifest = stream.get_stream_manifest()
    if manifest.is_encrypted:
        raise Failure("Encrypted Tidal audio is unsupported.")
    codec = manifest.get_codecs().upper().split(".")[0]
    if stream.audio_quality in ("LOSSLESS", "HI_RES_LOSSLESS") and codec == "FLAC":
        return manifest, "flac"
    if stream.audio_quality == "HIGH" and codec in ("MP4A", "AAC"):
        return manifest, "aac"
    raise Failure(f"Unsupported Tidal format {stream.audio_quality} / {codec}.")


def save_audio(track, path, quality, allow_aac=False):
    manifest, source_kind = source_format(track)
    if source_kind == "aac":
        if quality not in ("mp3_128", "mp3_320"):
            raise Failure("Tidal supplied AAC. FLAC requires a lossless source.")
        if not allow_aac:
            raise Failure("Tidal supplied AAC. Enable AAC fallback in Settings to convert it to MP3.")
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        raise Failure("Install FFmpeg and restart the app to process Tidal audio.")
    source = path.with_suffix(".source")
    last_report = time.monotonic()
    with requests.Session() as media, source.open("xb") as output:
        for url in manifest.get_urls():
            parsed = urlsplit(url)
            if parsed.scheme != "https" or not (parsed.hostname or "").endswith((".tidal.com", ".tidalhifi.com")):
                raise Failure("Unexpected Tidal media host.")
            with media.get(url, timeout=MEDIA_TIMEOUT, stream=True, allow_redirects=False) as response:
                if response.status_code != 200:
                    raise Interrupted("Tidal could not deliver the selected track.")
                for block in response.iter_content(262144):
                    output.write(block)
                    if time.monotonic() - last_report >= 5:
                        still_working()
                        last_report = time.monotonic()
    still_working()
    codec = (["-c:a", "flac", "-f", "flac"] if quality == "flac" else
             ["-c:a", "libmp3lame", "-b:a", quality.split("_")[1] + "k", "-f", "mp3"])
    with source.open("rb") as file:
        header = file.read(4)
        container = "flac" if header == b"fLaC" else "mov"
        if source_kind == "aac" and header.startswith((b"ID3", bytes([255]))):
            container = "aac"
    result = subprocess.run([ffmpeg, "-nostdin", "-n", "-v", "error", "-xerror",
                             "-protocol_whitelist", "file", "-f", container,
                             "-i", str(source), "-map", "0:a:0", "-map_metadata", "-1", *codec, str(path)],
                            capture_output=True, timeout=600, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
    source.unlink()
    if result.returncode or not path.stat().st_size:
        raise Interrupted("FFmpeg could not process the Tidal audio.")
    audio = File(path)
    if audio is None or not audio.info or abs(audio.info.length - track.duration) > 2:
        raise Interrupted("The downloaded audio length did not match the Tidal track.")
    return source_kind


def run(req):
    op = req["op"]
    if op == "login":
        info, pending = session.login_oauth()
        url = info.verification_uri_complete
        if not url.startswith("https://"):
            url = "https://" + url
        if urlsplit(url).hostname != "link.tidal.com" or not webbrowser.open(url):
            raise Failure("Could not open Tidal sign-in in your browser.")
        pending.result(timeout=min(info.expires_in + 5, 600))
    elif op == "connect":
        if not session.load_oauth_session(**json.loads(req["session"])):
            raise Failure("Sign in to Tidal again in Settings.")
    elif op == "search":
        albums = session.search(req["query"], models=[tidalapi.Album], limit=req["limit"])["albums"]
        return {"data": [card(a) for a in albums]}
    elif op == "album":
        return album_data(session.album(req["id"]))
    elif op == "track":
        return save_track(tracks[req["id"]], Path(req["path"]), req["quality"], req.get("allowAac", False))
    else:
        raise Failure("Unknown Tidal operation.")
    return dict(user=str(session.user.id), country=session.country_code)


if __name__ == "__main__":
    for line in sys.stdin:
        try:
            data = run(json.loads(line))
            credentials = dict(token_type=session.token_type, access_token=session.access_token,
                               refresh_token=session.refresh_token)
            print(json.dumps(dict(data=data, session=json.dumps(credentials))), flush=True)
        except Exception as error:
            message = str(error) if isinstance(error, Failure) else "Tidal request failed. Check your connection and sign in again if necessary."
            timed_out = isinstance(error, requests.Timeout)
            if timed_out:
                message = "Tidal did not respond in time. Try again later."
            print(json.dumps(dict(error=message, timedOut=timed_out)), flush=True)
            os._exit(1)
