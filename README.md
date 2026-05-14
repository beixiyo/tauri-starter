# Music

Tauri 2 + React 19 + TypeScript + Vite 8 monorepo 桌面应用

## 技术栈

| 层 | 技术 |
|---|---|
| 桌面壳 | Tauri 2（Rust） |
| 前端框架 | React 19 |
| 构建 | Vite 8（Rolldown） |
| 样式 | TailwindCSS 4 |
| 类型生成 | tauri-specta（Rust → TypeScript 自动绑定） |
| 包管理 | pnpm workspace |

## 项目结构

```
music/
├── packages/
│   ├── app/            # React 前端应用
│   │   ├── src/
│   │   │   ├── ipc/    # Tauri IPC 层（bindings.ts 自动生成）
│   │   │   └── App.tsx
│   │   ├── vite.config.ts
│   │   └── index.html
│   ├── desktop/        # Tauri 桌面端（Rust）
│   │   ├── src/
│   │   │   ├── lib.rs  # Tauri 入口 + specta 导出
│   │   │   └── scan.rs # 文件扫描命令
│   │   ├── Cargo.toml
│   │   └── tauri.conf.json
│   ├── utils/          # 共享工具函数
│   ├── hooks/          # 共享 React Hooks
│   └── comps/          # 共享组件库
├── tsconfig.base.json  # 共享 TS 配置
├── pnpm-workspace.yaml
└── package.json
```

## 快速开始

### 环境要求

- **Node.js** 20.19+ / 22.12+
- **pnpm** 10+
- **Rust** 1.77+（`rustup` 安装即可）
- **系统依赖**（Linux）：`webkit2gtk-4.1` `libappindicator-gtk3` `librsvg`

### 安装

```bash
pnpm install
```

### 开发

```bash
# 启动桌面端（Tauri + Vite dev server）
pnpm dev

# 仅启动 Web 端（浏览器）
pnpm dev:web
```

### 构建

```bash
# 构建前端
pnpm build

# 构建桌面安装包（deb / rpm）
pnpm build:desktop

# 构建子包
pnpm build:libs
```

## IPC 类型自动生成

使用 **tauri-specta** 实现 Rust → TypeScript 类型自动绑定，写一次 Rust 即可：

### 1. Rust 端定义

```rust
#[derive(Serialize, specta::Type)]
pub struct AudioFile {
    pub path: String,
    pub name: String,
}

#[tauri::command]
#[specta::specta]
pub fn scan_music_dir(path: String) -> Result<ScanResult, String> {
    // ...
}
```

### 2. 注册命令

```rust
// lib.rs
let builder = Builder::<tauri::Wry>::new()
    .commands(collect_commands![scan::scan_music_dir]);
```

### 3. 自动生成

运行 `pnpm dev` 时自动生成 `packages/app/src/ipc/bindings.ts`：

```ts
// 自动生成的类型和函数，无需手写
export type AudioFile = { path: string; name: string }
export const commands = {
  async scanMusicDir(path: string): Promise<Result<ScanResult, string>> { ... }
}
```

### 4. 前端使用

```ts
import { scanMusicDir, pickFolder } from '@/ipc'

const folder = await pickFolder()
if (folder) {
  const result = await scanMusicDir(folder)
  // result 类型完全自动推导
}
```

**新增命令只需 2 步**：Rust 加 `#[specta::specta]` + 注册到 `collect_commands![]`，跑一次 dev 即可。

## 子包说明

### utils

通用工具函数，无框架依赖。

| 模块 | 内容 |
|------|------|
| `cn` | TailwindCSS 类名合并（clsx + tailwind-merge） |
| `is` | 类型守卫（isString、isNumber、isNullish 等） |
| `format` | 格式化（formatBytes、formatDuration、formatDate） |
| `debounce` | 防抖 / 节流函数（带 cancel） |

### hooks

React Hooks 库。

| Hook | 说明 |
|------|------|
| `useLatestCallback` | 替代 useCallback，引用稳定，永远调最新逻辑 |
| `useGetState` | useState 增强，`setState.getLatest()` 解决闭包陷阱 |
| `useLatestRef` | 始终指向最新值的 ref |
| `onMounted` / `onUnmounted` | 生命周期（支持 async） |
| `useUpdateEffect` | 跳过首次渲染的 effect |
| `useDebounceState` | 防抖 state |
| `useDebounceFn` / `useThrottleFn` | 防抖 / 节流函数 hook（自动 cancel） |
| `useLocalStorage` | 持久化到 localStorage 的 useState |

### comps

React 组件库，TailwindCSS 样式，支持 `className` / `style` 透传。

| 组件 | 说明 |
|------|------|
| `Button` | 按钮（variant: default / secondary / ghost / danger，size: sm / md / lg） |

## 命令一览

| 命令 | 说明 |
|------|------|
| `pnpm dev` | 启动桌面端 |
| `pnpm dev:web` | 启动 Web 端 |
| `pnpm build` | 构建前端 |
| `pnpm build:desktop` | 构建桌面安装包 |
| `pnpm build:libs` | 构建 utils / hooks / comps |
| `pnpm build:utils` | 构建 utils |
| `pnpm build:hooks` | 构建 hooks |
| `pnpm build:comps` | 构建 comps |
| `pnpm preview` | 预览前端构建产物 |
