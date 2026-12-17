export type Action = 'home' | 'back' | 'forward' | 'reload' | 'stop' | 'settings' | 'resume';
export type Status = [host: string, loading: boolean, back: boolean, forward: boolean];
export type BrowserEvent =
  | { type: 'surface'; payload: 'site' | 'settings' }
  | { type: 'status'; payload: Status }
  | { type: 'notice' | 'failure'; payload: string }
  | { type: 'external' | 'unavailable'; payload: string }
  | { type: 'started' | 'stopped' | 'dismiss' };

export const initialBrowser = {
  browsing: false, hasSite: false, host: '', loading: false, back: false, forward: false,
  notice: '', failure: '', external: '',
};

type BrowserState = typeof initialBrowser;

export function transition(state: BrowserState, event: BrowserEvent): BrowserState {
  switch (event.type) {
    case 'surface':
      return Object.assign({}, state, {
        browsing: event.payload === 'site',
        hasSite: state.hasSite || event.payload === 'site',
        notice: '', external: '',
      });
    case 'unavailable':
      return { ...initialBrowser, notice: event.payload };
    case 'external':
      return state.browsing && (!state.external || !event.payload)
        ? { ...state, external: event.payload } : state;
    case 'status':
      return Object.assign({}, state, {
        host: event.payload[0], loading: !state.failure && event.payload[1],
        back: event.payload[2], forward: event.payload[3],
      });
    case 'started':
      return Object.assign({}, state, { loading: true, failure: '', notice: '' });
    case 'stopped':
      return Object.assign({}, state, { loading: false });
    case 'failure':
      return Object.assign({}, state, { failure: event.payload, loading: false, notice: '' });
    case 'notice':
      return Object.assign({}, state, { notice: event.payload });
    case 'dismiss':
      return Object.assign({}, state, { notice: '' });
  }
}

export function returnAction(state: BrowserState): Action {
  return state.hasSite && !state.failure && (state.host || state.loading) ? 'resume' : 'home';
}
