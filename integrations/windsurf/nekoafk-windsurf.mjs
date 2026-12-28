/**
 * NekoAFK SDK Bridge for Windsurf AI IDE (manual/programmatic integration).
 */
import { AgentBridge, isMainModule, runStandaloneStub } from '../shared/bridge-core.mjs';

export class WindsurfBridge extends AgentBridge {
  constructor(opts = {}) {
    super({ adapter: 'windsurf', session: 'windsurf-session', defaultRequest: 'windsurf-approval', ...opts });
  }
}

if (isMainModule(import.meta.url)) {
  runStandaloneStub(WindsurfBridge, 'Windsurf');
}
