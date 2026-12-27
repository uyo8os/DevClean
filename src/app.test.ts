// @vitest-environment jsdom
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { mount } from '@vue/test-utils'
import { invoke } from '@tauri-apps/api/core'
import { useApp } from './store'
import { size, delta, percent } from './format'
import ScanView from './ScanView.vue'
import SettingsView from './SettingsView.vue'
vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))
const route = vi.hoisted(() => ({ params: { scope: 'codex' } }))
vi.mock('vue-router', () => ({ useRoute: () => route }))
describe('只读客户端', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    route.params.scope = 'codex'
    vi.resetAllMocks()
  })
  it('磁盘百分比和二进制单位', () => {
    expect(size(0)).toBe('0 B')
    expect(size(null)).toBe('—')
    expect(size(1024 ** 3)).toBe('1 GiB')
    expect(delta(-1024)).toBe('-1 KiB')
    expect(percent(4, 1)).toBe(75)
    expect(percent(0, 0)).toBe(0)
  })
  it('空状态、范围和无删除入口', () => {
    const wrapper = mount(ScanView)
    expect(wrapper.text()).toContain('尚无扫描结果')
    expect(wrapper.text()).toContain('不读取对话正文')
    expect(wrapper.findAll('button').map((b) => b.text())).toEqual(['开始扫描'])
    wrapper.unmount()
  })
  it('设置页禁止空历史清空', () => {
    const view = mount(SettingsView)
    expect(view.text()).toContain('只读模式')
    expect(view.get('button').attributes('disabled')).toBeDefined()
    view.unmount()
  })
  it('处理失败并恢复', async () => {
    vi.mocked(invoke).mockRejectedValueOnce('目录不可访问')
    const app = useApp()
    await app.scan('folder', 'invalid')
    expect(app.busy).toBe(false)
    expect(app.error).toBe('目录不可访问')
    expect(app.last).toBeUndefined()
  })
  it('暂停、继续、取消，不保留部分结果', async () => {
    let stop!: (s: string) => void
    vi.mocked(invoke).mockImplementationOnce(
      () =>
        new Promise((_, reject) => {
          stop = reject
        }),
    )
    const app = useApp()
    const work = app.scan('all')
    expect(app.busy).toBe(true)
    await app.control('pause')
    expect(app.status).toBe('paused')
    await app.control('resume')
    expect(app.status).toBe('running')
    await app.control('cancel')
    stop('已取消扫描')
    await work
    expect(app.status).toBe('idle')
    expect(app.notice).toContain('取消')
    expect(app.last).toBeUndefined()
  })
})

it('按类别筛选明细，再次选择恢复全部', async () => {
  setActivePinia(createPinia())
  const app = useApp()
  const groups = ['Codex · 日志', 'Codex · 其他数据'].map((name, i) => ({
    name,
    count: i + 1,
    sessions: 0,
    bytes: 8 - i,
    allocated: 8,
  }))
  const result = {
    id: 1,
    scope: 'codex' as const,
    created: 1,
    elapsed: 20,
    free: null,
    allocated: 16,
    count: 3,
    bytes: 15,
    skipped: 0,
    duplicates: 0,
    groups,
    roots: [{ path: 'fixture', bytes: 15 }],
  }
  app.data.history = [result]
  app.live = result
  vi.mocked(invoke).mockResolvedValue({ count: 0, rows: [] })
  const view = mount(ScanView)
  const first = view.get('button.group')
  await first.trigger('click')
  expect(vi.mocked(invoke)).toHaveBeenLastCalledWith(
    'page',
    expect.objectContaining({ category: groups[0].name, id: 1 }),
  )
  await first.trigger('click')
  expect(vi.mocked(invoke)).toHaveBeenLastCalledWith(
    'page',
    expect.objectContaining({ category: null }),
  )
  view.unmount()
})

it('修改扫描目录时不混用之前的结果，可返回原目录', async () => {
  setActivePinia(createPinia())
  route.params.scope = 'folder'
  const app = useApp()
  app.data.history = [
    {
      id: 3,
      scope: 'folder',
      created: 1,
      elapsed: 200,
      free: null,
      allocated: 32,
      count: 1,
      bytes: 32,
      skipped: 0,
      duplicates: 0,
      groups: [],
      roots: [{ path: 'D:\\fixture', bytes: 32 }],
    },
  ]
  const view = mount(ScanView)
  const input = view.get('input')
  expect(input.element.value).toBe('D:\\fixture')
  await input.setValue('D:\\other')
  expect(view.text()).toContain('目录已更改')
  expect(view.text()).not.toContain('逻辑大小')
  const back = view.findAll('button').find((b) => b.text() === '返回上次结果')
  await back!.trigger('click')
  expect(input.element.value).toBe('D:\\fixture')
  expect(view.text()).toContain('逻辑大小')
  view.unmount()
  route.params.scope = 'codex'
})

it('先发出的概览请求不能覆盖较新的结果', async () => {
  setActivePinia(createPinia())
  const app = useApp()
  let resolveOld!: (v: typeof app.data) => void
  vi.mocked(invoke).mockImplementationOnce(() => new Promise((resolve) => (resolveOld = resolve)))
  const earlier = app.refresh()
  const baseline = { ...app.data }
  vi.mocked(invoke).mockResolvedValueOnce({ ...baseline, portable: true })
  await app.refresh()
  resolveOld(baseline)
  await earlier
  expect(app.data.portable).toBe(true)
})
