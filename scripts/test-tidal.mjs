// Runs the Tidal helper's offline tests with the Python that Tools/setup-tidal.ps1 prepares,
// or the system Python. The tests skip themselves when tidalapi is not installed.
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const venvPython = join(process.env.LOCALAPPDATA ?? "", "MusicTidal", "venv", "Scripts", "python.exe");
const result = spawnSync(
  existsSync(venvPython) ? venvPython : "python",
  ["-B", "-m", "unittest", "discover", "-s", "src-tauri/src", "-p", "test_tidal.py", "-v"],
  { cwd: fileURLToPath(new URL("..", import.meta.url)), stdio: "inherit" },
);
if (result.error) console.error(`Could not run Python: ${result.error.message}`);
process.exit(result.status ?? 1);
