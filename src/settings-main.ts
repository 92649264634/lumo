import { mount } from 'svelte';
import './app.css';
import SettingsApp from './SettingsApp.svelte';
import { themeStore } from './lib/stores/theme.svelte.js';
import { settingsStore } from './lib/stores/settingsStore.svelte.js';
import { installFrontendErrorLogging } from './lib/services/frontendLog';
import { applyPlatformAttr } from './lib/platform';

installFrontendErrorLogging();
applyPlatformAttr();
void settingsStore.init();
void themeStore.init();
document.body.classList.add('settings-window');
const app = mount(SettingsApp, { target: document.getElementById('app')! });

export default app;
