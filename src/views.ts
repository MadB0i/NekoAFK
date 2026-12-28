import cat from '../assets/cat.svg?raw';
import catUrl from '../assets/cat.svg';
import robot from '../assets/robot.svg?raw';
import robotUrl from '../assets/robot.svg';
import { kuroMarkup, kuroPreviewUrl } from './kuro';
import { dockProgressView, planTrack } from './progress';

export const mascotSvg = (kind: string) => kind === 'cat' ? cat : kind === 'kuro' ? kuroMarkup() : robot;
export const characterUrls: Record<string, string> = { cat: catUrl, robot: robotUrl, kuro: kuroPreviewUrl };

export const iconButton = (action: string, icon: string, title: string) =>
  `<button type="button" class="icon" data-action="${action}" title="${title}" aria-label="${title}"><i data-lucide="${icon}"></i></button>`;

const error = `<div id="errorBox" class="notice error error-row" hidden><p id="error" role="alert"></p><button type="button" id="dismissError" class="icon" title="Dismiss error" aria-label="Dismiss error"><i data-lucide="x"></i></button></div>`;
const toggle = (id: string, title: string, hint: string) =>
  `<div class="setting-row"><div><label for="${id}">${title}</label><p id="${id}Help" class="hint">${hint}</p></div><input id="${id}" type="checkbox" role="switch" aria-describedby="${id}Help"></div>`;

export function hudView() {
  return `<main class="hud-card" aria-labelledby="hudActivity"><header><p id="progressContext" title="Selected workspace and session">NekoAFK</p><nav aria-label="Live progress controls">${iconButton('focus-workspace','external-link','Focus workspace IDE')}${iconButton('show-dock','panel-bottom','Open telemetry dock')}${iconButton('toggle-hud-collapse','chevron-up','Collapse progress HUD')}</nav></header><h1 id="hudActivity">Waiting for evidence</h1><div id="hudDetails"><p id="progressDetail"></p><p id="hudPlan">No plan observed</p>${planTrack}</div><p id="progressAnnouncement" class="sr-only" role="status" aria-atomic="true"></p>${error}</main>`;
}

export function companionView() {
  return `<main><h1 class="sr-only">NekoAFK companion</h1><div id="speechBubble" class="speech-bubble" role="status" aria-live="polite" hidden><span id="speechText"></span></div><div class="mascot" id="mascot" role="img" aria-label="Companion, waiting for activity">${robot}</div><div class="companion-menu"><button type="button" id="menuToggle" class="icon" aria-expanded="false" aria-controls="companionTools" title="Companion controls" aria-label="Companion controls"><i data-lucide="ellipsis"></i></button></div><nav class="tools" id="companionTools" aria-label="Companion" hidden>${iconButton('settings','settings','Settings')}${iconButton('toggle-dock','panel-bottom','Show or hide telemetry')}${iconButton('focus-workspace','external-link','Focus workspace IDE')}${iconButton('toggle-top','pin','Always on top')}${iconButton('toggle-click-through','mouse-pointer-2','Enable click-through; recover from tray')}${iconButton('scale-down','minus','Smaller companion')}${iconButton('scale-up','plus','Larger companion')}${iconButton('toggle-motion','pause','Pause or resume companion motion')}${iconButton('hide-neko','x','Hide companion')}</nav>${error}</main>`;
}

export function dockView() {
  return `<header id="handle"><div class="title"><i data-lucide="grip-vertical"></i>NekoAFK</div><nav aria-label="Telemetry controls">${iconButton('focus-workspace','external-link','Focus workspace IDE')}${iconButton('toggle-collapse','chevron-up','Collapse dock')}${iconButton('toggle-attach','unplug','Detach dock')}${iconButton('toggle-pin','pin','Pin dock')}${iconButton('settings','settings','Settings')}${iconButton('hide-dock','x','Hide telemetry')}</nav></header><main>${error}<div class="dock-companion-bar"><span class="dock-companion-label"><i data-lucide="cat"></i> Companion</span><div class="dock-companion-pills" role="radiogroup" aria-label="Choose active companion"><button type="button" role="radio" aria-checked="false" class="dock-char-pill" data-character="kuro" title="Kuro (Anime Catgirl)">Kuro</button><button type="button" role="radio" aria-checked="false" class="dock-char-pill" data-character="cat" title="Neko (Midnight Cat)">Neko</button><button type="button" role="radio" aria-checked="false" class="dock-char-pill" data-character="robot" title="Nova (Robot)">Nova</button></div></div><section id="sessionStrip" class="session-strip expanded" aria-label="Active sessions" hidden></section><section class="dock-summary"><div class="agent-line"><span class="agent-name"><span id="dockAgentName">NekoAFK</span><span id="compactContext"></span></span><span class="connection-chip"><span id="connectionDot" class="status-dot"></span><span id="bridgeLabel">Offline</span></span></div><h1 id="state" aria-live="polite">Connecting</h1><p class="muted" id="connection">Waiting for the desktop host</p><div class="expanded"><div class="workspace-line" title="Connected workspace folder"><i data-lucide="folder"></i><span id="workspace" class="mono">No workspace connected</span><button type="button" id="dockBrowse" class="dock-browse-btn" title="Choose workspace folder"><i data-lucide="folder-open"></i> Change</button></div><label class="sr-only" for="session">Observed session</label><select id="session"><option>No observed sessions</option></select></div></section>${dockProgressView()}<section class="verification-block expanded"><i data-lucide="shield-check"></i><div><h2>Local verification</h2><p class="muted" id="verification">No independent check has run</p><div class="row"><button id="verify" class="primary" type="button"><i data-lucide="play"></i>Verify locally</button><button id="cancel" type="button" hidden><i data-lucide="square"></i>Cancel</button><button id="viewLog" type="button" class="icon" title="View verification output log" aria-label="View verification output log"><i data-lucide="folder-open"></i></button></div><p id="verifyHint" class="hint"></p><div id="logDrawer" class="log-drawer" hidden><div class="log-header"><strong>verification.log</strong><button type="button" id="closeLog" class="icon" title="Close output log" aria-label="Close output log"><i data-lucide="x"></i></button></div><pre id="logContent" class="mono" tabindex="0"></pre></div></div></section><section class="activity-section expanded"><div class="row spread"><h2>Activity evidence</h2><div class="row"><button type="button" id="latestActivity" class="latest-activity" aria-label="Jump to latest activity" hidden><i data-lucide="chevron-up"></i>Latest</button><span id="eventCount" class="muted"></span></div></div><p id="emptyActivity" class="hint">Activity will appear when an agent connects.</p><div class="activity-log" role="log" aria-live="polite" aria-label="Recent activity evidence"><ol id="activity" class="activity" tabindex="0"></ol></div></section></main><footer id="footer">Local evidence only</footer>`;
}

export const sections: Record<string, { title: string; caption: string; icon: string }> = {
  connections: { title: 'Agent connections', caption: 'Connect a workspace and pick your active AI coding agent.', icon: 'plug' },
  verification: { title: 'Verification', caption: 'Require local evidence before celebrating completion.', icon: 'shield-check' },
  appearance: { title: 'Appearance', caption: 'Customize theme, light/dark mode, and desktop presence.', icon: 'sun' },
  character: { title: 'Character', caption: 'Choose your companion and AFK feedback.', icon: 'cat' },
  desktop: { title: 'Desktop behavior', caption: 'Keep your workspace comfortable.', icon: 'panels-top-left' },
};

export function settingsView() {
  return `<a href="#sectionTitle" class="skip-link">Skip to preferences</a>
<aside class="sidebar">
  <div class="brand"><img id="brandImg" src="${robotUrl}" alt=""><div><strong>NekoAFK</strong><span class="muted">v0.2 · Settings</span></div></div>
  <nav class="section-nav" aria-label="Settings sections">${Object.entries(sections).map(([key, s]) => `<button type="button" data-section="${key}" aria-controls="panel-${key}"><i data-lucide="${s.icon}"></i>${s.title}</button>`).join('')}</nav>
  <div class="sidebar-bottom">
    <div class="row" aria-label="Desktop windows">${iconButton('toggle-neko','cat','Show or hide companion')}${iconButton('toggle-dock','panel-bottom','Show or hide telemetry')}${iconButton('recover','rotate-ccw','Recover desktop windows')}</div>
    <p>On your device.<br>In your corner.</p>
  </div>
</aside>
<div class="settings-content">
  <header class="settings-header">
    <div><p class="eyebrow">PREFERENCES</p><h1 id="sectionTitle" tabindex="-1">Agent connections</h1><p id="sectionCaption" class="caption muted">Connect a workspace and pick your active AI coding agent.</p></div>
  </header>
  <form id="preferences" novalidate>
    <main>
      ${error}
      <p id="notice" class="notice" hidden></p>
      <section class="panel" id="panel-connections" aria-labelledby="sectionTitle">
        <section id="onboardingCard" class="onboarding-card" hidden aria-label="Quick setup guide">
          <div class="onboarding-head">
            <div><p class="eyebrow">QUICK START</p><h2>Get running in 60 seconds</h2></div>
            <button type="button" id="dismissOnboarding" class="ghost-btn">Got it</button>
          </div>
          <ol class="onboarding-steps">
            <li><strong>Pick your companion</strong> in the Character tab (switches instantly).</li>
            <li><strong>Choose a project folder</strong> and enable OpenCode, Antigravity, Claude Code, Cursor, or Codex below.</li>
            <li><strong>Pick a test preset</strong> in Verification so celebrations require real local proof.</li>
          </ol>
        </section>
        <div class="connection-line">
          <div class="agent-mark" aria-hidden="true">&gt;_</div>
          <div class="agent-info"><strong>Local Agent Bridges</strong><p class="muted" id="bridgeStatus">Waiting for a local bridge connection.</p></div>
          <span class="connection-chip"><span id="connectionDot" class="status-dot"></span><span id="connection">Offline</span></span>
        </div>
        <div class="form-group">
          <label for="workspaceInput">Workspace folder</label>
          <div class="workspace-input-row">
            <input id="workspaceInput" autocomplete="off" spellcheck="false" placeholder="D:\\Projects\\MyProject" aria-describedby="workspaceHelp workspaceError">
            <button type="button" id="browseWorkspace" class="browse-btn" title="Browse and choose project folder"><i data-lucide="folder-open"></i> Browse...</button>
          </div>
          <p id="workspaceHelp" class="hint">Verification presets and saved profiles follow your active workspace automatically.</p>
          <p id="workspaceError" class="field-error" hidden></p>
        </div>
        <div class="form-group">
          <h2>Built-in integrations</h2>
          <div class="integration-grid">
            <article class="integration-card">
              <div class="integration-head"><strong>OpenCode</strong><span class="badge ready" id="opencodeBadge">Plugin</span></div>
              <p class="hint">Installs the local plugin into <code>.opencode/plugins/nekoafk.js</code> for the selected workspace.</p>
              <div class="integration-actions">
                <button type="button" id="install"><i data-lucide="download"></i>Install plugin</button>
                <span id="installed" class="muted"></span>
              </div>
              <p id="installStatus" class="hint" role="status"></p>
            </article>
            <article class="integration-card">
              <div class="integration-head"><strong>Google Antigravity</strong><span class="badge" id="antigravityBadge">Watcher</span></div>
              <p class="hint">Watches local conversation transcripts for tool calls and exits — zero prompts read or transmitted.</p>
              <div class="integration-actions">
                <button type="button" id="toggleWatcher"><i data-lucide="play"></i><span id="watcherBtnLabel">Start watcher</span></button>
                <span id="watcherStatus" class="muted">Stopped</span>
              </div>
            </article>
            <article class="integration-card">
              <div class="integration-head"><strong>Claude Code</strong><span class="badge" id="claudeBadge">Hooks</span></div>
              <p class="hint">Safely merges sanitized native hooks into <code>~/.claude/settings.json</code> with an automatic backup.</p>
              <div class="integration-actions">
                <button type="button" id="installClaude"><i data-lucide="plug"></i><span id="claudeBtnLabel">Install hooks</span></button>
                <button type="button" id="removeClaude" class="ghost-btn" hidden>Remove</button>
                <span id="claudeStatus" class="muted"></span>
              </div>
            </article>
            <article class="integration-card">
              <div class="integration-head"><strong>Cursor</strong><span class="badge" id="cursorBadge">Hooks</span></div>
              <p class="hint">Merges sanitized lifecycle hooks (<code>afterFileEdit</code>, shell, <code>stop</code>) into <code>~/.cursor/hooks.json</code>.</p>
              <div class="integration-actions">
                <button type="button" id="installCursor"><i data-lucide="plug"></i><span id="cursorBtnLabel">Install hooks</span></button>
                <button type="button" id="removeCursor" class="ghost-btn" hidden>Remove</button>
                <span id="cursorStatus" class="muted"></span>
              </div>
            </article>
            <article class="integration-card">
              <div class="integration-head"><strong>OpenAI Codex CLI</strong><span class="badge" id="codexBadge">Hooks</span></div>
              <p class="hint">Merges hooks into <code>~/.codex/hooks.json</code>. Run <code>/hooks</code> once in Codex CLI to trust them.</p>
              <div class="integration-actions">
                <button type="button" id="installCodex"><i data-lucide="plug"></i><span id="codexBtnLabel">Install hooks</span></button>
                <button type="button" id="removeCodex" class="ghost-btn" hidden>Remove</button>
                <span id="codexStatus" class="muted"></span>
              </div>
            </article>
          </div>
        </div>
        <details class="form-group">
          <summary>SDK / manual adapters (Windsurf · Zai)</summary>
          <p class="hint">These adapters accept the same local schema-v1 spool events programmatically when driven by a custom hook or script.</p>
          <ol class="steps">
            <li><strong>Windsurf:</strong> <code>integrations/windsurf/nekoafk-windsurf.mjs</code> (<code>WindsurfBridge</code>)</li>
            <li><strong>Zai:</strong> <code>integrations/zai/nekoafk-zai.mjs</code> (<code>ZaiBridge</code>)</li>
          </ol>
        </details>
        <details class="form-group">
          <summary>Local data and privacy</summary>
          <div class="privacy-copy">
            <p>Zero network listeners, zero cloud calls, zero API keys. Bridges send only sanitized event types, tool labels, and counts locally — never prompts, source code, or tool output.</p>
            <div class="row"><i data-lucide="hard-drive"></i><span>Local data stays on this computer</span><button type="button" id="openData" class="icon" title="Open local data folder" aria-label="Open local data folder"><i data-lucide="folder-open"></i></button></div>
            <p id="dataPath" class="mono"></p>
          </div>
        </details>
      </section>
      <section class="panel" id="panel-verification" hidden>
        <div class="form-group">
          <div class="row spread">
            <h2>Quick presets</h2>
            <button type="button" id="refreshPresets" class="ghost-btn"><i data-lucide="rotate-ccw"></i>Scan workspace</button>
          </div>
          <p class="hint">Detected from your saved workspace folder. Click a preset to fill the local check command automatically.</p>
          <div id="verifyPresets" class="preset-row" aria-live="polite"></div>
        </div>
        <div class="form-group">
          ${toggle('auto','Verify completion claims automatically','Runs your local check (with rate limiting) before your companion celebrates.')}
          <p class="hint">Each workspace remembers its own verification command and timeout. Checks are invalidated by new work or source changes.</p>
        </div>
        <details class="form-group" id="advancedVerify">
          <summary>Advanced command configuration</summary>
          <div class="form-group">
            <label for="program">Executable</label>
            <input id="program" autocomplete="off" spellcheck="false" placeholder="powershell.exe" aria-describedby="programHelp">
            <p id="programHelp" class="hint">Runs inside the saved workspace. Use an executable you trust.</p>
            <label for="arguments">Arguments (JSON array)</label>
            <textarea id="arguments" spellcheck="false" aria-describedby="argsHelp argsError">[]</textarea>
            <p id="argsHelp" class="hint">Example: ["-NoProfile", "-Command", "npm test"]</p>
            <p id="argsError" class="field-error" hidden></p>
            <label for="timeout">Timeout (seconds)</label>
            <input id="timeout" type="number" min="5" max="600" step="1" required aria-describedby="timeoutError">
            <p id="timeoutError" class="field-error" hidden></p>
          </div>
        </details>
      </section>
      <section class="panel" id="panel-appearance" hidden>
        <div class="preview-strip"><img id="appearanceImg" src="${robotUrl}" alt="Your selected companion"><div><h2>A quiet desktop companion</h2><p class="muted">Lightweight. Transparent. Always close by.</p></div></div>
        <div class="form-group">
          <label for="scale">Companion scale</label>
          <div class="scale-row"><input id="scale" type="range" min="50" max="200" step="5"><output id="scaleValue" for="scale">100%</output></div>
          <label for="colorScheme">Color mode</label>
          <select id="colorScheme" aria-describedby="colorSchemeHelp">
            <option value="system">System (follow Windows)</option>
            <option value="light">Light</option>
            <option value="dark">Dark</option>
          </select>
          <p id="colorSchemeHelp" class="hint">Controls light/dark surfaces and opaque companion background.</p>
          <label for="theme">Accent color theme</label>
          <select id="theme" aria-describedby="themeHelp">
            <option value="amber">Midnight Amber (Warm Gold)</option>
            <option value="cyan">Cyber Cyan (Electric Blue)</option>
            <option value="emerald">Emerald Green (Forest)</option>
            <option value="sakura">Sakura Pink (Cherry Blossom)</option>
          </select>
          <p id="themeHelp" class="hint">Sets the UI accent color and glow across all surfaces.</p>
          ${toggle('transparent','Transparent companion background','Let your companion sit directly on the desktop.')}
        </div>
      </section>
      <section class="panel" id="panel-character" hidden>
        <div class="character-header-block"><p class="eyebrow">COMPANIONS</p><h2>Choose your companion</h2><p class="muted">Click any companion below to switch instantly — without touching unsaved settings.</p></div>
        <div class="character-picker-grid" role="radiogroup" aria-label="Select companion">
          <button type="button" class="char-picker-card" data-character="robot" role="radio" aria-checked="false" aria-label="Nova, floating robot companion"><div class="char-avatar-box"><img id="previewRobot" src="${robotUrl}" alt="Nova"></div><div class="char-meta"><strong class="char-title">Nova</strong><span class="char-desc">Floating robot</span></div><span class="char-badge"><i data-lucide="check"></i> Active</span></button>
          <button type="button" class="char-picker-card" data-character="cat" role="radio" aria-checked="false" aria-label="Neko, the midnight cat"><div class="char-avatar-box"><img id="previewCat" src="${catUrl}" alt="Neko"></div><div class="char-meta"><strong class="char-title">Neko</strong><span class="char-desc">Midnight cat</span></div><span class="char-badge"><i data-lucide="check"></i> Active</span></button>
          <button type="button" class="char-picker-card" data-character="kuro" role="radio" aria-checked="false" aria-label="Kuro, anime catgirl companion"><div class="char-avatar-box"><img id="previewKuro" src="${kuroPreviewUrl}" alt="Kuro"></div><div class="char-meta"><strong class="char-title">Kuro</strong><span class="char-desc">Anime catgirl</span></div><span class="char-badge"><i data-lucide="check"></i> Active</span></button>
        </div>
        <select id="character" class="sr-only" aria-hidden="true" tabindex="-1"><option value="robot">Nova — floating robot companion</option><option value="cat">Neko — the midnight cat</option><option value="kuro">Kuro — anime catgirl companion</option></select>
        <div class="form-group">
          <label for="personality">Personality</label>
          <select id="personality" aria-describedby="personalityHelp">
            <option value="calm">Calm — longer quiet moments</option>
            <option value="playful">Playful — a little curiosity</option>
            <option value="chaos">Chaos — more frequent mischief</option>
          </select>
          <p id="personalityHelp" class="hint">Changes your companion's playfulness. Agent status always follows observed evidence.</p>
          ${toggle('motion','Reduce companion motion','Use a still expression for each state. Also respects Windows reduced motion.')}
          ${toggle('sfx','Companion sound effects (SFX)','Play subtle chimes on permission, verification pass/fail, and petting.')}
          ${toggle('speechBubble','Show companion speech bubble','Display a compact status pill above your companion during key events.')}
          ${toggle('notifications','Windows AFK toast notifications','Notify you when an agent asks permission, fails, or passes verification.')}
        </div>
        <div class="form-group">
          <h2>Optional remote AFK ping</h2>
          ${toggle('webhookEnabled','Send HTTPS webhook alerts when AFK','Off by default. Sends only sanitized state notices (never prompts, code, or paths).')}
          <label for="webhookUrl">HTTPS webhook URL (ntfy.sh / Discord / Slack)</label>
          <div class="workspace-input-row">
            <input id="webhookUrl" type="url" autocomplete="off" spellcheck="false" placeholder="https://ntfy.sh/your-private-topic" aria-describedby="webhookHelp webhookError">
            <button type="button" id="testWebhook" class="browse-btn">Test ping</button>
          </div>
          <p id="webhookHelp" class="hint">Public HTTPS only; rate-limited to 1 ping per 15 seconds. Local/private IPs are blocked.</p>
          <p id="webhookError" class="field-error" hidden></p>
          <p id="webhookStatus" class="hint" role="status"></p>
        </div>
      </section>
      <section class="panel" id="panel-desktop" hidden>
        <div class="form-group">
          ${toggle('hudEnabled','Show live progress beside your companion','A compact view of the selected session. Moves with the companion.')}
          ${toggle('hudCollapsed','Collapse live progress','Keep only the workspace and activity line.')}
          ${toggle('top','Always on top','Keep the companion above other windows.')}
          ${toggle('clickThrough','Click-through companion','Mouse input passes through the companion. Turn off from the tray or here.')}
          ${toggle('dockPinned','Pin telemetry dock','Keep the dock above other windows independently.')}
          ${toggle('attached','Telemetry follows the companion','Dragging the dock detaches it automatically.')}
          ${toggle('autostart','Launch on Windows sign-in','Start NekoAFK automatically in the background when you log in.')}
        </div>
        <div class="form-group">
          <h2>Window recovery</h2>
          <p class="hint">Closing a window hides it to the tray. Recovery shows the companion and dock, restores visible positions, and turns click-through off.</p>
          <div class="row"><button type="button" data-action="recover"><i data-lucide="rotate-ccw"></i>Recover windows</button></div>
        </div>
      </section>
    </main>
    <footer class="settings-footer"><span id="saved" class="muted" role="status">Loading preferences</span><div class="row"><button id="discard" type="button" disabled>Discard</button><button id="save" class="primary" type="submit"><i data-lucide="check"></i>Save settings</button></div></footer>
  </form>
</div>`;
}
