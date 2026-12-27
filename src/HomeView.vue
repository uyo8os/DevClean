<script setup lang="ts">
import { computed, defineAsyncComponent } from 'vue'
import { NButton, NSkeleton } from 'naive-ui'
import { HardDrive, RefreshCw, ScanLine, ChevronRight, FolderOpen, Clock3 } from 'lucide-vue-next'
import { useRouter } from 'vue-router'
import { size, percent, delta, date, names } from './format'
import { useApp } from './store'
const DiskRing = defineAsyncComponent(() => import('./DiskRing.vue'))
const app = useApp(),
  router = useRouter()
const sys = computed(() => app.data.disks.find((d) => d.system))
const others = computed(() => app.data.disks.filter((d) => !d.system))
function start() {
  router.push('/all')
  app.scan('all')
}
</script>
<template>
  <header>
    <div>
      <h1>首页概览</h1>
      <p>查看本机磁盘空间与最近一次扫描结果</p>
    </div>
    <div class="flex gap-3">
      <n-button title="刷新磁盘信息" :loading="app.loading" @click="app.refresh"
        ><RefreshCw />刷新</n-button
      >
      <n-button type="primary" :disabled="app.busy" @click="start"><ScanLine />开始扫描</n-button>
    </div>
  </header>
  <n-skeleton v-if="app.loading && !app.data.disks.length" height="200px" :sharp="false" />
  <section v-else-if="sys" class="card system">
    <DiskRing :value="percent(sys.total, sys.free)" />
    <div class="flex-1">
      <div class="flex items-center gap-2">
        <HardDrive class="accent" />
        <h2>系统盘 ({{ sys.root.slice(0, 2) }})</h2>
      </div>
      <div class="capacity">
        <strong>{{ size(sys.free) }}</strong> 可用，共 {{ size(sys.total) }}
      </div>
      <div class="flex gap-6">
        <span><i class="dot"></i>已用&ensp;{{ size(sys.total - sys.free) }}</span
        ><span><i class="dot muted"></i>可用&ensp;{{ size(sys.free) }}</span>
      </div>
    </div>
    <div class="changes">
      <p>较上次扫描 · 可用空间</p>
      <h2>{{ app.last?.free != null ? delta(sys.free - app.last.free) : '暂无数据' }}</h2>
      <p class="flex items-center gap-2">
        <Clock3 />{{ app.last ? date(app.last.created) : '尚未扫描' }}
      </p>
    </div>
  </section>
  <section v-else class="card">未能读取系统盘，请刷新重试。</section>
  <template v-if="others.length">
    <h2 class="section-title">
      其他磁盘 <small>{{ others.length }}</small>
    </h2>
    <div class="drives">
      <section v-for="d in others" :key="d.root" class="card drive">
        <div class="flex items-center gap-2">
          <HardDrive /><b
            >{{ d.kind === 2 ? '可移动磁盘' : d.kind === 5 ? '光驱' : '本地磁盘' }} ({{
              d.root.slice(0, 2)
            }})</b
          ><small class="ml-auto">{{ percent(d.total, d.free) }}%</small>
        </div>
        <div class="track"><div :style="{ width: percent(d.total, d.free) + '%' }"></div></div>
        <p>{{ size(d.free) }} 可用，共 {{ size(d.total) }}</p>
      </section>
    </div>
  </template>
  <h2 class="section-title">最近扫描</h2>
  <section v-if="!app.last" class="card first">
    <svg width="134" height="106" viewBox="0 0 134 106" aria-hidden="true">
      <g stroke="#827de5" stroke-width="1.4" stroke-linejoin="round">
        <path fill="#c6c7ff" d="M12 55l43-24 56 26v14L67 96 12 69Z" />
        <path fill="#e0e1ff" d="M12 55l43-24 56 26-44 25Z" />
        <path fill="#a6a4fa" d="M12 34l43-24 56 26v14L67 75 12 48Z" />
        <path fill="#eeeeff" d="M12 34l43-24 56 26-44 25Z" />
        <path d="M21 45l16 8m-16 13 16 8" stroke="white" stroke-width="3" stroke-linecap="round" />
        <circle
          cx="90"
          cy="38"
          r="22"
          fill="#fafaff"
          fill-opacity=".85"
          stroke="#5754ce"
          stroke-width="6"
        />
        <path d="M106 55l17 18" stroke="#5754ce" stroke-width="9" stroke-linecap="round" />
      </g>
    </svg>
    <div>
      <h2>从第一次扫描开始</h2>
      <p>查找 Codex 数据与开发缓存，了解哪些目录占用最多空间。</p>
      <p>仅分析文件信息，不会删除或修改文件。</p>
    </div>
    <router-link class="textlink ml-auto" to="/folder">指定目录 <ChevronRight /></router-link>
  </section>
  <section v-else class="card">
    <div class="flex items-center gap-3">
      <b>{{ names[app.last.scope] }}</b><small
        >{{ date(app.last.created) }} · {{ app.last.count.toLocaleString() }} 个文件 · 逻辑大小
        {{ size(app.last.bytes) }}</small
      ><router-link class="textlink ml-auto" :to="'/' + app.last.scope"
        >查看结果 <ChevronRight
      /></router-link>
    </div>
    <div v-for="r in app.last.roots.slice(0, 4)" :key="r.path" class="directory">
      <FolderOpen /><span class="truncate" :title="r.path">{{ r.path }}</span
      ><b class="ml-auto whitespace-nowrap">{{ size(r.bytes) }}</b>
    </div>
    <p v-if="!app.last.roots.length">未检测到相关目录</p>
  </section>
  <p class="footnote">
    上次清理&ensp;暂无记录&ensp;&ensp; 累计释放&ensp;暂无数据&ensp;·&ensp;当前版本仅支持只读分析
  </p>
</template>
