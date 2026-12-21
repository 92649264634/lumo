import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import { themeStore } from './lib/stores/theme.svelte.js';
import { installFrontendErrorLogging } from './lib/services/frontendLog';

installFrontendErrorLogging();
void themeStore.init();
const app = mount(App, { target: document.getElementById('app')! });

export default app;
