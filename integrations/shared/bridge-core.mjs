import { mkdir, readdir, rename, unlink, writeFile } from 'node:fs/promises';
import { randomUUID } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import os from 'node:os';

export function getDataDir() {
  return process.env.NEKOAFK_DATA_DIR || path.join(
    process.env.LOCALAPPDATA || path.join(os.homedir(), '.local', 'share'),
    'com.nekoafk.desktop'
  );
}

export function getQueueDir() {
  return path.join(getDataDir(), 'bridge', 'queue');
}

export function isMainModule(metaUrl) {
  if (!process.argv[1]) return false;
  try {
    return path.resolve(process.argv[1]) === path.resolve(fileURLToPath(metaUrl));
  } catch {
    return false;
  }
}

// Keep strictly aligned with Rust `model.rs` `tool_label` allowlist.
export const ALLOWED_TOOL_LABELS = new Set([
  'Shell', 'File edit', 'File read', 'File search',
  'Web lookup', 'Plan update', 'Subagent', 'Tool'
]);

export const TOOL_LABELS = {
  bash: 'Shell',
  shell: 'Shell',
  powershell: 'Shell',
  cmd: 'Shell',
  terminal: 'Shell',
  run_command: 'Shell',
  edit: 'File edit',
  write: 'File edit',
  edit_file: 'File edit',
  write_file: 'File edit',
  replace_file_content: 'File edit',
  multi_replace_file_content: 'File edit',
  write_to_file: 'File edit',
  apply_patch: 'File edit',
  patch: 'File edit',
  multiedit: 'File edit',
  read: 'File read',
  read_file: 'File read',
  view_file: 'File read',
  glob: 'File search',
  grep: 'File search',
  find_by_name: 'File search',
  grep_search: 'File search',
  search_web: 'Web lookup',
  webfetch: 'Web lookup',
  websearch: 'Web lookup',
  todowrite: 'Plan update',
  todoread: 'Plan update',
  task: 'Subagent',
  invoke_subagent: 'Subagent'
};

export function resolveToolLabel(tool = '') {
  const key = String(tool).toLowerCase();
  const label = Object.hasOwn(TOOL_LABELS, key) ? TOOL_LABELS[key] : 'Tool';
  return ALLOWED_TOOL_LABELS.has(label) ? label : 'Tool';
}

export function classifyCommand(command = '') {
  const testing = /(?:^|[\s;&|])(?:npm|pnpm|yarn|bun|cargo|pytest|jest|vitest|ctest|dotnet|go|python)(?:\s|$)/i.test(command)
    && /(?:test|pytest|jest|vitest|ctest|check)/i.test(command);
  const building = /(?:^|[\s;&|])(?:npm|pnpm|yarn|bun|cargo|dotnet|go|cmake|make|msbuild)(?:\s|$)/i.test(command)
    && /(?:build|compile|publish)/i.test(command);
  return testing ? 'testing' : building ? 'building' : 'active';
}

export function classifyTool(tool = '', args = {}) {
  const t = String(tool).toLowerCase();
  const cmd = typeof args?.command === 'string'
    ? args.command
    : (typeof args?.CommandLine === 'string' ? args.CommandLine : '');
  if (['bash', 'shell', 'powershell', 'cmd', 'terminal', 'run_command'].includes(t)) {
    return classifyCommand(cmd);
  }
  if (['edit', 'write', 'edit_file', 'write_file', 'replace_file_content', 'multi_replace_file_content', 'write_to_file', 'apply_patch', 'patch', 'multiedit'].includes(t)) {
    return 'editing';
  }
  return 'active';
}

const QUEUE_FILE_RE = /^\d+-\d+-[a-zA-Z0-9-]+\.json$/;

export class NekoBridge {
  constructor({ adapter = 'generic', workspace = process.cwd(), source = randomUUID() } = {}) {
    this.adapter = adapter;
    this.workspace = path.resolve(workspace);
    this.source = String(source).slice(0, 128);
    this.queue = getQueueDir();
    this.chain = Promise.resolve();
    this.sequence = 0;
    this.closed = false;
    this.activityAt = new Map();
  }

  send(kind, session = 'default', fields = {}, key) {
    if (this.closed) return Promise.resolve();
    const timestamp = Date.now();
    const event = {
      version: 1,
      adapter: this.adapter,
      id: key ? `${this.source}:${key}` : randomUUID(),
      source: this.source,
      timestamp,
      workspace: this.workspace,
      session: String(session).slice(0, 256),
      kind,
      ...fields
    };

    this.chain = this.chain.then(async () => {
      await mkdir(this.queue, { recursive: true });
      if (this.sequence % 100 === 0) {
        try {
          const files = (await readdir(this.queue)).filter(n => QUEUE_FILE_RE.test(n)).sort();
          const own = files.filter(n => n.endsWith(`-${this.source}.json`));
          const stale = files.filter(n => Number(n.split('-')[0]) < timestamp - 90000);
          const remove = new Set([
            ...stale,
            ...files.slice(0, Math.max(0, files.length - 2000)),
            ...own.slice(0, Math.max(0, own.length - 500))
          ]);
          for (const name of remove) await unlink(path.join(this.queue, name)).catch(() => {});
        } catch {}
      }
      const file = path.join(this.queue, `${timestamp}-${String(this.sequence++).padStart(8, '0')}-${this.source}.json`);
      // On POSIX 0o600 restricts access to the owner; on Windows NTFS the real
      // boundary is the per-user %LOCALAPPDATA% directory ACL.
      await writeFile(file + '.tmp', JSON.stringify(event), { mode: 0o600 });
      await rename(file + '.tmp', file);
    }).catch(() => {});
    return this.chain;
  }

  async activity(kind, session = 'default') {
    const key = `${session}:${kind}`;
    if (Date.now() - (this.activityAt.get(key) || 0) < 2000) return;
    this.activityAt.set(key, Date.now());
    if (this.activityAt.size > 1000) this.activityAt.delete(this.activityAt.keys().next().value);
    await this.send(kind, session);
  }

  startHeartbeat(intervalMs = 15000) {
    void this.send('connected');
    this.timer = setInterval(() => {
      void this.send('heartbeat');
    }, intervalMs);
    this.timer.unref?.();
  }

  async close() {
    if (this.timer) clearInterval(this.timer);
    this.timer = undefined;
    await this.send('disconnected');
    this.closed = true;
    await this.chain;
  }
}

export class AgentBridge extends NekoBridge {
  constructor({ adapter = 'generic', workspace = process.cwd(), session = `${adapter}-session`, source, defaultRequest = 'approval', heartbeat = true } = {}) {
    super({ adapter, workspace, source });
    this.session = session;
    this.defaultRequest = defaultRequest;
    if (heartbeat) this.startHeartbeat();
  }

  async reportToolStart(tool, args = {}, callId = randomUUID()) {
    const kind = classifyTool(tool, args);
    const label = resolveToolLabel(tool);
    const operation = String(callId).slice(0, 128);
    await this.send(kind, this.session, {
      tool: String(tool).slice(0, 80),
      operation,
      tool_details: {
        [operation]: {
          label,
          started_at: Date.now()
        }
      }
    });
    return { kind, operation };
  }

  async reportToolEnd(tool, callId, exitCode = null, wasTesting = false) {
    const normalizedExit = Number.isInteger(exitCode) ? exitCode : null;
    const failed = normalizedExit !== null && normalizedExit !== 0;
    await this.send(failed ? 'failure' : 'tool_finished', this.session, {
      tool: String(tool).slice(0, 80),
      operation: String(callId).slice(0, 128),
      exit_code: normalizedExit,
      testing: Boolean(wasTesting)
    });
  }

  async reportThinking() {
    await this.activity('planning', this.session);
  }

  async reportWriting() {
    await this.activity('writing', this.session);
  }

  async reportEditing() {
    await this.activity('editing', this.session);
  }

  async reportPermissionNeeded(request = this.defaultRequest) {
    await this.send('permission', this.session, { request: String(request).slice(0, 256) });
  }

  async reportPermissionResolved(request = this.defaultRequest) {
    await this.send('permission_resolved', this.session, { request: String(request).slice(0, 256) });
  }

  async reportClaimed() {
    await this.send('claimed', this.session);
  }

  async reportIdle() {
    await this.send('idle', this.session);
  }
}

export function runStandaloneStub(BridgeClass, displayName) {
  const workspace = process.argv[2] || process.cwd();
  console.log(`[NekoAFK] ${displayName} SDK bridge heartbeat active for: ${workspace}`);
  console.log(`[NekoAFK] Note: automatic IDE hook capture is not built into this standalone runner yet.`);
  const bridge = new BridgeClass({ workspace });
  const shutdown = async () => {
    console.log(`[NekoAFK] Disconnecting ${displayName} bridge...`);
    await bridge.close();
    process.exit(0);
  };
  process.on('SIGINT', shutdown);
  process.on('SIGTERM', shutdown);
}
