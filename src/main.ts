import { createApp } from 'vue'
import { createPinia } from 'pinia'
import { createRouter, createWebHashHistory } from 'vue-router'
import App from './App.vue'
import HomeView from './HomeView.vue'
const ScanView = () => import('./ScanView.vue')
const SettingsView = () => import('./SettingsView.vue')
import './style.css'
const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: '/', component: HomeView },
    { path: '/:scope(all|dev|codex|folder)', component: ScanView },
    { path: '/settings', component: SettingsView },
  ],
})
createApp(App).use(createPinia()).use(router).mount('#app')
