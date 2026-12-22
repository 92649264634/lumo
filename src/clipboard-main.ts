import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import { themeStore } from './lib/stores/theme.svelte.js';
import { installFrontendErrorLogging } from './lib/services/frontendLog';
import { settingsStore } from './lib/stores/settingsStore.svelte.js';
import { applyPlatformAttr } from './lib/platform';

installFrontendErrorLogging();
applyPlatformAttr();
void settingsStore.init();
void themeStore.init();
const app = mount(App, {
  target: document.getElementById('app')!,
  props: { mode: 'clipboard' },
});

export default app;
