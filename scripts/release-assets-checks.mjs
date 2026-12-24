import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { prepareAssets } from './prepare-release-assets.mjs';
import { mergeAssets } from './merge-release-assets.mjs';
import { extractReleaseNotes } from './extract-release-notes.mjs';

test('extracts only the requested release with LF or CRLF line endings', () => {
  const changelog = '# Changelog\n\n## [1.2.3] - 2026-09-27\n\n### Fixed\n- Intake fix.\n\n## [1.2.2] - 2026-09-26\n\n- Older change.\n';
  for (const source of [changelog, changelog.replaceAll('\n', '\r\n')]) {
    assert.equal(extractReleaseNotes(source, '1.2.3'), 'Release date: 2026-09-27\n\n### Fixed\n- Intake fix.\n');
  }
});

test('rejects missing, malformed, and empty release sections before packaging', () => {
  assert.throws(() => extractReleaseNotes('## 1.2.3 - 2026-09-27\n\n- Fix.', '1.2.3'), /does not contain/);
  assert.throws(() => extractReleaseNotes('## [1.2.2] - 2026-09-27\n\n- Fix.', '1.2.3'), /does not contain/);
  assert.throws(() => extractReleaseNotes('## [1.2.3] - 2026-09-27\n\n## 1.2.2 - 2026-09-26\n\n- Older fix.', '1.2.3'), /is empty/);
});

function fixture(t) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'release-assets-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const identity = { version: '1.2.3', tag: 'v1.2.3', repository: 'owner/app' };
  const bundleRoot = path.join(root, 'bundle-windows');
  fs.mkdirSync(bundleRoot);
  const archive = 'Test App_1.2.3_x64-setup.exe';
  fs.writeFileSync(path.join(bundleRoot, archive), 'fixture artifact');
  fs.writeFileSync(path.join(bundleRoot, `${archive}.sig`), 'signed-windows\n');
  fs.writeFileSync(path.join(bundleRoot, 'Test App_1.2.3_x64_en-US.msi'), 'fixture msi');
  prepareAssets({ ...identity, platform: 'windows', bundleRoot, outputDir: path.join(root, 'inputs', 'windows'), notes: 'Release notes' });
  return { ...identity, inputDir: path.join(root, 'inputs'), outputDir: path.join(root, 'output') };
}

test('assembles Windows release assets into one manifest without macOS artifacts', t => {
  const args = fixture(t);
  const result = mergeAssets(args);
  assert.equal(Object.keys(result.platforms).length, 2);
  assert.match(result.platforms['windows-x86_64'].url, /setup\.exe$/);
  assert.equal(result.platforms['windows-x86_64'].signature, 'signed-windows');
  assert.equal(result.platforms['windows-x86_64-nsis'].url, result.platforms['windows-x86_64'].url);
  assert.equal(result.platforms['windows-x86_64-nsis'].signature, 'signed-windows');
  const files = fs.readdirSync(args.outputDir);
  assert.ok(files.some(file => file.endsWith('.exe')));
  assert.ok(files.some(file => file.endsWith('.exe.sig')));
  assert.ok(files.some(file => file.endsWith('.msi')));
  assert.ok(files.includes('latest.json'));
});

test('rejects a missing required Windows updater target', t => {
  const args = fixture(t);
  const file = path.join(args.inputDir, 'windows', 'manifest-windows.json');
  const manifest = JSON.parse(fs.readFileSync(file));
  delete manifest.platforms['windows-x86_64-nsis'];
  fs.writeFileSync(file, JSON.stringify(manifest));
  assert.throws(() => mergeAssets(args), /Required updater platform missing/);
});

test('rejects mixed versions and signatures that do not match uploaded artifacts', t => {
  const args = fixture(t);
  const file = path.join(args.inputDir, 'windows', 'manifest-windows.json');
  const manifest = JSON.parse(fs.readFileSync(file));
  manifest.version = '1.2.2';
  fs.writeFileSync(file, JSON.stringify(manifest));
  assert.throws(() => mergeAssets(args), /versions or notes differ/);
  fs.rmSync(args.outputDir, { recursive: true });
  manifest.version = args.version;
  manifest.platforms['windows-x86_64'].signature = 'wrong';
  fs.writeFileSync(file, JSON.stringify(manifest));
  assert.throws(() => mergeAssets(args), /signature is missing or mismatched/);
});

test('rejects updater URLs outside the intended release', t => {
  const args = fixture(t);
  const file = path.join(args.inputDir, 'windows', 'manifest-windows.json');
  const manifest = JSON.parse(fs.readFileSync(file));
  manifest.platforms['windows-x86_64'].url = 'https://other.example/update';
  fs.writeFileSync(file, JSON.stringify(manifest));
  assert.throws(() => mergeAssets(args), /does not belong to this release/);
});

test('normalizes Windows CRLF notes and rejects non-string notes', t => {
  const args = fixture(t);
  const file = path.join(args.inputDir, 'windows', 'manifest-windows.json');
  const manifest = JSON.parse(fs.readFileSync(file));
  manifest.notes = 'Release notes\r\nSecond line';
  fs.writeFileSync(file, JSON.stringify(manifest));
  assert.equal(mergeAssets(args).notes, 'Release notes\nSecond line');
  fs.rmSync(args.outputDir, { recursive: true });
  manifest.notes = null;
  fs.writeFileSync(file, JSON.stringify(manifest));
  assert.throws(() => mergeAssets(args), /Release notes must be text/);
});
