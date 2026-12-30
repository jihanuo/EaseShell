import { createApp } from 'vue'
import App from './App.vue'
import './theme.css'
import '@xterm/xterm/css/xterm.css'
import './style.css'
import './desktop.css'
createApp(App).mount('#app')
if (navigator.platform.startsWith('Win') && localStorage.getItem('ease-auto-update') === 'yes') {
  setTimeout(() => void import('./updates').then((m) => m.check(true)), 6000)
}
