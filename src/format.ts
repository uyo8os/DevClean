export function size(bytes: number | null | undefined) {
  if (bytes == null) return '—'
  const i = Math.min(5, Math.max(0, Math.floor(Math.log2(Math.abs(bytes) || 1) / 10)))
  return (
    Number((bytes / 1024 ** i).toFixed(i ? 2 : 0)).toLocaleString('zh-CN') +
    ' ' +
    ['B', 'KiB', 'MiB', 'GiB', 'TiB', 'PiB'][i]
  )
}
export function delta(bytes: number) {
  return (bytes > 0 ? '+' : '') + size(bytes)
}
export function date(s: number) {
  return new Date(s * 1000).toLocaleString('zh-CN', { hour12: false })
}
export function percent(total: number, free: number) {
  return total > 0 ? Math.min(100, Math.max(0, Math.round((1 - free / total) * 1000) / 10)) : 0
}
export const names = { all: '综合扫描', codex: 'Codex 专项', dev: '开发环境', folder: '指定目录' }
export type Scope = keyof typeof names
export type Settings = { theme: 'light' | 'dark' | 'system'; threads: number }
export type Disk = { root: string; system: boolean; total: number; free: number; kind: number }
export type Stats = { bytes: number; count: number; skipped: number; duplicates: number }
export type Summary = Stats & {
  id: number
  scope: Scope
  created: number
  elapsed: number
  free: number | null
  allocated: number | null
  groups: {
    name: string
    bytes: number
    count: number
    allocated: number | null
    sessions: number
  }[]
  roots: { path: string; bytes: number }[]
}
export type Row = {
  id: number
  path: string
  size: number
  category: string
  allocated: number | null
  modified: number
}
export type Overview = { disks: Disk[]; settings: Settings; history: Summary[]; portable: boolean }
