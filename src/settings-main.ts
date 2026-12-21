import { mount } from 'svelte';
import './app.css';
import SettingsApp from './SettingsApp.svelte';

document.body.classList.add('settings-window');

const app = mount(SettingsApp, { target: document.getElementById('app')! });

export default app;
