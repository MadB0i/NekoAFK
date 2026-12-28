/**
 * Live Interactive Demonstration of Antigravity connecting to NekoAFK
 * Run this while NekoAFK is open to watch Nova/Neko/Kuro animate in real-time!
 */
import { AntigravityBridge, resolveWorkspace } from './nekoafk-antigravity.mjs';

const sleep = ms => new Promise(r => setTimeout(r, ms));

async function main() {
  const workspace = resolveWorkspace(process.argv[2]);
  console.log('----------------------------------------------------');
  console.log('NekoAFK Live Antigravity Experience Demo');
  console.log(`Workspace: ${workspace}`);
  console.log('Watch your desktop companion (Nova / Neko / Kuro)!');
  console.log('----------------------------------------------------\n');

  const bridge = new AntigravityBridge({ workspace, session: 'antigravity-live-demo' });
  await sleep(1500);

  console.log('[1/7] Connected -> Waiting / Idle');
  await bridge.reportIdle();
  await sleep(3000);

  console.log('[2/7] Thinking & Planning...');
  await bridge.reportThinking();
  await sleep(3500);

  console.log('[3/7] Editing Code...');
  const edit = await bridge.reportToolStart('edit_file', { path: 'src/main.ts' });
  await sleep(4500);
  await bridge.reportToolEnd('edit_file', edit.operation, 0);
  await sleep(1500);

  console.log('[4/7] Running Tests...');
  const test = await bridge.reportToolStart('run_command', { CommandLine: 'cargo test' });
  await sleep(4500);
  await bridge.reportToolEnd('run_command', test.operation, 0, true);
  await sleep(1500);

  console.log('[5/7] Asking User Permission...');
  await bridge.reportPermissionNeeded('permission-demo-1');
  await sleep(4000);

  console.log('[6/7] Permission Granted -> Writing...');
  await bridge.reportPermissionResolved('permission-demo-1');
  await bridge.reportWriting();
  await sleep(2500);

  console.log('[7/7] Claimed Task Completion (unverified until local check passes)');
  await bridge.reportClaimed();
  await sleep(3000);

  console.log('Demo cycle completed! Disconnecting in 4 seconds...');
  await sleep(4000);
  await bridge.close();
  console.log('Bridge disconnected.');
}

main().catch(console.error);
