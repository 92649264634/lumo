import { mount } from 'svelte';
import FormatApp from './FormatApp.svelte';
import './app.css';
import { themeStore } from './lib/stores/theme.svelte.js';
import { installFrontendErrorLogging } from './lib/services/frontendLog';
import { settingsStore } from './lib/stores/settingsStore.svelte.js';
import { applyPlatformAttr } from './lib/platform';

document.body.classList.add('format-window');
installFrontendErrorLogging();
applyPlatformAttr();
void settingsStore.init();
void themeStore.init();
const app = mount(FormatApp, { target: document.getElementById('app')! });

export default app;
