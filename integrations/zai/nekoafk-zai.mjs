/**
 * NekoAFK SDK Bridge for Zai (manual/programmatic integration).
 */
import { AgentBridge, isMainModule, runStandaloneStub } from '../shared/bridge-core.mjs';

export class ZaiBridge extends AgentBridge {
  constructor(opts = {}) {
    super({ adapter: 'zai', session: 'zai-session', defaultRequest: 'permission-ask', ...opts });
  }
}

if (isMainModule(import.meta.url)) {
  runStandaloneStub(ZaiBridge, 'Zai');
}
