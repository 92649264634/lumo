import { mount } from 'svelte';
import './app.css';
import SettingsApp from './SettingsApp.svelte';
import { themeStore } from './lib/stores/theme.svelte.js';
import { installFrontendErrorLogging } from './lib/services/frontendLog';

installFrontendErrorLogging();
void themeStore.init();
document.body.classList.add('settings-window');
const app = mount(SettingsApp, { target: document.getElementById('app')! });

export default app;
