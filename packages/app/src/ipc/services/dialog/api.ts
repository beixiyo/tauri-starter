import { open } from '@tauri-apps/plugin-dialog'

export function pickFolder(title = '选择文件夹') {
  return open({
    directory: true,
    multiple: false,
    title,
  })
}

export function pickFiles(title = '选择文件', extensions?: string[]) {
  return open({
    multiple: true,
    title,
    filters: extensions
      ? [{ name: 'Files', extensions }]
      : undefined,
  })
}
