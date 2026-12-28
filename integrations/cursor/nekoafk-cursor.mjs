/**
 * NekoAFK SDK Bridge for Cursor AI IDE (manual/programmatic integration).
 */
import { AgentBridge, isMainModule, runStandaloneStub } from '../shared/bridge-core.mjs';

export class CursorBridge extends AgentBridge {
  constructor(opts = {}) {
    super({ adapter: 'cursor', session: 'cursor-session', defaultRequest: 'cursor-approval', ...opts });
  }
}

if (isMainModule(import.meta.url)) {
  runStandaloneStub(CursorBridge, 'Cursor');
}
