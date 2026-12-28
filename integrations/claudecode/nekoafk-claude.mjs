/**
 * NekoAFK Bridge for Anthropic Claude Code
 * Supports real native Claude Code hooks via `--hook` (reads hook JSON from stdin
 * and emits sanitized activity events only — never prompts, source, or tool output).
 */
import { AgentBridge, classifyTool, isMainModule, resolveToolLabel, runStandaloneStub } from '../shared/bridge-core.mjs';
import { createHash } from 'node:crypto';
import path from 'node:path';

export class ClaudeCodeBridge extends AgentBridge {
  constructor(opts = {}) {
    super({ adapter: 'claudecode', session: 'claude-session', defaultRequest: 'tool-permission', ...opts });
  }
}

export function mapClaudeHookEvent(payload = {}) {
  const hook = String(payload.hook_event_name || '');
  const session = String(payload.session_id || 'claude-session').slice(0, 256);
  const workspace = typeof payload.cwd === 'string' && payload.cwd.trim() ? path.resolve(payload.cwd) : process.cwd();
  const source = `claude-${createHash('sha256').update(`${workspace}|${session}`).digest('hex').slice(0, 16)}`;
  const tool = typeof payload.tool_name === 'string' ? payload.tool_name.slice(0, 80) : '';
  const operation = typeof payload.tool_use_id === 'string' && payload.tool_use_id ? payload.tool_use_id.slice(0, 128) : undefined;
  const args = payload.tool_input && typeof payload.tool_input === 'object' ? payload.tool_input : {};

  switch (hook) {
    case 'SessionStart':
      return { workspace, session, source, kind: 'connected', fields: {} };
    case 'SessionEnd':
      return { workspace, session, source, kind: 'closed', fields: {} };
    case 'UserPromptSubmit':
      return { workspace, session, source, kind: 'planning', fields: {} };
    case 'PreToolUse': {
      const kind = classifyTool(tool, args);
      const label = resolveToolLabel(tool);
      const fields = { tool };
      if (operation) {
        fields.operation = operation;
        fields.tool_details = { [operation]: { label, started_at: Date.now() } };
      }
      return { workspace, session, source, kind, fields };
    }
    case 'PostToolUse': {
      const rawExit = payload.tool_response?.exitCode ?? payload.tool_response?.exit_code ?? payload.exit_code;
      const exitCode = Number.isInteger(rawExit) ? rawExit : null;
      const testing = classifyTool(tool, args) === 'testing';
      const failed = exitCode !== null && exitCode !== 0;
      const fields = { tool, exit_code: exitCode, testing };
      if (operation) fields.operation = operation;
      return { workspace, session, source, kind: failed ? 'failure' : 'tool_finished', fields };
    }
    case 'PostToolUseFailure': {
      const rawExit = payload.tool_response?.exitCode ?? payload.tool_response?.exit_code ?? payload.exit_code;
      const exitCode = Number.isInteger(rawExit) ? rawExit : null;
      const testing = classifyTool(tool, args) === 'testing';
      const fields = { tool, exit_code: exitCode, testing };
      if (operation) fields.operation = operation;
      return { workspace, session, source, kind: 'failure', fields };
    }
    case 'PermissionRequest':
      return { workspace, session, source, kind: 'permission', fields: { request: String(payload.notification_type || operation || 'tool-permission').slice(0, 256) } };
    case 'Notification': {
      const kind = String(payload.notification_type || '').includes('permission') ? 'permission' : 'idle';
      return { workspace, session, source, kind, fields: kind === 'permission' ? { request: 'claude-permission' } : {} };
    }
    case 'Stop':
      return { workspace, session, source, kind: 'claimed', fields: {} };
    case 'SubagentStop':
      return { workspace, session, source, kind: 'active', fields: {} };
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
  if (process.argv.includes('--hook')) {
    const raw = await readStdin();
    try {
      const payload = JSON.parse(raw);
      const mapped = mapClaudeHookEvent(payload);
      if (mapped) {
        const bridge = new ClaudeCodeBridge({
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
    runStandaloneStub(ClaudeCodeBridge, 'Claude Code');
  }
}
