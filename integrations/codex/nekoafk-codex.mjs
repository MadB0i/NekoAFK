/**
 * NekoAFK Bridge for OpenAI Codex CLI
 * Supports modern Codex `hooks.json` via `--hook` (JSON piped to stdin) and
 * legacy `config.toml` `notify` via `--notify <json>` (sanitized, zero prompts/messages leaked).
 */
import { AgentBridge, classifyTool, isMainModule, resolveToolLabel, runStandaloneStub } from '../shared/bridge-core.mjs';
import { createHash } from 'node:crypto';
import path from 'node:path';

export class CodexBridge extends AgentBridge {
  constructor(opts = {}) {
    super({ adapter: 'codex', session: 'codex-session', defaultRequest: 'codex-approval', ...opts });
  }
}

export function mapCodexHookEvent(payload = {}) {
  const hook = String(payload.hook_event_name || payload.type || '');
  const rawWs = typeof payload.cwd === 'string' && payload.cwd.trim() ? payload.cwd : process.cwd();
  const workspace = path.resolve(rawWs);
  const session = String(payload.session_id || payload['thread-id'] || 'codex-session').slice(0, 256);
  const source = `codex-${createHash('sha256').update(`${workspace}|${session}`).digest('hex').slice(0, 16)}`;

  switch (hook) {
    case 'SessionStart':
      return { workspace, session, source, kind: 'connected', fields: {} };
    case 'UserPromptSubmit':
      return { workspace, session, source, kind: 'planning', fields: {} };
    case 'PermissionRequest': {
      const tool = typeof payload.tool_name === 'string' ? payload.tool_name.slice(0, 80) : '';
      const request = tool ? `codex-${tool}` : 'codex-approval';
      return { workspace, session, source, kind: 'permission', fields: { request: request.slice(0, 256) } };
    }
    case 'PreToolUse': {
      const tool = typeof payload.tool_name === 'string' ? payload.tool_name.slice(0, 80) : '';
      const args = payload.tool_input && typeof payload.tool_input === 'object' ? payload.tool_input : {};
      const kind = classifyTool(tool, args);
      return { workspace, session, source, kind, fields: { tool, tool_label: resolveToolLabel(tool) } };
    }
    case 'Stop':
    case 'agent-turn-complete':
      return { workspace, session, source, kind: 'claimed', fields: {} };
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
      const mapped = mapCodexHookEvent(payload);
      if (mapped) {
        const bridge = new CodexBridge({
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
  } else if (process.argv.includes('--notify')) {
    const raw = process.argv[process.argv.length - 1] || '';
    try {
      const payload = JSON.parse(raw);
      const mapped = mapCodexHookEvent(payload);
      if (mapped) {
        const bridge = new CodexBridge({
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
    runStandaloneStub(CodexBridge, 'Codex');
  }
}
