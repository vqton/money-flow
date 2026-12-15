export interface ClientErrorEvent {
  ts: string;
  kind: 'error' | 'rejection' | 'api';
  message: string;
  requestId?: string;
}

const recentErrors: ClientErrorEvent[] = [];
const MAX_ERRORS = 50;

export function recordClientError(ev: Omit<ClientErrorEvent, 'ts'>): void {
  recentErrors.unshift({ ...ev, ts: new Date().toISOString() });
  if (recentErrors.length > MAX_ERRORS) recentErrors.length = MAX_ERRORS;
}

export function getRecentClientErrors(): ClientErrorEvent[] {
  return [...recentErrors];
}

export function initErrorMonitoring(): void {
  if (typeof window === 'undefined') return;
  window.addEventListener('error', (e) => {
    recordClientError({ kind: 'error', message: e.message || 'Uncaught error' });
  });
  window.addEventListener('unhandledrejection', (e) => {
    const msg = e.reason instanceof Error ? e.reason.message : String(e.reason ?? 'Unhandled rejection');
    recordClientError({ kind: 'rejection', message: msg });
  });
}
