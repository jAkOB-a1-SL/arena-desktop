import { useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { LogicalSize } from '@tauri-apps/api/dpi';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { checkRelease } from '../services/updates';

export function Preferences() {
  const [theme, setTheme] = useState<'dark' | 'light'>(() =>
    localStorage.getItem('theme') === 'light' ? 'light' : 'dark');
  const [version, setVersion] = useState('');
  const [repository, setRepository] = useState<string | null>(null);
  const [message, setMessage] = useState('');
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    getVersion().then(setVersion).catch(() => setMessage('Version unavailable.'));
    invoke<string | null>('repository').then(setRepository).catch(() => setRepository(null));
  }, []);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem('theme', theme);
    getCurrentWindow().setTheme(theme).catch(() => setMessage('Only the toolbar theme changed.'));
  }, [theme]);

  async function resize(width: number, height: number) {
    try {
      const desktop = getCurrentWindow();
      await desktop.unmaximize();
      await desktop.setSize(new LogicalSize(width, height));
      setMessage('Window size applied.');
    } catch {
      setMessage('Leave fullscreen and try resizing again.');
    }
  }

  async function check() {
    if (!repository || !version) return;
    setBusy(true);
    try {
      setMessage(await checkRelease(repository, version));
    } catch {
      setMessage('Could not check GitHub. Try again later.');
    } finally {
      setBusy(false);
    }
  }

  return <section aria-label="Desktop preferences">
    <div className="row">
      <div><strong>Appearance</strong><small>For the desktop controls</small></div>
      <div className="group">
        {(['dark', 'light'] as const).map(mode =>
          <button key={mode} aria-pressed={mode === theme} onClick={() => setTheme(mode)}>
            {mode === 'dark' ? 'Dark' : 'Light'}
          </button>)}
      </div>
    </div>
    <div className="row">
      <div><strong>Window size</strong><small>Or drag the window edges</small></div>
      <div className="group">
        {[[900, 640], [1160, 800], [1440, 960]].map(([width, height]) =>
          <button key={width} onClick={() => resize(width, height)}>{width} × {height}</button>)}
      </div>
    </div>
    <div className="row">
      <div><strong>Updates {version && `· v${version}`}</strong>
        <small>{repository ? 'Manual checks via GitHub' : 'No release source in this build'}</small>
      </div>
      {repository && <div className="group">
        <button onClick={check} disabled={!version || busy}>{busy ? 'Checking…' : 'Check now'}</button>
        <button onClick={() => invoke('releases').catch(() => setMessage('Cannot open Releases.'))}>
          Releases ↗
        </button>
      </div>}
    </div>
    <p role="status">{message}</p>
  </section>;
}
