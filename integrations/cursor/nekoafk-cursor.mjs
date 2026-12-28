/**
 * NekoAFK Bridge for Cursor AI IDE
 * Supports real Cursor lifecycle hooks via `--hook` (reads JSON from stdin
 * and emits sanitized activity events only — never prompts, source, or file paths).
 */
import { AgentBridge, classifyCommand, isMainModule, runStandaloneStub } from '../shared/bridge-core.mjs';
import { createHash } from 'node:crypto';
import path from 'node:path';

export class CursorBridge extends AgentBridge {
  constructor(opts = {}) {
    super({ adapter: 'cursor', session: 'cursor-session', defaultRequest: 'cursor-approval', ...opts });
  }
}

export function mapCursorHookEvent(payload = {}, hookFlag = '') {
  const hook = String(payload.hook_event_name || hookFlag || '');
  const roots = Array.isArray(payload.workspace_roots) ? payload.workspace_roots : [];
  const rawWs = typeof payload.cwd === 'string' && payload.cwd.trim()
    ? payload.cwd
    : (typeof roots[0] === 'string' && roots[0].trim() ? roots[0] : process.cwd());
  const workspace = path.resolve(rawWs);
  const session = String(payload.conversation_id || payload.generation_id || payload.session_id || 'cursor-session').slice(0, 256);
  const source = `cursor-${createHash('sha256').update(`${workspace}|${session}`).digest('hex').slice(0, 16)}`;

  switch (hook) {
    case 'afterFileEdit':
    case 'afterTabFileEdit':
      return { workspace, session, source, kind: 'editing', fields: { tool: 'edit_file' } };
    case 'beforeShellExecution': {
      const cmd = typeof payload.command === 'string' ? payload.command : '';
      const kind = classifyCommand(cmd);
      return { workspace, session, source, kind, fields: { tool: 'shell' } };
    }
    case 'afterShellExecution': {
      const rawExit = payload.exit_code ?? payload.exitCode;
      const exitCode = Number.isInteger(rawExit) ? rawExit : null;
      const cmd = typeof payload.command === 'string' ? payload.command : '';
      const testing = classifyCommand(cmd) === 'testing';
      const failed = exitCode !== null && exitCode !== 0;
      return { workspace, session, source, kind: failed ? 'failure' : 'tool_finished', fields: { tool: 'shell', exit_code: exitCode, testing } };
    }
    case 'beforeSubmitPrompt':
      return { workspace, session, source, kind: 'planning', fields: {} };
    case 'stop': {
      const status = String(payload.status || '');
      if (status === 'aborted') return { workspace, session, source, kind: 'interrupted', fields: {} };
      if (status === 'error') return { workspace, session, source, kind: 'failure', fields: {} };
      return { workspace, session, source, kind: 'claimed', fields: {} };
    }
    default:
      return null;
  }
}

async function readStdin() {
  const chunks = [];
  let total = 0;
  for await (const chunk of process.stdin) {
    total += chunk.length;
    if (total > 1024 * 1024) break;
    chunks.push(chunk);
  }
  return Buffer.concat(chunks).toString('utf8');
}

if (isMainModule(import.meta.url)) {
  const hookIdx = process.argv.indexOf('--hook');
  if (hookIdx !== -1) {
    const hookFlag = process.argv[hookIdx + 1] || '';
    const raw = await readStdin();
    try {
      const payload = JSON.parse(raw);
      const mapped = mapCursorHookEvent(payload, hookFlag);
      if (mapped) {
        const bridge = new CursorBridge({
          workspace: mapped.workspace,
          session: mapped.session,
          source: mapped.source,
          heartbeat: false
        });
        await bridge.send(mapped.kind, mapped.session, mapped.fields);
        await bridge.chain;
      }
    } catch {}
    process.exit(0);
  } else {
    runStandaloneStub(CursorBridge, 'Cursor');
  }
}
