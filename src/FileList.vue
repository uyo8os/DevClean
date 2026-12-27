<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { NButton, NSelect, NDatePicker, NPagination, NVirtualList, NTag } from 'naive-ui'
import { FolderOpen, Copy } from 'lucide-vue-next'
import { type Row, size, date } from './format'
import { useApp } from './store'
const props = defineProps<{ id: number; category: string | null }>()
defineEmits<{ reset: [] }>()
const app = useApp()
const days = ref(0),
  custom = ref<number | null>(null),
  page = ref(1),
  total = ref(0),
  rows = ref<Row[]>([]),
  loading = ref(false)
const options = [0, 7, 15, 30, 60, 90, 180, -1].map((v) => ({
  value: v,
  label: v === 0 ? '全部时间' : v < 0 ? '自定义日期' : v + ' 天以前',
}))
const before = computed(() =>
  days.value > 0
    ? Math.floor(Date.now() / 1000) - days.value * 86400
    : days.value < 0 && custom.value
      ? Math.floor(custom.value / 1000)
      : 253402300799,
)
watch([() => props.id, () => props.category, before], () => (page.value = 1))
watch(
  [() => props.id, () => props.category, before, page],
  async (_, __, cleanup) => {
    let valid = true
    cleanup(() => (valid = false))
    loading.value = true
    rows.value = []
    total.value = 0
    try {
      const res = await invoke<{ count: number; rows: Row[] }>('page', {
        id: props.id,
        category: props.category,
        before: before.value,
        offset: (page.value - 1) * 100,
      })
      if (valid) {
        rows.value = res.rows
        total.value = res.count
      }
    } catch (e) {
      if (valid) app.fail(e)
    } finally {
      if (valid) loading.value = false
    }
  },
  { immediate: true },
)
async function open(r: Row, copy = false) {
  try {
    if (copy) {
      await navigator.clipboard.writeText(r.path)
      app.notice = '已复制完整路径'
    } else await invoke('reveal', { id: props.id, row: r.id })
  } catch (e) {
    app.fail(e)
  }
}
</script>
<template>
  <div class="section-title flex flex-wrap items-center gap-3">
    <h2>文件明细</h2>
    <small>{{ total.toLocaleString() }} 项 · 按逻辑大小降序</small>
    <n-tag v-if="category" closable @close="$emit('reset')">{{ category }}</n-tag>
    <div class="ml-auto flex gap-2">
      <n-date-picker
        v-if="days === -1"
        v-model:value="custom"
        type="date"
        placeholder="此日期以前"
        style="width: 150px"
      /><n-select v-model:value="days" :options style="width: 135px" />
    </div>
  </div>
  <section class="card">
    <n-virtual-list
      v-if="rows.length"
      :key="page"
      :items="rows"
      :item-size="76"
      key-field="id"
      style="max-height: 380px"
    >
      <template #default="{ item }"
        ><div class="file">
          <div class="min-w-0 flex-1">
            <div class="truncate" :title="item.path">{{ item.path }}</div>
            <p>{{ item.category }} · {{ date(item.modified) }}</p>
          </div>
          <div class="text-right">
            <b>{{ size(item.size) }}</b>
            <p>分配 {{ size(item.allocated) }}</p>
          </div>
          <n-button quaternary circle title="复制完整路径" @click="open(item, true)"
            ><Copy
          /></n-button>
          <n-button quaternary circle title="打开所在目录" @click="open(item)"
            ><FolderOpen
          /></n-button></div></template
    ></n-virtual-list>
    <p v-else>{{ loading ? '正在读取…' : '没有符合条件的文件' }}</p>
    <n-pagination
      v-if="total > 100"
      v-model:page="page"
      :item-count="total"
      :page-size="100"
      class="mt-4"
    />
  </section>
</template>
