import { api } from './ipc';

let installed = false;

export function installFrontendErrorLogging(): void {
  if (installed) return;
  installed = true;
  window.addEventListener('error', (event) => {
    const detail = `${event.message} @ ${event.filename}:${event.lineno}:${event.colno}`;
    void api.frontendLog('error', `uncaught: ${detail}`).catch(() => {});
  });
  window.addEventListener('unhandledrejection', (event) => {
    const reason =
      event.reason instanceof Error ? event.reason.stack ?? event.reason.message : String(event.reason);
    void api.frontendLog('error', `unhandled rejection: ${reason}`).catch(() => {});
  });
}
