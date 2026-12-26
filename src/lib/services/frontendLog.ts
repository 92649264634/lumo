import { api } from './ipc';

let installed = false;

export type FrontendLogLevel = 'info' | 'warn' | 'error';

export function logFrontend(level: FrontendLogLevel, message: string): void {
  void api.frontendLog(level, message).catch(() => {});
}

export function installFrontendErrorLogging(): void {
  if (installed) return;
  installed = true;
  window.addEventListener('error', (event) => {
    const detail = `${event.message} @ ${event.filename}:${event.lineno}:${event.colno}`;
    logFrontend('error', `uncaught: ${detail}`);
  });
  window.addEventListener('unhandledrejection', (event) => {
    const reason =
      event.reason instanceof Error ? event.reason.stack ?? event.reason.message : String(event.reason);
    logFrontend('error', `unhandled rejection: ${reason}`);
  });
}
