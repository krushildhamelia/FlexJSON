import { execFileSync, spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import path from 'node:path';

function findVcvars64() {
  const pf86 = process.env['ProgramFiles(x86)'] || 'C:\\Program Files (x86)';
  const pf = process.env['ProgramFiles'] || 'C:\\Program Files';

  const vswhere = path.join(pf86, 'Microsoft Visual Studio', 'Installer', 'vswhere.exe');
  if (existsSync(vswhere)) {
    try {
      const installPath = execFileSync(
        vswhere,
        [
          '-latest',
          '-products',
          '*',
          '-requires',
          'Microsoft.VisualStudio.Component.VC.Tools.x86.x64',
          '-property',
          'installationPath',
        ],
        { encoding: 'utf8' }
      ).trim();
      if (installPath) {
        const candidate = path.join(installPath, 'VC', 'Auxiliary', 'Build', 'vcvars64.bat');
        if (existsSync(candidate)) return candidate;
      }
    } catch {
      // Fallback to well-known paths below
    }
  }

  const versions = ['18', '2022', '2019'];
  const editions = ['BuildTools', 'Community', 'Professional', 'Enterprise'];
  for (const base of [pf86, pf]) {
    for (const ver of versions) {
      for (const ed of editions) {
        const candidate = path.join(
          base,
          'Microsoft Visual Studio',
          ver,
          ed,
          'VC',
          'Auxiliary',
          'Build',
          'vcvars64.bat'
        );
        if (existsSync(candidate)) return candidate;
      }
    }
  }
  return null;
}

function getBuildEnv() {
  const env = { ...process.env };
  if (process.platform !== 'win32' || env.LIB) {
    return env;
  }

  const vcvars = findVcvars64();
  if (!vcvars) {
    return env;
  }

  try {
    const out = execFileSync(
      'cmd.exe',
      ['/d', '/s', '/c', `"call "${vcvars}" >nul && set"`],
      { encoding: 'utf8', maxBuffer: 1024 * 1024, windowsVerbatimArguments: true }
    );
    for (const line of out.split(/\r?\n/)) {
      const idx = line.indexOf('=');
      if (idx > 0) {
        const key = line.slice(0, idx);
        const val = line.slice(idx + 1);
        env[key] = val;
      }
    }
  } catch (err) {
    console.warn('Warning: failed to load vcvars64.bat environment:', err);
  }
  return env;
}

const args = process.argv.slice(2);
const env = getBuildEnv();
const isWin = process.platform === 'win32';
const child = spawn(
  isWin ? 'cmd.exe' : 'pnpm',
  isWin ? ['/d', '/s', '/c', `pnpm --filter desktop tauri ${args.join(' ')}`] : ['--filter', 'desktop', 'tauri', ...args],
  { stdio: 'inherit', env }
);

child.on('exit', (code) => {
  process.exit(code ?? 1);
});
