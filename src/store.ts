import { ref, computed } from 'vue'
import { defineStore } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import type { Overview, Settings, Scope, Summary, Stats } from './format'
export const useApp = defineStore('app', () => {
  const data = ref<Overview>({
    disks: [],
    settings: { theme: 'system', threads: 2 },
    history: [],
    portable: false,
  })
  const last = computed(() => data.value.history[0])
  const live = ref<Summary>()
  const status = ref<'idle' | 'running' | 'paused' | 'stopping'>('idle')
  const busy = computed(() => status.value !== 'idle')
  const scope = ref<Scope>('all')
  const seconds = ref(0)
  const info = ref<Stats & { current: string }>()
  const error = ref(''),
    notice = ref(''),
    loading = ref(false)
  function fail(e: unknown) {
    error.value = typeof e === 'string' ? e : '无法连接桌面服务，请在 DevClean 客户端内重试。'
  }
  let requestId = 0,
    settingsVersion = 0
  async function refresh() {
    const id = ++requestId,
      version = settingsVersion
    loading.value = true
    error.value = ''
    try {
      const next = await invoke<Overview>('overview')
      if (id === requestId) {
        if (version !== settingsVersion) next.settings = data.value.settings
        data.value = next
      }
    } catch (e) {
      if (id === requestId) fail(e)
    } finally {
      if (id === requestId) loading.value = false
    }
  }
  async function save(settings: Settings) {
    try {
      await invoke('save_settings', { settings })
      settingsVersion++
      data.value.settings = settings
      notice.value = '偏好设置已保存'
    } catch (e) {
      fail(e)
    }
  }
  async function clear() {
    try {
      await invoke('clear_history')
      requestId++
      loading.value = false
      live.value = undefined
      data.value.history = []
      notice.value = '已清空本机扫描记录'
    } catch (e) {
      fail(e)
    }
  }
  async function scan(mode: Scope, path?: string) {
    if (busy.value) return
    scope.value = mode
    status.value = 'running'
    info.value = undefined
    seconds.value = 0
    error.value = notice.value = ''
    const start = performance.now()
    let pending = false,
      polling = true
    const timer = setInterval(async () => {
      seconds.value = Math.floor((performance.now() - start) / 1000)
      if (pending) return
      pending = true
      try {
        const snapshot = await invoke<Stats & { current: string }>('progress')
        if (polling) info.value = snapshot
      } catch (e) {
        if (polling) fail(e)
      } finally {
        pending = false
      }
    }, 200)
    try {
      live.value = await invoke<Summary>('scan', { scope: mode, path: path || null })
      polling = false
      clearInterval(timer)
      data.value.history.unshift(live.value)
      void refresh()
      notice.value = live.value.roots.length
        ? '扫描完成 · 明细仅保留至下一次成功扫描或关闭应用'
        : '没有检测到可访问的相关目录'
    } catch (e) {
      if (e === '已取消扫描') notice.value = '扫描已取消，未保存不完整结果'
      else fail(e)
    } finally {
      polling = false
      clearInterval(timer)
      status.value = 'idle'
    }
  }
  async function control(action: 'pause' | 'resume' | 'cancel') {
    try {
      await invoke('control', { action })
      if (busy.value)
        status.value = action === 'pause' ? 'paused' : action === 'resume' ? 'running' : 'stopping'
    } catch (e) {
      fail(e)
    }
  }
  return {
    data,
    status,
    scope,
    seconds,
    info,
    live,
    error,
    notice,
    loading,
    last,
    busy,
    refresh,
    save,
    scan,
    control,
    clear,
    fail,
  }
})
