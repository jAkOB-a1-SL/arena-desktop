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
  const [engine, setEngine] = useState<'starting' | 'ready' | 'failed'>('starting');
  const toolbar = useRef<HTMLElement>(null);

  const navigate = useCallback(async (action: Action | 'layout' | 'init' | 'open' | 'cancel') => {
    if (action === 'init') setEngine('starting');
    try {
      const toolbarHeight = Math.ceil(toolbar.current?.getBoundingClientRect().height ?? 0);
      await invoke('navigate', { action, toolbarHeight });
      if (action === 'open' || action === 'cancel') dispatch({ type: 'external', payload: '' });
    } catch {
      if (action === 'init') setEngine('failed');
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
    if (engine !== 'starting') return;
    const timer = window.setTimeout(() => {
      setEngine('failed');
      dispatch({ type: 'unavailable', payload: 'Browser startup timed out. Retry or restart the app.' });
    }, 30000);
    return () => window.clearTimeout(timer);
  }, [engine]);

  useEffect(() => {
    const handlers = [
      listen('ready', () => {
        setEngine('ready');
        dispatch({ type: 'dismiss' });
        void getCurrentWindow().setTitle('Arena Desktop').catch(() =>
          dispatch({ type: 'notice', payload: 'Cannot set the window title.' }));
      }),
      listen<string>('unavailable', event => {
        setEngine('failed');
        dispatch({ type: 'unavailable', payload: event.payload });
      }),
      listen<string>('external', event => dispatch({ type: 'external', payload: event.payload })),
      listen<Status>('status', event => dispatch({ type: 'status', payload: event.payload })),
      listen<'site' | 'settings'>('surface', event => dispatch({ type: 'surface', payload: event.payload })),
      listen('started', () => dispatch({ type: 'started' })),
      listen('stopped', () => dispatch({ type: 'stopped' })),
      listen<string>('notice', event => dispatch({ type: 'notice', payload: event.payload })),
      listen<string>('failure', event => dispatch({ type: 'failure', payload: event.payload })),
      listen<Action>('shortcut', event => void navigate(event.payload)),
    ];
    void Promise.all(handlers).then(() => navigate('init')).catch(() => {
      setEngine('failed');
      dispatch({ type: 'notice', payload: 'Desktop events unavailable. Restart the app.' });
    });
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
      {browser.external ? <div className="address" role="alert">
        <span title={browser.external}>Open <bdi>{browser.external}</bdi> in your browser?</span>
        <button onClick={() => navigate('cancel')}>Cancel</button>
        <button onClick={() => navigate('open')}>Open ↗</button>
      </div> : <div className="address" role="status">
        {loading && <span className="spinner" />}
        <span>{failure || notice || host || (loading ? 'Opening Arena…' : 'No page loaded')}</span>
        {failure && <button onClick={() => navigate('home')}>Retry</button>}
      </div>}
      <button className="settings" title="Preferences · Ctrl+," onClick={() => navigate('settings')}>Preferences</button>
    </header>
    <main hidden={browsing}>
      <div className="intro">
        <img width="60" height="60" src="/mark.svg" alt="" />
        <div><h1>Arena Desktop</h1><small>Unofficial desktop client for arena.ai</small></div>
        <button className="primary" disabled={engine === 'starting'}
          onClick={() => navigate(engine === 'failed' ? 'init' : returnAction(browser))}>
          {engine === 'starting' ? 'Starting browser…' : engine === 'failed' ? 'Retry browser' :
            returnAction(browser) === 'resume' ? 'Return to Arena' : 'Open arena.ai'} <Icon name="arrow" />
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
