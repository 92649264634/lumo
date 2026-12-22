import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import { themeStore } from './lib/stores/theme.svelte.js';
import { installFrontendErrorLogging } from './lib/services/frontendLog';
import { folderSyncStore } from './lib/stores/folderSync.svelte.js';
import { settingsStore } from './lib/stores/settingsStore.svelte.js';
import { applyPlatformAttr } from './lib/platform';

installFrontendErrorLogging();
applyPlatformAttr();
void settingsStore.init();
void themeStore.init();
void folderSyncStore.init();
const app = mount(App, { target: document.getElementById('app')! });

export default app;
