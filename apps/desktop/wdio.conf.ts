// Desktop end-to-end tests against the real app. `pnpm test:desktop` builds it with the `e2e` feature first.
import { join, resolve } from 'node:path';

const target = process.env.CARGO_TARGET_DIR ?? resolve(import.meta.dirname, '../../target');
const binary = join(
  target,
  'debug',
  process.platform === 'win32' ? 'isupply-mail-desktop.exe' : 'isupply-mail-desktop',
);

export const config: WebdriverIO.Config = {
  runner: 'local',
  specs: ['./e2e/desktop/**/*.e2e.ts'],
  maxInstances: 1,
  services: [['@wdio/tauri-service', { driverProvider: 'embedded', appBinaryPath: binary }]],
  capabilities: [{ browserName: 'tauri' }],
  framework: 'mocha',
  reporters: ['spec'],
  logLevel: 'warn',
  mochaOpts: { timeout: 60_000 },
};
