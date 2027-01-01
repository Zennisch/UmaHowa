#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";

const rawArg = process.argv[2];
if (!rawArg) {
  console.error("Usage: pnpm bump <version>  (e.g. pnpm bump 0.2.0 or pnpm bump v0.2.0)");
  process.exit(1);
}

const version = rawArg.trim().replace(/^[vV]/, "");
if (!/^\d+\.\d+\.\d+$/.test(version)) {
  console.error(`Invalid SemVer '${rawArg}'. Expected X.Y.Z (e.g. 0.2.0).`);
  process.exit(1);
}

const root = process.cwd();

function replaceInFile(relPath, regex, replacement) {
  const fullPath = path.join(root, relPath);
  const content = fs.readFileSync(fullPath, "utf8");
  if (!regex.test(content)) {
    throw new Error(`Could not find version field in ${relPath}`);
  }
  const updated = content.replace(regex, replacement);
  fs.writeFileSync(fullPath, updated, "utf8");
  console.log(`Updated ${relPath} -> ${version}`);
}

// 1. package.json
replaceInFile(
  "package.json",
  /("version"\s*:\s*")[^"]+(")/,
  `$1${version}$2`,
);

// 2. src-tauri/tauri.conf.json
replaceInFile(
  "src-tauri/tauri.conf.json",
  /("version"\s*:\s*")[^"]+(")/,
  `$1${version}$2`,
);

// 3. src-tauri/Cargo.toml (only the [package] version line)
replaceInFile(
  "src-tauri/Cargo.toml",
  /(^version\s*=\s*")[^"]+(")/m,
  `$1${version}$2`,
);

// 4. Sync src-tauri/Cargo.lock for the uma-howa package entry
replaceInFile(
  "src-tauri/Cargo.lock",
  /(name\s*=\s*"uma-howa"\r?\nversion\s*=\s*")[^"]+(")/,
  `$1${version}$2`,
);

console.log(`
All manifests bumped to v${version}. Next steps:
  git add package.json src-tauri/tauri.conf.json src-tauri/Cargo.toml src-tauri/Cargo.lock
  git commit -m "chore(release): bump version to v${version}"
  git tag v${version}
  git push origin master --tags
`);
