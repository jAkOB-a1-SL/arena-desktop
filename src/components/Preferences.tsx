import { useEffect, useState, type ReactNode } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { LogicalSize } from '@tauri-apps/api/dpi';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { checkRelease } from '../services/updates';

const glyphs = {
  arrow: 'M4 12h16m-6-6 6 6-6 6',
  chevron: 'm6 9 6 6 6-6',
  lock: 'M7 10V7a5 5 0 0 1 10 0v3M6 10h12a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2ZM12 14v3',
  info: 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM12 16v-5m0-3v.1',
  appearance: 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM12 3v18m3-15v12m3-9v6',
  dark: 'M20.5 14A9 9 0 0 1 10 3.5 9 9 0 1 0 20.5 14Z',
  light: 'M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0ZM12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5',
  window: 'M5 4h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2ZM3 9h18M7 6.5h.1',
  updates: 'M20 5v5h-5m5 0a8.2 8.2 0 0 0-15-2M4 19v-5h5m-5 0a8.2 8.2 0 0 0 15 2',
};

export function Icon({ name }: { name: keyof typeof glyphs }) {
  return <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none"
    stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d={glyphs[name]} />
  </svg>;
}

export function Preferences({ children }: { children: ReactNode }) {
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

  return <>
    <h2 id="desktop-title">Desktop preferences</h2>
    <section aria-labelledby="desktop-title">
      <div className="row">
        <Icon name="appearance" />
        <div><strong id="appearance">Appearance</strong><small>Applies to desktop controls only</small></div>
        <div className="group themes" role="group" aria-labelledby="appearance">
          {(['dark', 'light'] as const).map(mode =>
            <button key={mode} aria-pressed={mode === theme} onClick={() => setTheme(mode)}>
              <Icon name={mode} />{mode === 'dark' ? 'Dark' : 'Light'}
            </button>)}
        </div>
      </div>
      <div className="row">
        <Icon name="window" />
        <div><strong id="window-size">Window size</strong><small>Choose a preset or drag the edges</small></div>
        <div className="group sizes" role="group" aria-labelledby="window-size">
          {[[900, 640], [1160, 800], [1440, 960]].map(([width, height]) =>
            <button key={width} onClick={() => resize(width, height)}>{width} × {height}</button>)}
        </div>
      </div>
    </section>
    <h2 id="app-title">Application</h2>
    <section aria-labelledby="app-title">
      <div className="row">
        <Icon name="updates" />
        <div><strong>Updates</strong>{version && <span className="version">v{version}</span>}
          <small>{repository ? 'Check GitHub for new releases' : 'No release source in this build'}</small>
        </div>
        {repository && <div className="group">
          <button onClick={check} disabled={!version || busy}>{busy ? 'Checking…' : 'Check now'}</button>
          <button onClick={() => invoke('releases').catch(() => setMessage('Cannot open Releases.'))}>
            Releases ↗
          </button>
        </div>}
      </div>
      {children}
    </section>
    <p role="status">{message}</p>
  </>;
}
