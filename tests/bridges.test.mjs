import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, readdir, readFile, rm } from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { AntigravityBridge, LineBuffer } from '../integrations/antigravity/nekoafk-antigravity.mjs';
import { mapClaudeHookEvent } from '../integrations/claudecode/nekoafk-claude.mjs';

test('LineBuffer reassembles split JSONL chunks cleanly', () => {
  const buf = new LineBuffer();
  assert.deepEqual(buf.push('{"type":"PLANNER_'), []);
  assert.deepEqual(buf.push('RESPONSE"}\n{"type":"USER_INPUT"}\r\n{"half":'), [
    '{"type":"PLANNER_RESPONSE"}',
    '{"type":"USER_INPUT"}'
  ]);
  assert.deepEqual(buf.push('true}\n'), ['{"half":true}']);
});

test('Antigravity bridge pairs tool start/end IDs, preserves null exit, and ignores USER_INPUT as writing', async () => {
  const dir = await mkdtemp(path.join(os.tmpdir(), 'neko-ag-'));
  process.env.NEKOAFK_DATA_DIR = dir;
  const bridge = new AntigravityBridge({ workspace: dir, heartbeat: false });
  try {
    await bridge.processTranscriptEntry({
      type: 'PLANNER_RESPONSE',
      tool_calls: [{ name: 'run_command', args: { CommandLine: 'npm test --secret=TOPSECRET' } }]
    });
    assert.equal(bridge.pendingOps.length, 1);
    const startedId = bridge.pendingOps[0].id;

    // Unknown exit must remain null (never fabricated 0).
    await bridge.processTranscriptEntry({
      type: 'GENERIC',
      content: 'Command finished without exit marker TOPSECRET'
    });
    assert.equal(bridge.pendingOps.length, 0);

    // Second op closed with explicit nonzero exit code.
    await bridge.processTranscriptEntry({
      type: 'PLANNER_RESPONSE',
      tool_calls: [{ name: 'run_command', args: { CommandLine: 'cargo test' } }]
    });
    const secondId = bridge.pendingOps[0].id;
    await bridge.processTranscriptEntry({
      type: 'GENERIC',
      content: 'Command exited with code 101'
    });

    // USER_INPUT must not emit writing.
    await bridge.processTranscriptEntry({
      type: 'USER_INPUT',
      content: 'TOPSECRET user prompt'
    });
    await bridge.close();

    const queue = path.join(dir, 'bridge', 'queue');
    const raw = await Promise.all((await readdir(queue)).sort().map(f => readFile(path.join(queue, f), 'utf8')));
    assert.ok(raw.every(s => !s.includes('TOPSECRET')));
    const events = raw.map(JSON.parse);

    const unknownEnd = events.find(e => e.operation === startedId && e.kind === 'tool_finished');
    assert.ok(unknownEnd);
    assert.equal(unknownEnd.exit_code, null);
    assert.equal(unknownEnd.testing, true);

    const failedEnd = events.find(e => e.operation === secondId && e.kind === 'failure');
    assert.ok(failedEnd);
    assert.equal(failedEnd.exit_code, 101);
    assert.equal(events.filter(e => e.kind === 'writing').length, 0);
  } finally {
    await bridge.close();
    delete process.env.NEKOAFK_DATA_DIR;
    await rm(dir, { recursive: true, force: true });
  }
});

test('Claude Code hook mapper emits sanitized events without leaking prompts or commands', () => {
  const pre = mapClaudeHookEvent({
    hook_event_name: 'PreToolUse',
    session_id: 'sess-42',
    cwd: process.cwd(),
    tool_name: 'Bash',
    tool_use_id: 'toolu_123',
    tool_input: { command: 'pytest --api-key=SECRET_TOKEN' }
  });
  assert.equal(pre.kind, 'testing');
  assert.equal(pre.fields.operation, 'toolu_123');
  assert.equal(pre.fields.tool_details.toolu_123.label, 'Shell');
  assert.ok(!JSON.stringify(pre).includes('SECRET_TOKEN'));

  const postUnknown = mapClaudeHookEvent({
    hook_event_name: 'PostToolUse',
    session_id: 'sess-42',
    cwd: process.cwd(),
    tool_name: 'Bash',
    tool_use_id: 'toolu_123',
    tool_input: { command: 'pytest' },
    tool_response: { stdout: 'all passed SECRET_TOKEN' }
  });
  assert.equal(postUnknown.kind, 'tool_finished');
  assert.equal(postUnknown.fields.exit_code, null);
  assert.equal(postUnknown.fields.testing, true);
  assert.ok(!JSON.stringify(postUnknown).includes('SECRET_TOKEN'));

  const postFail = mapClaudeHookEvent({
    hook_event_name: 'PostToolUseFailure',
    session_id: 'sess-42',
    cwd: process.cwd(),
    tool_name: 'Bash',
    tool_use_id: 'toolu_124',
    tool_response: { exitCode: 2 }
  });
  assert.equal(postFail.kind, 'failure');
  assert.equal(postFail.fields.exit_code, 2);

  const perm = mapClaudeHookEvent({
    hook_event_name: 'PermissionRequest',
    session_id: 'sess-42',
    cwd: process.cwd(),
    notification_type: 'permission_prompt'
  });
  assert.equal(perm.kind, 'permission');

  const stop = mapClaudeHookEvent({
    hook_event_name: 'Stop',
    session_id: 'sess-42',
    cwd: process.cwd()
  });
  assert.equal(stop.kind, 'claimed');
});
