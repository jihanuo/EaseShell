import { createApp } from 'vue'
import App from './App.vue'
import { enabled, check } from './updates'
import './theme.css'
import './style.css'
import './desktop.css'
createApp(App).mount('#app')
if (navigator.platform.startsWith('Win') && enabled()) {
  setTimeout(() => void check(true), 6000)
}
