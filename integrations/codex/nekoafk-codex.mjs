/**
 * NekoAFK SDK Bridge for OpenAI Codex (manual/programmatic integration).
 */
import { AgentBridge, isMainModule, runStandaloneStub } from '../shared/bridge-core.mjs';

export class CodexBridge extends AgentBridge {
  constructor(opts = {}) {
    super({ adapter: 'codex', session: 'codex-session', defaultRequest: 'codex-approval', ...opts });
  }
}

if (isMainModule(import.meta.url)) {
  runStandaloneStub(CodexBridge, 'Codex');
}
