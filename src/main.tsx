import { useCallback, useEffect, useReducer, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Icon, Preferences } from './components/Preferences';
import { initialBrowser, returnAction, transition, type Action, type Status } from './services/browser';
import './styles.css';

function App() {
  const [browser, dispatch] = useReducer(transition, initialBrowser);
  const { browsing, host, loading, back, forward, notice, failure } = browser;
  const [ready, setReady] = useState(false);
  const toolbar = useRef<HTMLElement>(null);

  const navigate = useCallback(async (action: Action | 'layout') => {
    try {
      const toolbarHeight = Math.ceil(toolbar.current?.getBoundingClientRect().height ?? 0);
      await invoke('navigate', { action, toolbarHeight });
    } catch {
      dispatch({ type: 'notice', payload: 'Could not reach the desktop controls. Restart the app.' });
    }
  }, []);

  useEffect(() => {
    if (!browsing || !toolbar.current) return;
    const observer = new ResizeObserver(() => void navigate('layout'));
    observer.observe(toolbar.current, { box: 'border-box' });
    return () => observer.disconnect();
  }, [browsing, navigate]);

  useEffect(() => {
    const handlers = [
      listen<Status>('status', event => dispatch({ type: 'status', payload: event.payload })),
      listen<'site' | 'settings'>('surface', event => dispatch({ type: 'surface', payload: event.payload })),
      listen('started', () => dispatch({ type: 'started' })),
      listen('stopped', () => dispatch({ type: 'stopped' })),
      listen<string>('notice', event => dispatch({ type: 'notice', payload: event.payload })),
      listen<string>('failure', event => dispatch({ type: 'failure', payload: event.payload })),
      listen<Action>('shortcut', event => void navigate(event.payload)),
    ];
    void Promise.all(handlers).then(() => {
      setReady(true);
      return getCurrentWindow().setTitle('Arena Desktop');
    }).catch(() => dispatch({ type: 'notice', payload: 'Desktop events unavailable. Restart the app.' }));
    return () => handlers.forEach(handler => void handler.then(unlisten => unlisten(), () => {}));
  }, [navigate]);

  useEffect(() => {
    if (!notice || !browsing) return;
    const timer = window.setTimeout(() => dispatch({ type: 'dismiss' }), 6000);
    return () => window.clearTimeout(timer);
  }, [notice, browsing]);

  return <>
    <header ref={toolbar} aria-hidden={!browsing}>
      <button title="Home · Alt+Home" aria-label="Home" onClick={() => navigate('home')}>
        <img src="/mark.svg" alt="" width="30" />
      </button>
      <button title="Back · Alt+Left" aria-label="Back" disabled={!back} onClick={() => navigate('back')}>←</button>
      <button title="Forward · Alt+Right" aria-label="Forward" disabled={!forward} onClick={() => navigate('forward')}>→</button>
      <button title={loading ? 'Stop' : 'Reload · Ctrl+R'} aria-label={loading ? 'Stop' : 'Reload'}
        onClick={() => navigate(loading ? 'stop' : 'reload')}>{loading ? '×' : '↻'}</button>
      <div className="address" role="status">
        {loading && <span className="spinner" />}
        <span>{failure || notice || host || (loading ? 'Opening Arena…' : 'No page loaded')}</span>
        {failure && <button onClick={() => navigate('home')}>Retry</button>}
      </div>
      <button className="settings" title="Preferences · Ctrl+," onClick={() => navigate('settings')}>Preferences</button>
    </header>
    <main hidden={browsing}>
      <div className="intro">
        <img width="60" height="60" src="/mark.svg" alt="" />
        <div><h1>Arena Desktop</h1><small>Unofficial Linux client for arena.ai</small></div>
        <button className="primary" disabled={!ready} onClick={() => navigate(returnAction(browser))}>
          {returnAction(browser) === 'resume' ? 'Return to Arena' : 'Open arena.ai'} <Icon name="arrow" />
        </button>
      </div>
      <p className="profile-note"><Icon name="lock" />Sign in on Arena’s website. This device keeps website data until it expires or you clear it.</p>
      {notice && <p role="alert">{notice}</p>}
      <Preferences>
        <details>
          <summary><Icon name="info" />About Arena Desktop<Icon name="chevron" /></summary>
          <p>This project was made possible with the help of Arena.ai and their promotional campaign offering $50 worth of API tokens, which supported its AI-assisted development. However, Arena Desktop is an independent, community-developed project and is not officially supported, sponsored, maintained or endorsed by Arena.ai.</p>
        </details>
      </Preferences>
    </main>
  </>;
}

createRoot(document.getElementById('root')!).render(<App />);
