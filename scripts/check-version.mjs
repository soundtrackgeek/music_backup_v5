import { extractReleaseNotes } from "./extract-release-notes.mjs";
import { readFileSync } from "node:fs";

const packageJson = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8"));
const packageLock = JSON.parse(readFileSync(new URL("../package-lock.json", import.meta.url), "utf8"));
const tauriConfig = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
const cargoToml = readFileSync(new URL("../src-tauri/Cargo.toml", import.meta.url), "utf8");
const cargoLock = readFileSync(new URL("../src-tauri/Cargo.lock", import.meta.url), "utf8");
const cargoVersion = cargoToml.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
const cargoLockVersion = cargoLock.match(/\[\[package\]\]\r?\nname = "music-library"\r?\nversion = "([^"]+)"/)?.[1];
const versions = new Map([
  ["package.json", packageJson.version],
  ["package-lock.json", packageLock.version],
  ["package-lock.json workspace", packageLock.packages?.[""]?.version],
  ["src-tauri/tauri.conf.json", tauriConfig.version],
  ["src-tauri/Cargo.toml", cargoVersion],
  ["src-tauri/Cargo.lock", cargoLockVersion],
]);
const unique = new Set(versions.values());

if (unique.size !== 1 || unique.has(undefined)) {
  console.error("Music Library version mismatch:");
  for (const [file, version] of versions) console.error(`- ${file}: ${version ?? "missing"}`);
  process.exit(1);
}

const version = packageJson.version;
if (process.env.GITHUB_REF_TYPE === "tag" && process.env.GITHUB_REF_NAME !== `v${version}`) {
  console.error(`Release tag ${process.env.GITHUB_REF_NAME} does not match Music Library ${version}.`);
  process.exit(1);
}

// The README and changelog are written by hand, so they are the easiest to forget.
const readRootFile = (name) => readFileSync(new URL(`../${name}`, import.meta.url), "utf8");
const documented = new Map([
  ["README.md (Current version line)", readRootFile("README.md").match(/^Current version: \*\*([^*]+)\*\*/m)?.[1]],
  ["CHANGELOG.md (latest release)", readRootFile("CHANGELOG.md").match(/^## \[(\d[^\]]*)\]/m)?.[1]],
]);
const outdated = [...documented].filter(([, found]) => found !== version);
if (outdated.length > 0) {
  console.error(`Documentation does not match version ${version}:`);
  for (const [file, found] of outdated) console.error(`- ${file}: ${found ?? "missing"}`);
  process.exit(1);
}

extractReleaseNotes(readFileSync(new URL("../CHANGELOG.md", import.meta.url), "utf8"), version);

console.log(`Music Library versions aligned at ${version}.`);
