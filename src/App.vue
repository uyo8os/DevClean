<script setup lang="ts">
import { onMounted, ref, computed, watch } from 'vue'
import { useRoute } from 'vue-router'
import { NConfigProvider, NButton, NAlert, darkTheme, zhCN, dateZhCN, useOsTheme } from 'naive-ui'
import {
  PanelLeft,
  House,
  ScanLine,
  Bot,
  FolderSearch,
  CodeXml,
  Settings,
  ShieldCheck,
  Pause,
  Play,
  Square,
} from 'lucide-vue-next'
import { useApp } from './store'
import { names, size } from './format'
const app = useApp(),
  collapse = ref(false),
  os = useOsTheme()
const dark = computed(() =>
  app.data.settings.theme === 'system' ? os.value === 'dark' : app.data.settings.theme === 'dark',
)
const nav = [
  ['/', '首页概览', House],
  ['/all', '综合扫描', ScanLine],
  ['/codex', 'Codex 专项', Bot],
  ['/dev', '开发环境', CodeXml],
  ['/folder', '指定目录', FolderSearch],
] as const
onMounted(app.refresh)
const main = ref<HTMLElement>()
const route = useRoute()
watch(
  () => route.path,
  () => {
    if (main.value) main.value.scrollTop = 0
  },
)
watch(
  () => app.notice,
  (_, __, cleanup) => {
    const timer = setTimeout(() => (app.notice = ''), 4800)
    cleanup(() => clearTimeout(timer))
  },
)
</script>
<template>
  <n-config-provider
    :theme="dark ? darkTheme : null"
    :locale="zhCN"
    :date-locale="dateZhCN"
    :theme-overrides="{
      common: {
        primaryColor: dark ? '#a7a4ff' : '#5654d9',
        primaryColorHover: dark ? '#bcbaff' : '#6866ea',
        primaryColorPressed: '#4644be',
        borderRadius: '8px',
        fontFamily: 'Segoe UI, Microsoft YaHei UI, sans-serif',
      },
    }"
  >
    <div class="shell" :class="{ dark, 'nav-mini': collapse }">
      <aside>
        <div class="brand">
          <svg viewBox="0 0 64 64" width="34">
            <circle cx="32" cy="32" r="31" fill="#5654db" />
            <path d="M32 14a18 18 0 1 0 18 20" stroke="white" stroke-width="6" fill="none" />
            <circle cx="32" cy="32" r="6" fill="white" />
            <path d="M36 8a20 20 0 0 1 20 20H36Z" fill="#77f1d4" /></svg
          ><b>DevClean</b>
          <button
            :title="collapse ? '展开导航' : '收起导航'"
            :aria-expanded="!collapse"
            aria-controls="navigation"
            class="icon"
            @click="collapse = !collapse"
          >
            <PanelLeft />
          </button>
        </div>
        <nav id="navigation">
          <template v-for="[to, label, icon] in nav" :key="to">
            <small v-if="to === '/all'">空间扫描</small>
            <router-link :to :title="label"
              ><component :is="icon" /><span>{{ label }}</span></router-link
            >
          </template>
        </nav>
        <footer>
          <router-link to="/settings" title="设置"><Settings /><span>设置</span></router-link>
          <div title="只读模式" class="badge">
            <ShieldCheck /><span>只读模式</span><span class="ml-auto">v0.1.0</span>
          </div>
        </footer>
      </aside>
      <main ref="main">
        <n-alert v-if="app.error" type="error" closable class="mb-4" @close="app.error = ''">{{
          app.error
        }}</n-alert>
        <section v-if="app.busy" class="card progress" aria-live="polite">
          <div class="flex flex-wrap items-center gap-2">
            <i class="dot"></i
            ><b
              >{{ names[app.scope] }} ·
              {{
                app.status === 'paused'
                  ? '已暂停'
                  : app.status === 'stopping'
                    ? '正在取消'
                    : '扫描中'
              }}</b
            >
            <span class="ml-auto"
              >{{ app.seconds }} 秒&ensp;{{ app.info?.count.toLocaleString() || 0 }} 个文件&ensp;{{
                size(app.info?.bytes ?? 0)
              }}&ensp;{{
                Math.round((app.info?.count || 0) / Math.max(1, app.seconds))
              }}
              个/秒&ensp;跳过 {{ app.info?.skipped || 0 }}</span
            >
            <n-button
              size="small"
              :disabled="app.status === 'stopping'"
              @click="app.control(app.status === 'paused' ? 'resume' : 'pause')"
              ><Pause v-if="app.status === 'running'" /><Play v-else />{{
                app.status === 'paused' ? '继续' : '暂停'
              }}</n-button
            >
            <n-button
              size="small"
              :disabled="app.status === 'stopping'"
              @click="app.control('cancel')"
              ><Square />取消</n-button
            >
          </div>
          <p class="truncate" :title="app.info?.current">
            {{ app.info?.current || '正在检测本地目录…' }}
          </p>
        </section>
        <router-view :key="$route.path" />
      </main>
      <div v-if="app.notice" class="toast" role="status">{{ app.notice }}</div>
    </div></n-config-provider
  >
</template>
