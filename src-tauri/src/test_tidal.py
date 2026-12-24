"""Offline regression tests for the Tidal helper. Run with: npm run test:tidal"""
import contextlib
import io
import shutil
import socket
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
import subprocess

try:
    import tidal
except ModuleNotFoundError as error:
    if error.name not in ("requests", "mutagen", "tidalapi"):
        raise
    raise unittest.SkipTest(f"{error.name} is not installed. Run Tools/setup-tidal.ps1.")


def track(codec="MP4A", quality="HIGH", encrypted=False):
    manifest = SimpleNamespace(is_encrypted=encrypted, get_codecs=lambda: codec,
                               get_urls=lambda: ["https://test.tidal.com/example"])
    stream = SimpleNamespace(audio_quality=quality, get_stream_manifest=lambda: manifest)
    return SimpleNamespace(duration=3, get_stream=lambda: stream)


class Quality(unittest.TestCase):
    def test_rejects_ineligible_sources_before_fetching(self):
        for item, output, allow in [(track(), "flac", True), (track(), "mp3_320", False),
                                    (track(encrypted=True), "mp3_320", True),
                                    (track(quality="LOW"), "mp3_128", True)]:
            with self.assertRaises(tidal.Failure):
                tidal.save_audio(item, None, output, allow)

    def test_flac_is_preferred(self):
        self.assertEqual(tidal.source_format(track("FLAC", "HI_RES_LOSSLESS"))[1], "flac")

    @unittest.skipUnless(shutil.which("ffmpeg"), "FFmpeg is not installed")
    def test_aac_to_mp3(self):
        with tempfile.TemporaryDirectory() as folder, patch.object(tidal.requests, "Session") as client:
            source = Path(folder) / "tone.m4a"
            subprocess.run(["ffmpeg", "-v", "error", "-f", "lavfi", "-i", "sine=duration=3",
                            "-c:a", "aac", str(source)], check=True)
            response = client.return_value.__enter__.return_value.get.return_value.__enter__.return_value
            response.status_code = 200
            response.iter_content.return_value = [source.read_bytes()]
            for rate in (128, 320):
                output = Path(folder) / f"{rate}.mp3.part"
                self.assertEqual(tidal.save_audio(track(), output, f"mp3_{rate}", True), "aac")
                self.assertEqual(round(tidal.File(output).info.bitrate / 1000), rate)


def http_error(status):
    return tidal.requests.HTTPError(response=SimpleNamespace(status_code=status))


class Retries(unittest.TestCase):
    def attempt(self, outcomes):
        """Run save_track over the given outcomes; return its result, the calls and the waits."""
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "01 Song.mp3.part"

            def save(_track, target, *_):
                # save_audio refuses to overwrite, so nothing may be left from the last attempt.
                self.assertEqual(list(Path(folder).iterdir()), [])
                target.write_bytes(b"partial")
                target.with_suffix(".source").write_bytes(b"partial")
                outcome = outcomes.pop(0)
                if isinstance(outcome, Exception):
                    raise outcome
                return outcome

            with patch.object(tidal, "save_audio", side_effect=save) as saved, \
                    patch.object(tidal.time, "sleep") as sleep, \
                    contextlib.redirect_stdout(io.StringIO()):
                try:
                    result = tidal.save_track(None, path, "mp3_320")
                except Exception as error:
                    result = error
            return result, saved.call_count, [call.args[0] for call in sleep.call_args_list]

    def test_passing_failures_are_tried_again(self):
        for error in (tidal.requests.ConnectionError(), tidal.requests.ReadTimeout(), http_error(503),
                      tidal.Interrupted("short"), tidal.tidalapi.exceptions.TooManyRequests()):
            self.assertEqual(self.attempt([error, "flac"]), ("flac", 2, [2]))

    def test_gives_up_after_three_attempts(self):
        last = tidal.requests.ConnectionError()
        errors = [tidal.requests.ConnectionError(), tidal.requests.ConnectionError(), last]
        self.assertEqual(self.attempt(errors), (last, 3, [2, 6]))

    def test_lasting_failures_are_not_tried_again(self):
        for error in (tidal.Failure("Encrypted"), http_error(401), OSError("disk full"),
                      tidal.tidalapi.exceptions.StreamNotAvailable(),
                      tidal.tidalapi.exceptions.TooManyRequests(retry_after=3600)):
            self.assertEqual(self.attempt([error]), (error, 1, []))

    def test_waits_as_long_as_tidal_asks(self):
        busy = tidal.tidalapi.exceptions.TooManyRequests(retry_after=30)
        self.assertEqual(self.attempt([busy, "flac"]), ("flac", 2, [30]))


class Timeouts(unittest.TestCase):
    def test_a_silent_server_times_out(self):
        with socket.create_server(("127.0.0.1", 0)) as server, \
                patch.object(tidal, "API_TIMEOUT", (1, 0.2)):
            url = f"http://127.0.0.1:{server.getsockname()[1]}/"
            with self.assertRaises(tidal.requests.Timeout):
                tidal.session.request_session.get(url)


if __name__ == "__main__":
    unittest.main()
