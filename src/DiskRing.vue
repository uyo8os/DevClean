<script setup lang="ts">
import { use, init } from 'echarts/core'
import { PieChart } from 'echarts/charts'
import { SVGRenderer } from 'echarts/renderers'
import { onMounted, onUnmounted, ref, watch } from 'vue'
use([PieChart, SVGRenderer])
const props = defineProps<{ value: number }>()
const el = ref<HTMLElement>()
let chart: ReturnType<typeof init> | undefined
function draw() {
  chart?.setOption({
    animation: false,
    color: ['#615ee5', '#b0b5d838'],
    series: [
      {
        type: 'pie',
        radius: ['79%', '97%'],
        silent: true,
        label: { show: false },
        data: [props.value, 100 - props.value],
      },
    ],
  })
}
onMounted(() => {
  chart = init(el.value!, undefined, { renderer: 'svg' })
  draw()
})
watch(() => props.value, draw)
onUnmounted(() => chart?.dispose())
</script>
<template>
  <div class="disk-ring">
    <div ref="el" class="absolute inset-0"></div>
    <strong>{{ value }}<small>%</small></strong>
    <p>已使用</p>
  </div>
</template>
