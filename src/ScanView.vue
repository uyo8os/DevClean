<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { NButton, NInput, NEmpty, NRadioGroup, NRadioButton } from 'naive-ui'
import { ScanLine, ShieldCheck, FolderOpen } from 'lucide-vue-next'
import { date, delta, names, size, type Scope } from './format'
import { useApp } from './store'
import FileList from './FileList.vue'
const scope = useRoute().params.scope as Scope
const descriptions = {
  all: '一次分析 Codex 数据和开发工具缓存',
  dev: '检测 Go、Rust、Node.js、PHP、Python、Java 与 .NET 缓存',
  codex: '分析本机 Codex 会话、日志、缓存及工作树，不读取对话正文',
  folder: '输入本地目录或盘符，统计该目录下的文件',
}
const app = useApp()
const result = computed(() => app.data.history.find((s) => s.scope === scope))
const previousPath = computed(() => (scope === 'folder' ? result.value?.roots[0]?.path : undefined))
const path = ref(previousPath.value ?? '')
watch(previousPath, (next, old) => {
  if (!path.value || path.value === old) path.value = next ?? ''
})
const edited = computed(() => !!previousPath.value && path.value !== previousPath.value)
const sort = ref('bytes')
const selected = ref<string | null>(null)
const groups = computed(() =>
  [...(result.value?.groups ?? [])].sort((a, b) =>
    sort.value === 'count' ? b.count - a.count : b.bytes - a.bytes,
  ),
)
function growth(days: number) {
  const now = result.value
  if (!now) return '暂无数据'
  const base = app.data.history.find(
    (v) =>
      v.scope === scope &&
      v.created <= now.created - days * 86400 &&
      v.created > now.created - (days + 1) * 86400,
  )
  return base ? delta(now.bytes - base.bytes) : '暂无数据'
}
function start() {
  selected.value = null
  app.scan(scope, path.value)
}
</script>
<template>
  <header>
    <div>
      <h1>{{ names[scope] }}</h1>
      <p>{{ descriptions[scope] }}</p>
    </div>
    <n-button
      type="primary"
      :disabled="app.busy || (scope === 'folder' && !path.trim())"
      @click="start"
      ><ScanLine />{{ result && !edited ? '重新扫描' : '开始扫描' }}</n-button
    >
  </header>
  <div v-if="scope === 'folder'" class="flex flex-wrap gap-3 mb-5">
    <n-input
      v-model:value="path"
      style="min-width: 260px; flex: 1"
      clearable
      placeholder="例如 D:\Projects"
      :disabled="app.busy"
      @keyup.enter="path.trim() && !app.busy && start()"
    />
    <n-button
      v-for="d in app.data.disks.filter((d) => d.kind !== 5)"
      :key="d.root"
      :disabled="app.busy"
      @click="path = d.root"
      >{{ d.root }}</n-button
    >
  </div>
  <section v-if="!result || edited" class="card empty">
    <n-empty
      :description="
        app.busy && app.scope === scope
          ? '扫描完成后将在这里显示结果'
          : edited
            ? '目录已更改，请开始扫描以查看新结果'
            : '尚无扫描结果，点击右上角开始扫描'
      "
      ><template #icon><FolderOpen :size="42" /></template
    ></n-empty>
    <p><ShieldCheck />只读分析 · 跳过链接、云占位和无权限项目</p>
    <n-button v-if="edited && !app.busy" class="mt-4" @click="path = previousPath ?? ''"
      >返回上次结果</n-button
    >
  </section>
  <template v-else>
    <section class="card">
      <div class="flex items-center gap-4">
        <strong>{{ size(result.bytes) }}</strong><span
          >逻辑大小&ensp;·&ensp;磁盘分配 {{ size(result.allocated) }}&ensp;·&ensp;{{
            result.count.toLocaleString()
          }}
          个文件</span
        >
      </div>
      <p>
        {{ date(result.created) }}&ensp;用时 {{ (result.elapsed / 1000).toFixed(2) }} 秒&ensp;跳过
        {{ result.skipped }} 项&ensp;重复引用 {{ result.duplicates }} 项
      </p>
      <p v-if="scope === 'codex'">
        会话文件 {{ groups.reduce((n, g) => n + g.sessions, 0) }} 个（含归档）&ensp;7 天变化
        {{ growth(7) }}&ensp;30 天变化 {{ growth(30) }}
      </p>
      <details v-if="result.roots.length" class="mt-4">
        <summary>扫描目录（{{ result.roots.length }}）</summary>
        <div class="directory" v-for="r in result.roots" :key="r.path">
          <span class="path">{{ r.path }}</span><b class="ml-auto whitespace-nowrap">{{
            size(r.bytes)
          }}</b>
        </div>
      </details>
      <p v-else>未检测到相关目录，可尝试指定目录扫描。</p>
    </section>
    <template v-if="groups.length">
      <div class="section-title flex items-center justify-between">
        <h2>空间分布</h2>
        <n-radio-group v-model:value="sort" size="small"
          ><n-radio-button value="bytes">按大小</n-radio-button
          ><n-radio-button value="count">按数量</n-radio-button></n-radio-group
        >
      </div>
      <section class="card groups">
        <div class="segments">
          <div
            v-for="(g, i) in groups"
            :key="g.name"
            :title="g.name + ' · ' + size(g.bytes)"
            :style="{
              width: (100 * g.bytes) / (result.bytes || 1) + '%',
              background: 'var(--c' + (i % 6) + ')',
            }"
          ></div>
        </div>
        <div class="group">
          <span>分类</span><span>文件数</span><span>逻辑大小</span><span>磁盘分配</span>
        </div>
        <button
          v-for="(g, i) in groups"
          :key="g.name"
          class="group"
          :class="{ selected: selected === g.name }"
          @click="selected = selected === g.name ? null : g.name"
        >
          <span
            ><i class="dot" :style="{ background: 'var(--c' + (i % 6) + ')' }"></i
            >{{ g.name }}</span
          ><span>{{ g.count.toLocaleString() }}</span
          ><b>{{ size(g.bytes) }}</b
          ><span>{{ size(g.allocated) }}</span>
        </button>
      </section>
      <FileList
        v-if="app.live?.id === result.id"
        :id="result.id"
        :category="selected"
        @reset="selected = null"
      />
      <p v-else class="footnote">已保存分类汇总，重新扫描可查看文件明细。</p>
    </template></template
  >
</template>
