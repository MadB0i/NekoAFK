/**
 * NekoAFK Bridge for Google Antigravity
 * Watches local Antigravity conversation transcripts and emits sanitized
 * activity events to the NekoAFK atomic spool queue (zero prompts/content).
 */
import { AgentBridge, classifyTool, getDataDir, isMainModule } from '../shared/bridge-core.mjs';
import path from 'node:path';
import fs from 'node:fs';
import os from 'node:os';

export function resolveWorkspace(cliArg) {
  if (cliArg) return path.resolve(cliArg);
  try {
    const settingsPath = path.join(getDataDir(), 'settings.json');
    if (fs.existsSync(settingsPath)) {
      const data = JSON.parse(fs.readFileSync(settingsPath, 'utf8'));
      if (data?.settings?.workspace && fs.existsSync(data.settings.workspace)) {
        return path.resolve(data.settings.workspace);
      }
    }
  } catch {}
  return process.cwd();
}

export function findLatestTranscript(brainDir = path.join(os.homedir(), '.gemini', 'antigravity', 'brain')) {
  try {
    if (!fs.existsSync(brainDir)) return null;
    const entries = fs.readdirSync(brainDir, { withFileTypes: true });
    let latestPath = null;
    let latestMtime = 0;
    for (const entry of entries) {
      if (!entry.isDirectory()) continue;
      const candidate = path.join(brainDir, entry.name, '.system_generated', 'logs', 'transcript.jsonl');
      if (fs.existsSync(candidate)) {
        const mtime = fs.statSync(candidate).mtimeMs;
        if (mtime > latestMtime) {
          latestMtime = mtime;
          latestPath = candidate;
        }
      }
    }
    return latestPath;
  } catch {
    return null;
  }
}

export class AntigravityBridge extends AgentBridge {
  constructor({ workspace = process.cwd(), session = 'antigravity-main', source, heartbeat = true } = {}) {
    super({ adapter: 'antigravity', workspace, session, source, defaultRequest: 'user-approval', heartbeat });
    this.pendingOps = [];
    this.opSeq = 0;
  }

  async flushPendingAsUnknown() {
    while (this.pendingOps.length > 0) {
      const op = this.pendingOps.shift();
      await this.reportToolEnd(op.tool, op.id, null, op.testing);
    }
  }

  async processTranscriptEntry(data) {
    if (!data || typeof data !== 'object') return false;
    if (data.type === 'PLANNER_RESPONSE') {
      if (Array.isArray(data.tool_calls) && data.tool_calls.length > 0) {
        for (const call of data.tool_calls) {
          const toolName = String(call?.name || 'tool');
          const callId = call?.id ? String(call.id).slice(0, 128) : `ag-${Date.now()}-${++this.opSeq}`;
          const kind = classifyTool(toolName, call?.args || {});
          const { operation } = await this.reportToolStart(toolName, call?.args || {}, callId);
          this.pendingOps.push({ id: operation, tool: toolName, testing: kind === 'testing' });
          if (this.pendingOps.length > 128) this.pendingOps.shift();
        }
      } else {
        await this.reportThinking();
      }
      return true;
    }
    if (data.type === 'GENERIC') {
      const content = String(data.content || '');
      const exitMatch = content.match(/Command exited with code (-?\d+)/);
      // Never fabricate exit code 0 when no numeric exit metadata is present.
      const exitCode = exitMatch ? Number.parseInt(exitMatch[1], 10) : null;
      const op = this.pendingOps.shift();
      if (op) {
        await this.reportToolEnd(op.tool, op.id, exitCode, op.testing);
      } else if (exitCode !== null && exitCode !== 0) {
        await this.send('failure', this.session, { exit_code: exitCode, testing: false });
      }
      return true;
    }
    if (data.type === 'USER_INPUT') {
      // User typing is not agent writing. Clear stale unclosed ops from an earlier turn.
      await this.flushPendingAsUnknown();
      return true;
    }
    return false;
  }
}

export class LineBuffer {
  constructor() {
    this.remainder = '';
  }

  push(chunk) {
    const combined = this.remainder + chunk;
    const lines = combined.split(/\r?\n/);
    this.remainder = lines.pop() ?? '';
    return lines.filter(Boolean);
  }

  reset() {
    this.remainder = '';
  }
}

function startWatcher(bridge, explicitTranscriptPath) {
  let activePath = null;
  let lastSize = 0;
  let idleTimer = null;
  let pollTimer = null;
  let discoveryTimer = null;
  const lineBuffer = new LineBuffer();
  let chain = Promise.resolve();

  const resetIdleTimer = () => {
    if (idleTimer) clearTimeout(idleTimer);
    idleTimer = setTimeout(() => {
      chain = chain.then(async () => {
        await bridge.flushPendingAsUnknown();
        await bridge.reportIdle();
      }).catch(() => {});
    }, 20000);
    idleTimer.unref?.();
  };

  const switchTranscript = (nextPath) => {
    if (!nextPath || nextPath === activePath || !fs.existsSync(nextPath)) return;
    activePath = nextPath;
    lineBuffer.reset();
    try {
      lastSize = fs.statSync(activePath).size;
    } catch {
      lastSize = 0;
    }
    console.log(`[NekoAFK] Watching Antigravity transcript: ${activePath}`);
  };

  const readNewLines = () => {
    if (!activePath) return;
    try {
      const stats = fs.statSync(activePath);
      if (stats.size < lastSize) {
        lastSize = 0;
        lineBuffer.reset();
      }
      if (stats.size === lastSize) return;
      const len = stats.size - lastSize;
      const buffer = Buffer.alloc(len);
      const fd = fs.openSync(activePath, 'r');
      let bytesRead = 0;
      try {
        bytesRead = fs.readSync(fd, buffer, 0, len, lastSize);
      } finally {
        fs.closeSync(fd);
      }
      if (bytesRead <= 0) return;
      lastSize += bytesRead;
      const lines = lineBuffer.push(buffer.subarray(0, bytesRead).toString('utf8'));
      for (const line of lines) {
        let data;
        try {
          data = JSON.parse(line);
        } catch {
          continue;
        }
        chain = chain.then(async () => {
          const handled = await bridge.processTranscriptEntry(data);
          if (handled) resetIdleTimer();
        }).catch(() => {});
      }
    } catch {}
  };

  switchTranscript(explicitTranscriptPath || findLatestTranscript());
  pollTimer = setInterval(readNewLines, 300);
  pollTimer.unref?.();

  if (!explicitTranscriptPath) {
    discoveryTimer = setInterval(() => {
      const latest = findLatestTranscript();
      if (latest && latest !== activePath) switchTranscript(latest);
    }, 3000);
    discoveryTimer.unref?.();
  }

  return () => {
    if (idleTimer) clearTimeout(idleTimer);
    if (pollTimer) clearInterval(pollTimer);
    if (discoveryTimer) clearInterval(discoveryTimer);
  };
}

// Standalone CLI execution
if (isMainModule(import.meta.url)) {
  const workspace = resolveWorkspace(process.argv[2]);
  console.log(`[NekoAFK] Antigravity Bridge active for: ${workspace}`);
  const bridge = new AntigravityBridge({ workspace });
  const stopWatcher = startWatcher(bridge, process.argv[3]);

  const shutdown = async () => {
    console.log('[NekoAFK] Disconnecting Antigravity bridge...');
    stopWatcher();
    await bridge.flushPendingAsUnknown();
    await bridge.close();
    process.exit(0);
  };
  process.on('SIGINT', shutdown);
  process.on('SIGTERM', shutdown);
}
