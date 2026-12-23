import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, '..');

const SEMVER_RE =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?(?:\+([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?$/;

const CARGO_FILES = [
  'crates/flexjson-core/Cargo.toml',
  'packages/core-wasm/Cargo.toml',
  'packages/desktop/src-tauri/Cargo.toml',
];

const JSON_FILES = [
  'packages/desktop/src-tauri/tauri.conf.json',
  'packages/web/package.json',
];

function parseArgs(argv) {
  const opts = {
    mode: '',
    custom: '',
    current: '',
    dryRun: false,
    githubOutput: false,
  };

  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === '--mode') {
      opts.mode = argv[++i] ?? '';
    } else if (arg === '--custom') {
      opts.custom = argv[++i] ?? '';
    } else if (arg === '--current') {
      opts.current = argv[++i] ?? '';
    } else if (arg === '--dry-run') {
      opts.dryRun = true;
    } else if (arg === '--github-output') {
      opts.githubOutput = true;
    } else {
      throw new Error(`Unknown argument: ${arg}`);
    }
  }
  return opts;
}

function stripLeadingV(raw) {
  return raw.trim().replace(/^[vV]/, '');
}

function parseSemver(raw) {
  const cleaned = stripLeadingV(raw);
  const match = SEMVER_RE.exec(cleaned);
  if (!match) {
    throw new Error(
      `Invalid semver version "${raw}". Expected MAJOR.MINOR.PATCH (with optional -prerelease / +build), e.g. 2.1.1 or v2.2.0-beta.1.`
    );
  }
  return {
    version: cleaned,
    major: Number(match[1]),
    minor: Number(match[2]),
    patch: Number(match[3]),
    prerelease: match[4] ?? '',
    build: match[5] ?? '',
  };
}

function computeNextVersion(currentRaw, mode, customRaw) {
  const current = parseSemver(currentRaw);

  switch (mode) {
    case 'patch':
      return parseSemver(`${current.major}.${current.minor}.${current.patch + 1}`);
    case 'minor':
      return parseSemver(`${current.major}.${current.minor + 1}.0`);
    case 'major':
      return parseSemver(`${current.major + 1}.0.0`);
    case 'custom': {
      if (!customRaw || !customRaw.trim()) {
        throw new Error('custom_tag is required when mode is "custom".');
      }
      return parseSemver(customRaw);
    }
    default:
      throw new Error(
        `Invalid mode "${mode}". Expected one of: patch, minor, major, custom.`
      );
  }
}

function updateCargoVersion(content, nextVersion, relPath) {
  const packageSectionRe = /(\[package\][\s\S]*?)(?=\r?\n\[|$)/;
  const sectionMatch = packageSectionRe.exec(content);
  if (!sectionMatch) {
    throw new Error(`Could not find [package] section in ${relPath}`);
  }

  const section = sectionMatch[1];
  const versionLineRe = /^version\s*=\s*"[^"]*"/m;
  if (!versionLineRe.test(section)) {
    throw new Error(`Could not find version field under [package] in ${relPath}`);
  }

  const updatedSection = section.replace(versionLineRe, `version = "${nextVersion}"`);
  return (
    content.slice(0, sectionMatch.index) +
    updatedSection +
    content.slice(sectionMatch.index + section.length)
  );
}

function updateJsonVersion(content, nextVersion, relPath) {
  const versionRe = /^(\s*"version"\s*:\s*)"[^"]*"/m;
  if (!versionRe.test(content)) {
    throw new Error(`Could not find "version" field in ${relPath}`);
  }
  return content.replace(versionRe, `$1"${nextVersion}"`);
}

function updateAppTsxVersion(content, nextVersion, relPath) {
  const badgeRe = /(\bV)(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?/;
  if (!badgeRe.test(content)) {
    throw new Error(`Could not find version badge (V<semver>) in ${relPath}`);
  }
  return content.replace(badgeRe, `$1${nextVersion}`);
}

function updateReadmeVersion(content, nextVersion, relPath) {
  const headingRe = /^(# FlexJSON Parser v)[^\s]+/m;
  if (!headingRe.test(content)) {
    throw new Error(`Could not find "# FlexJSON Parser v<version>" heading in ${relPath}`);
  }
  return content.replace(headingRe, `$1${nextVersion}`);
}

function readTauriVersion() {
  const tauriConfPath = path.join(repoRoot, 'packages/desktop/src-tauri/tauri.conf.json');
  const parsed = JSON.parse(readFileSync(tauriConfPath, 'utf8'));
  return parsed.version;
}

function main() {
  const opts = parseArgs(process.argv.slice(2));
  const currentRaw = opts.current || readTauriVersion();
  const current = parseSemver(currentRaw);
  const next = computeNextVersion(current.version, opts.mode, opts.custom);
  const tag = `v${next.version}`;
  const isPrerelease = next.prerelease.length > 0;

  const updates = [
    ...CARGO_FILES.map((relPath) => ({
      relPath,
      transform: (c) => updateCargoVersion(c, next.version, relPath),
    })),
    ...JSON_FILES.map((relPath) => ({
      relPath,
      transform: (c) => updateJsonVersion(c, next.version, relPath),
    })),
    {
      relPath: 'packages/web/src/App.tsx',
      transform: (c) => updateAppTsxVersion(c, next.version, 'packages/web/src/App.tsx'),
    },
    {
      relPath: 'README.md',
      transform: (c) => updateReadmeVersion(c, next.version, 'README.md'),
    },
  ];

  const changedFiles = [];
  for (const { relPath, transform } of updates) {
    const absPath = path.join(repoRoot, relPath);
    const original = readFileSync(absPath, 'utf8');
    const updated = transform(original);
    if (updated !== original) {
      changedFiles.push(relPath);
      if (!opts.dryRun) {
        writeFileSync(absPath, updated, 'utf8');
      }
    }
  }

  const result = {
    current: current.version,
    version: next.version,
    tag,
    is_prerelease: isPrerelease,
    changed: changedFiles.length > 0,
    changed_files: changedFiles,
    dry_run: opts.dryRun,
  };

  if (opts.githubOutput) {
    const outPath = process.env.GITHUB_OUTPUT;
    if (!outPath) {
      throw new Error('--github-output requires GITHUB_OUTPUT environment variable to be set.');
    }
    const lines = [
      `current=${result.current}`,
      `version=${result.version}`,
      `tag=${result.tag}`,
      `is_prerelease=${result.is_prerelease}`,
      `changed=${result.changed}`,
    ];
    appendFileSync(outPath, `${lines.join('\n')}\n`, 'utf8');
  }

  console.log(JSON.stringify(result, null, 2));
}

main();
