// `npm run dev`: starts the Rust server (localhost:3000) and the Astro dev site
// (localhost:4321) together in one terminal. Ctrl+C stops both, and if either one
// stops on its own (e.g. a Rust compile error), the other is stopped too, so a
// stray server is never left holding port 3000.
// `tauri android dev` uses `npm run dev:web` (Astro only) instead; see tauri.conf.json.
import { spawn } from 'node:child_process';

const children = [
  spawn('cargo', ['run', '-p', 'server'], { cwd: '..', stdio: 'inherit' }), // the repo root
  spawn('npx', ['astro', 'dev', ...process.argv.slice(2)], { stdio: 'inherit' }),
];

let stopping = false;
function stopAll(code = 0) {
  if (stopping) return;
  stopping = true;
  for (const child of children) if (child.exitCode === null) child.kill('SIGINT');
  process.exitCode = code;
}

for (const child of children) child.on('exit', (code) => stopAll(code ?? 0));
process.on('SIGINT', () => stopAll());
process.on('SIGTERM', () => stopAll());
