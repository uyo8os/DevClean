<script setup lang="ts">
import { NRadioButton, NRadioGroup, NButton, NSelect, NPopconfirm } from 'naive-ui'
import { MonitorCog, Cpu, Database, ShieldCheck } from 'lucide-vue-next'
import { useApp } from './store'
import type { Settings } from './format'
const app = useApp()
function change(p: Partial<Settings>) {
  app.save({ ...app.data.settings, ...p })
}
</script>
<template>
  <header>
    <div>
      <h1>设置</h1>
      <p>偏好设置仅保存在此设备上</p>
    </div>
  </header>
  <h2 class="section-title">外观与性能</h2>
  <section class="card prefs">
    <div>
      <MonitorCog />
      <div>
        <b>主题</b>
        <p>更改 DevClean 的外观</p>
      </div>
      <n-radio-group :value="app.data.settings.theme" @update:value="(v) => change({ theme: v })"
        ><n-radio-button value="system">跟随系统</n-radio-button
        ><n-radio-button value="light">浅色</n-radio-button
        ><n-radio-button value="dark">深色</n-radio-button></n-radio-group
      >
    </div>
    <div>
      <Cpu />
      <div>
        <b>扫描线程数</b>
        <p>机械硬盘建议选择 1，下次扫描生效</p>
      </div>
      <n-select
        style="width: 130px"
        :value="app.data.settings.threads"
        :options="Array.from({ length: 8 }, (_, i) => ({ value: i + 1, label: i + 1 + ' 个线程' }))"
        @update:value="(v) => change({ threads: v })"
      />
    </div>
  </section>
  <h2 class="section-title">隐私与数据</h2>
  <section class="card prefs">
    <div>
      <Database />
      <div>
        <b>本地扫描记录</b>
        <p>启动时保留最近 90 天内最多 100 次任务。仅保存目录和分类汇总。</p>
      </div>
      <n-popconfirm @positive-click="app.clear"
        ><template #trigger
          ><n-button :disabled="app.busy || !app.data.history.length">清空记录</n-button></template
        >清空应用内全部扫描记录？此操作无法撤销，不影响扫描过的文件。</n-popconfirm
      >
    </div>
    <div>
      <ShieldCheck />
      <div>
        <b>只读模式</b>
        <p>不上传数据，不自动扫描，不修改扫描对象。</p>
      </div>
    </div>
  </section>
  <p class="footnote">
    DevClean v0.1.0&ensp;·&ensp;{{
      app.data.portable
        ? '便携模式 · 数据保存在程序旁的 DevCleanData'
        : '标准模式 · 数据保存在当前用户的应用数据目录'
    }}
  </p>
</template>
