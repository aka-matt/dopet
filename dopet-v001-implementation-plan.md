# dopet v1 详细实施方案

> 技术栈：Tauri 2 + React + TypeScript + Rust  
> 首发平台：Windows 10 及以上  
> 文档版本：1.0  
> 软件版本：0.0.1

---

## 1. 文档目的

本文档用于指导 `dopet` 第一个可发布版本的设计、开发、测试和交付。

`dopet` v0.0.1 是一个运行于 Windows 桌面最上层的轻量悬浮应用。界面主体使用 React 渲染，通过 `react-type-animation` 显示一条从本地固定列表中随机选择的 greeting。首版不与用户进行直接交互，不读取鼠标、键盘、摄像头或麦克风，也不访问网络。

方案同时为后续版本预留以下扩展能力：

- 鼠标与键盘交互；
- 全局快捷键；
- 摄像头和麦克风；
- 本地数据持久化；
- 外部 HTTP API；
- WebSocket、SSE 等流式连接；
- AI API 和流式对话；
- 多窗口；
- Windows、macOS、Linux，以及潜在移动平台迁移；
- 多个开发者或多个 AI coding agent 按模块独立开发。

本文档的核心原则是：

> 首版只实现必需功能，但从第一天就明确模块边界、依赖方向和平台隔离方式。

---

## 2. v0.0.1 产品定义

### 2.1 用户看到的行为

启动 `dopet` 后：

1. 应用在桌面右下区域出现；
2. 窗口没有标题栏、边框和普通背景；
3. 窗口保持在普通应用窗口之上；
4. 窗口不抢占键盘焦点；
5. 用户可按住窗口可见区域拖拽，把窗口移动到任意位置；
6. 应用从本地 greeting 列表中随机选择一条文本；
7. `react-type-animation` 以打字机动画显示该文本；
8. 文本完成后保持显示，直到应用退出；
9. 应用不请求网络、摄像头、麦克风、键盘或其他敏感权限；
10. 用户可通过系统托盘退出或隐藏应用，避免出现“无法关闭”的程序。

### 2.2 v0.0.1 明确不做

- 不根据时间自动切换 greeting；
- 除"拖拽可见区域移动窗口"外，不接受点击、悬停或键盘输入；
- 不显示聊天输入框；
- 不调用任何外部 API；
- 不接入 AI；
- 不开机启动；
- 不自动更新；
- 不存储用户隐私数据；
- 不读取剪贴板；
- 不监听全局鼠标或键盘；
- 不启用摄像头和麦克风；
- 不实现账号系统；
- 不实现插件市场；
- 不实现真 3D 或游戏物理；
- 不创建复杂状态管理体系。

### 2.3 v0.0.1 验收标准

满足以下条件即可认为 v0.0.1 完成：

- Windows 10 和 Windows 11 可正常安装、启动和退出；
- greeting 窗口透明、无边框、始终置顶；
- 窗口不会拦截鼠标；
- 窗口启动时不抢占当前应用焦点；
- 每次启动随机显示一条本地 greeting；
- greeting 动画只执行一次，结束后保持；
- 没有浏览器默认滚动条、选中文本、右键菜单或白色闪烁；
- 托盘菜单至少提供“显示/隐藏”和“退出”；
- 前端单元测试、Rust 单元测试和 Windows 构建检查通过；
- 发布构建中不出现额外控制台窗口；
- 代码目录符合本文规定的模块边界；
- v0.0.1 capabilities 未授予网络、文件系统、麦克风、摄像头或 shell 权限。

---

## 3. 架构决策摘要

### ADR-001：采用模块化单体，不采用微服务

v0.0.1 是单机桌面应用。使用微服务、多个本地进程或独立后台 daemon 会显著增加安装、调试、通信和更新成本。

采用“模块化单体”：

- 一个 Tauri 应用进程；
- 一个 React 前端；
- 一个 Rust 后端；
- 模块之间通过明确接口通信；
- 将来确有必要时再把云服务、AI 网关或本地模型进程拆分出去。

### ADR-002：React 负责展示，Rust 负责系统能力

职责划分：

| 层 | 主要职责 |
|---|---|
| React / TypeScript | UI、动画、展示状态、交互状态、视图编排 |
| Rust Core | 业务规则、应用服务、领域模型、跨平台接口 |
| Rust Platform | 窗口、托盘、系统路径、网络、权限、媒体等平台实现 |
| Tauri Composition Root | 初始化插件、注册命令、组装依赖、生命周期管理 |

前端不得直接散落调用 Tauri API。所有 Tauri 调用统一通过 `platform/tauri` 适配层。

### ADR-003：v0.0.1 不引入通用状态管理库

v0.0.1 仅有一个 greeting 展示状态，React 自带状态即可。

后续出现以下情况时再引入 Zustand：

- 多窗口共享状态；
- 宠物动作、情绪、会话和媒体状态同时存在；
- 多个 feature 需要订阅同一业务状态；
- 本地状态恢复或事件总线变复杂。

不在 v0.0.1 引入 Redux。

### ADR-004：外部网络默认从 Rust 或服务端发起

将来的网络访问分为两类：

1. **公开、无密钥、低风险 API**：可通过 Tauri HTTP 插件或 Rust HTTP 客户端访问；
2. **AI API、付费 API、供应商密钥**：优先通过自有后端网关访问。

任何供应商主密钥都不能安全地永久隐藏在桌面客户端中。即使放在 Rust 二进制中，也只能提高提取门槛，不能形成真正的密钥保护。

### ADR-005：平台相关代码必须隔离

Windows 特有代码只能放在：

```text
src-tauri/src/platform/windows/
```

或独立的 Windows feature-gated crate 中。

业务模块不得直接引用 Win32 类型、句柄或宏。

### ADR-006：使用工作区结构，但保持首版依赖最少

采用 pnpm workspace 和 Cargo workspace，为模块化开发提供边界。

首版只实际实现：

- greeting；
- window shell；
- lifecycle；
- tray；
- shared contracts。

网络、AI、输入和媒体模块只保留架构文档和接口设计，不创建大量无实现的占位代码。

---

## 4. 推荐技术栈

### 4.1 生产技术

| 类别 | 选择 |
|---|---|
| 桌面容器 | Tauri 2 |
| Web UI | React |
| 前端语言 | TypeScript，开启 strict |
| 构建工具 | Vite |
| 包管理 | pnpm |
| 打字动画 | react-type-animation |
| 原生语言 | Rust stable，MSVC toolchain |
| Windows WebView | Microsoft Edge WebView2 |
| 序列化 | serde / serde_json |
| 日志 | Rust `tracing` 或 Tauri logging plugin，后续启用 |
| 测试 | Vitest、React Testing Library、Cargo test |
| 格式化 | Prettier、rustfmt |
| 静态检查 | ESLint、TypeScript、Clippy |
| CI | GitHub Actions Windows runner |
| 安装包 | Tauri NSIS 为首选，MSI 可作为补充 |

### 4.2 版本管理策略

不要在实施方案中永久锁死具体小版本。初始化时使用当日稳定版本，并将最终解析版本提交到 lockfile。

必须提交：

```text
pnpm-lock.yaml
Cargo.lock
```

必须增加：

```text
rust-toolchain.toml
package.json 中的 packageManager 字段
```

建议：

- Node 使用当前 LTS 主版本；
- Rust 使用 stable-msvc；
- Tauri JS 包、Rust crate 和 CLI 保持同一兼容代际；
- 每月集中升级依赖，不允许 coding agent 随意升级主版本；
- React、Tauri、WebView 相关升级必须经过 Windows 冒烟测试。

---

## 5. 开发环境

### 5.1 Windows 前置条件

开发机需要：

- Windows 10 1803 或更高版本；
- Microsoft C++ Build Tools；
- “Desktop development with C++”工作负载；
- Microsoft Edge WebView2 Runtime；
- Rust stable MSVC toolchain；
- Node.js LTS；
- pnpm；
- Git。

Tauri 在 Windows 上使用 WebView2 渲染内容。Windows 10 较新版本通常已经安装 WebView2，但仍应在安装包策略中考虑运行时缺失情况。

### 5.2 推荐初始化流程

在仓库根目录初始化：

```powershell
corepack enable
pnpm create tauri-app
```

交互选择：

```text
Project name: dopet
Identifier: com.dopet.app
Frontend language: TypeScript
Package manager: pnpm
UI template: React
UI flavor: TypeScript
```

如果脚手架默认生成单目录结构，完成初始化后再按本文的 workspace 目录重构，不建议在脚手架运行前手工拼装所有配置。

### 5.3 工具链文件

`rust-toolchain.toml`：

```toml
[toolchain]
channel = "stable"
profile = "minimal"
components = ["rustfmt", "clippy"]
```

根目录 `package.json` 应包含：

```json
{
  "name": "dopet-workspace",
  "private": true,
  "packageManager": "pnpm@<初始化时的稳定版本>",
  "scripts": {
    "dev": "pnpm --filter @dopet/desktop tauri dev",
    "build": "pnpm --filter @dopet/desktop tauri build",
    "check": "pnpm lint && pnpm typecheck && pnpm test",
    "lint": "pnpm -r lint",
    "typecheck": "pnpm -r typecheck",
    "test": "pnpm -r test"
  }
}
```

---

## 6. 推荐仓库结构

```text
dopet/
├─ apps/
│  └─ desktop/
│     ├─ index.html
│     ├─ package.json
│     ├─ tsconfig.json
│     ├─ vite.config.ts
│     ├─ public/
│     ├─ src/
│     │  ├─ app/
│     │  │  ├─ App.tsx
│     │  │  ├─ AppProviders.tsx
│     │  │  ├─ bootstrap.ts
│     │  │  └─ styles/
│     │  │     ├─ reset.css
│     │  │     ├─ tokens.css
│     │  │     └─ global.css
│     │  ├─ modules/
│     │  │  ├─ greeting/
│     │  │  │  ├─ components/
│     │  │  │  │  └─ GreetingTypewriter.tsx
│     │  │  │  ├─ domain/
│     │  │  │  │  ├─ greeting.ts
│     │  │  │  │  └─ selectGreeting.ts
│     │  │  │  ├─ data/
│     │  │  │  │  └─ greetings.zh-CN.json
│     │  │  │  ├─ hooks/
│     │  │  │  │  └─ useGreeting.ts
│     │  │  │  ├─ tests/
│     │  │  │  └─ index.ts
│     │  │  └─ window-shell/
│     │  │     ├─ components/
│     │  │     │  └─ FloatingSurface.tsx
│     │  │     ├─ styles/
│     │  │     └─ index.ts
│     │  ├─ platform/
│     │  │  └─ tauri/
│     │  │     ├─ lifecycleClient.ts
│     │  │     ├─ windowClient.ts
│     │  │     ├─ invokeClient.ts
│     │  │     └─ index.ts
│     │  ├─ shared/
│     │  │  ├─ config/
│     │  │  ├─ errors/
│     │  │  ├─ types/
│     │  │  ├─ utils/
│     │  │  └─ test/
│     │  └─ main.tsx
│     └─ src-tauri/
│        ├─ Cargo.toml
│        ├─ build.rs
│        ├─ tauri.conf.json
│        ├─ tauri.windows.conf.json
│        ├─ capabilities/
│        │  └─ main.json
│        ├─ icons/
│        └─ src/
│           ├─ main.rs
│           ├─ lib.rs
│           ├─ bootstrap/
│           │  ├─ mod.rs
│           │  ├─ plugins.rs
│           │  └─ state.rs
│           ├─ commands/
│           │  ├─ mod.rs
│           │  └─ lifecycle_commands.rs
│           ├─ modules/
│           │  ├─ lifecycle/
│           │  │  ├─ mod.rs
│           │  │  └─ service.rs
│           │  ├─ tray/
│           │  │  ├─ mod.rs
│           │  │  └─ menu.rs
│           │  └─ window/
│           │     ├─ mod.rs
│           │     ├─ placement.rs
│           │     └─ service.rs
│           └─ platform/
│              ├─ mod.rs
│              ├─ portable/
│              │  └─ mod.rs
│              └─ windows/
│                 ├─ mod.rs
│                 ├─ window_ext.rs
│                 └─ work_area.rs
├─ packages/
│  ├─ contracts/
│  │  ├─ package.json
│  │  └─ src/
│  │     ├─ events.ts
│  │     ├─ commands.ts
│  │     └─ index.ts
│  └─ config/
│     ├─ eslint/
│     ├─ typescript/
│     └─ prettier/
├─ crates/
│  ├─ dopet-core/
│  │  ├─ Cargo.toml
│  │  └─ src/
│  │     ├─ lib.rs
│  │     ├─ error.rs
│  │     └─ ports/
│  │        ├─ mod.rs
│  │        ├─ input.rs
│  │        ├─ media.rs
│  │        ├─ network.rs
│  │        └─ window.rs
│  └─ dopet-contracts/
│     ├─ Cargo.toml
│     └─ src/
│        ├─ lib.rs
│        ├─ command.rs
│        └─ event.rs
├─ docs/
│  ├─ architecture/
│  │  ├─ overview.md
│  │  ├─ dependency-rules.md
│  │  ├─ module-map.md
│  │  └─ adr/
│  ├─ development/
│  │  ├─ setup-windows.md
│  │  ├─ testing.md
│  │  └─ release.md
│  └─ product/
│     └─ v001-acceptance.md
├─ scripts/
│  ├─ check.ps1
│  └─ package-windows.ps1
├─ .github/
│  └─ workflows/
│     ├─ ci.yml
│     └─ release-windows.yml
├─ pnpm-workspace.yaml
├─ Cargo.toml
├─ Cargo.lock
├─ pnpm-lock.yaml
├─ rust-toolchain.toml
├─ README.md
└─ LICENSE
```

### 6.1 为什么使用 `apps`、`packages` 和 `crates`

- `apps/desktop`：可运行的桌面产品；
- `packages`：纯 TypeScript 可复用代码；
- `crates`：纯 Rust 可复用代码；
- `src-tauri`：Tauri 的组装层，而不是所有业务代码的垃圾桶；
- `modules`：按业务能力组织，不按“components/services/utils”全局堆放；
- `platform`：与操作系统、WebView 或 Tauri 紧耦合的适配器。

### 6.2 模块依赖规则

允许：

```text
app -> modules -> shared
app -> platform
modules -> shared
platform -> packages/contracts
src-tauri -> crates/dopet-core
src-tauri -> crates/dopet-contracts
src-tauri/platform/windows -> Win32
```

禁止：

```text
shared -> modules
greeting -> tray
dopet-core -> tauri
dopet-core -> Win32
React component -> 直接散落 invoke()
业务模块 -> 直接读取 process.env
业务模块 -> 直接使用 window.__TAURI__
```

---

## 7. 总体运行架构

```mermaid
flowchart LR
    UI[React UI] --> GM[Greeting Module]
    UI --> WC[Window Client]
    WC --> IPC[Tauri IPC Adapter]
    IPC --> TR[Tauri Composition Root]
    TR --> WS[Window Service]
    TR --> LS[Lifecycle Service]
    TR --> TS[Tray Service]
    WS --> WP[Window Port]
    WP --> WPI[Windows Adapter]
    WPI --> OS[Windows / WebView2]
```

未来网络和 AI：

```mermaid
flowchart LR
    UI[React Features] --> AS[Application Services]
    AS --> NC[Network Client Port]
    AS --> AI[AI Client Port]
    NC --> RI[Rust Network Adapter]
    AI --> AG[AI Gateway Adapter]
    RI --> API[External API]
    AG --> BG[Owned Backend Gateway]
    BG --> PROVIDER[AI Provider]
```

---

## 8. 前端设计

## 8.1 `App.tsx` 只负责组合

`App.tsx` 不包含 greeting 随机算法、Tauri 调用或平台判断。

示例：

```tsx
import { GreetingTypewriter } from '@/modules/greeting';
import { FloatingSurface } from '@/modules/window-shell';

export function App() {
  return (
    <FloatingSurface>
      <GreetingTypewriter />
    </FloatingSurface>
  );
}
```

## 8.2 greeting 数据

`greetings.zh-CN.json`：

```json
[
  "你好，今天也要开心。",
  "欢迎回来。",
  "愿你今天一切顺利。",
  "你好，我是 dopet。",
  "别忘了休息一下。"
]
```

要求：

- 文本必须保存在数据文件中，不写死在组件；
- 数据文件采用 UTF-8；
- 每条 greeting 限制最大长度，例如 48 个中文字符；
- 禁止 HTML；
- 禁止从远程下载 greeting；
- v0.0.1 不做本地化框架，但目录命名提前包含 locale；
- 后续可增加 `greetings.en-US.json` 等文件。

## 8.3 greeting 领域逻辑

`selectGreeting.ts`：

```ts
export function selectRandomGreeting(
  greetings: readonly string[],
  random: () => number = Math.random,
): string {
  if (greetings.length === 0) {
    return '你好，我是 dopet。';
  }

  const index = Math.floor(random() * greetings.length);
  return greetings[index] ?? greetings[0];
}
```

测试必须覆盖：

- 空数组回退；
- 单元素数组；
- 随机值接近 0；
- 随机值接近 1；
- 不返回 `undefined`。

## 8.4 `react-type-animation` 封装

不要让业务代码直接依赖第三方动画组件。只允许 `GreetingTypewriter.tsx` 导入 `react-type-animation`。

```tsx
import { useMemo } from 'react';
import { TypeAnimation } from 'react-type-animation';
import greetings from '../data/greetings.zh-CN.json';
import { selectRandomGreeting } from '../domain/selectGreeting';

export function GreetingTypewriter() {
  const greeting = useMemo(
    () => selectRandomGreeting(greetings),
    [],
  );

  return (
    <TypeAnimation
      aria-label={greeting}
      cursor={true}
      repeat={0}
      sequence={[greeting]}
      speed={55}
      wrapper="span"
    />
  );
}
```

注意事项：

- `react-type-animation` 当前实现具有永久 memoization 特征，props 变化不会像普通 React 组件一样触发动画更新；
- v0.0.1 greeting 在启动时只选择一次，因此不受影响；
- 后续需要切换 greeting 时，外层必须通过改变 `key` 强制重新挂载，或替换为自研 typewriter；
- 不要在多个 feature 中直接使用该库；
- `wrapper="span"` 明确指定，避免未来升级默认值导致布局变化；
- 对 emoji 和复杂 Unicode 字符，要测试 grapheme 拆分；
- 动画组件应有无动画降级方案，尊重未来的“减少动态效果”设置。

后续轮播模式示例：

```tsx
<TypeAnimation
  key={animationRunId}
  sequence={[currentGreeting, holdDurationMs]}
  repeat={0}
/>
```

## 8.5 样式要求

根元素：

```css
html,
body,
#root {
  width: 100%;
  height: 100%;
  margin: 0;
  overflow: hidden;
  background: transparent;
}

body {
  user-select: none;
  -webkit-user-select: none;
}

* {
  box-sizing: border-box;
}
```

悬浮面板：

```css
.floatingSurface {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 100%;
  padding: 14px 20px;
  overflow: hidden;
  border-radius: 18px;
  background: rgba(20, 20, 24, 0.88);
  color: #ffffff;
  font-family:
    "Segoe UI",
    "Microsoft YaHei UI",
    sans-serif;
  font-size: 16px;
  line-height: 1.5;
}
```

说明：

- Tauri 窗口整体透明；
- 实际 greeting 气泡可以有不透明或半透明背景；
- Windows WebView 对“任意中间 alpha 的窗口层”存在平台差异，因此必须以真实 Windows 10/11 机器验证；
- 不使用 `backdrop-filter` 作为 v0.0.1 必需效果；
- 不依赖 Web 字体网络加载；
- 禁止外部 CSS CDN；
- 禁止页面滚动；
- 禁止默认焦点轮廓，因为 v0.0.1 不可聚焦；未来交互版需恢复符合可访问性的焦点样式。

## 8.6 前端启动流程

```text
main.tsx
  -> bootstrap()
     -> 安装全局错误处理
     -> 读取本地 build metadata
     -> render(<App />)
     -> 通知 Rust: frontend_ready
```

`frontend_ready` 的意义：

- Rust 创建主窗口时先设为不可见；
- React 完成首屏渲染后通知 Rust（由已挂载组件的 effect 发出——`render()` 返回不代表 commit 完成；再推迟一帧确保内容已绘制）；
- Rust 再显示窗口；
- 减少透明窗口启动时的白闪或空白窗口。

可靠性约束：

- Rust 只在 `show()` 成功后才提交 ready 状态；失败时保持未就绪，前端可有限次重试，避免一次瞬态错误导致窗口永久隐藏；
- `WindowOperationFailed` 按可重试错误返回；
- StrictMode 双调用与重试都是幂等的（ready 后重复信号不再重复 `show()`）。

v0.0.1 可通过一个最小 Tauri command 完成，不需要事件总线框架。

---

## 9. Tauri 窗口配置

建议将跨平台公共配置放在：

```text
apps/desktop/src-tauri/tauri.conf.json
```

Windows 特有的**打包**设置放在：

```text
apps/desktop/src-tauri/tauri.windows.conf.json
```

Tauri 用 JSON Merge Patch（RFC 7386）合并平台配置。**数组是整体替换，不是按元素合并**——因此 `tauri.windows.conf.json` **绝不能**再定义 `app.windows`，否则会静默抹掉主配置里所有窗口标志（`decorations` / `skipTaskbar` / `alwaysOnTop` / `visible` / `transparent` 等），把悬浮层变成普通带标题栏的任务栏窗口。Windows 特有的窗口字段（如 `additionalBrowserArgs`）直接写进主配置的 window 对象即可（非 Windows 平台忽略）。`prepare_main_window` 也会在 Rust 侧强制 `decorations=false` / `skipTaskbar=true` / `alwaysOnTop=true`，作为防御。

主配置窗口示例（`tauri.conf.json`）：

```json
{
  "app": {
    "windows": [
      {
        "label": "main",
        "title": "dopet",
        "width": 420,
        "height": 92,
        "minWidth": 280,
        "minHeight": 72,
        "resizable": false,
        "maximizable": false,
        "minimizable": false,
        "fullscreen": false,
        "decorations": false,
        "transparent": true,
        "alwaysOnTop": true,
        "skipTaskbar": true,
        "shadow": false,
        "focus": false,
        "focusable": false,
        "visible": false,
        "dragDropEnabled": false,
        "additionalBrowserArgs": "--disable-features=msWebOOUI,msPdfOOUI"
      }
    ]
  }
}
```

设计理由：

| 配置 | 目的 |
|---|---|
| `decorations: false` | 无标题栏和系统边框 |
| `transparent: true` | 允许页面背景透明 |
| `alwaysOnTop: true` | 保持桌面最上层 |
| `skipTaskbar: true` | 主 greeting 窗口不占任务栏 |
| `focus: false` | 启动时不抢焦点 |
| `focusable: false` | v0.0.1 完全不接收键盘焦点 |
| `visible: false` | 首屏准备完成后再显示 |
| `shadow: false` | 避免无边框窗口额外边缘 |
| `resizable: false` | v0.0.1 固定尺寸 |
| `dragDropEnabled: false` | 避免 WebView2 原生拖拽与窗口拖拽竞争 |
| `additionalBrowserArgs` | WebView2 关闭无关 UI 特性 |

注意：

- `focusable: false` 适用于 v0.0.1。未来需要输入框或键盘交互时，不能继续全局设置为 false；
- 未来应把“展示窗口”和“交互窗口”拆开，而不是不断改变一个窗口的所有属性；
- `skipTaskbar: true` 时必须提供托盘退出入口；
- 始终置顶不意味着覆盖 Windows 安全桌面、UAC 界面或某些独占全屏应用；
- `tauri.windows.conf.json` 只放 `bundle.windows`（如 `webviewInstallMode`），不放 `app.windows`。

---

## 10. Rust 后端设计

## 10.1 `main.rs` 保持最小

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    dopet_desktop_lib::run();
}
```

`windows_subsystem = "windows"` 用于避免 release 构建弹出额外控制台窗口。

## 10.2 `lib.rs` 作为 composition root

职责：

- 创建 Tauri Builder；
- 初始化插件；
- 注册 commands；
- 初始化托盘；
- 获取主窗口；
- 设置鼠标事件策略（保持可拖拽，非穿透）；
- 创建 AppState；
- 处理退出和窗口关闭；
- 不包含业务细节。

示意结构：

```rust
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            bootstrap::configure(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::frontend_ready,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run dopet");
}
```

## 10.3 窗口服务

定义跨平台 port：

```rust
pub trait WindowPort {
    fn prepare_main_window(&self) -> Result<(), WindowError>;
    fn show_main_window(&self) -> Result<(), WindowError>;
    fn hide_main_window(&self) -> Result<(), WindowError>;
    fn set_click_through(&self, enabled: bool) -> Result<(), WindowError>;
    fn move_to_default_position(&self) -> Result<(), WindowError>;
}
```

Tauri adapter 实现：

- 找到 label 为 `main` 的窗口；
- 调用 `set_ignore_cursor_events(true)`；
- 计算默认位置；
- 前端 ready 后 `show()`；
- 保持业务服务不直接依赖具体 Tauri handle。

### 10.3.1 鼠标事件与拖拽

v0.0.1 在 Rust 初始化阶段保持鼠标事件可达（**不**开启穿透）：

```rust
window.set_ignore_cursor_events(false)?;
```

用户按住可见区域（`FloatingSurface`）即可拖拽移动窗口：前端 `mousedown`
调用 `platform/tauri/windowClient.ts` 的 `startWindowDrag()`（即
`getCurrentWindow().startDragging()`），由操作系统接管后续的移动循环，
直到松开按键，前端无需处理拖拽中途事件。

约束：

- 仅为此向前端开放 `core:window:allow-start-dragging` capability（只能移动窗口，不能缩放、关闭或创建）；
- “设置鼠标穿透”仍是 Rust 专属能力，不以 command 或 capability 形式暴露给前端，避免前端出错后窗口意外拦截桌面点击；
- 窗口配置 `dragDropEnabled: false`，避免 WebView2 原生拖拽与窗口拖拽竞争；
- 窗口保持 non-focusable，拖拽不抢键盘焦点。

未来若需要“空闲时穿透、交互时可达”的完整体验，再引入有限状态机：

```text
PASS_THROUGH
  -> 鼠标进入可交互区域
INTERACTIVE
  -> 用户结束拖拽或鼠标离开
PASS_THROUGH
```

不要用高频 React state 每帧切换窗口属性。届时应由输入模块和平台窗口模块共同处理。

## 10.4 默认窗口位置

建议默认位置：

```text
主显示器工作区右下角
右边距：24 logical px
下边距：24 logical px
```

必须考虑：

- Windows 缩放比例；
- 物理像素和逻辑像素；
- 任务栏位置；
- 多显示器负坐标；
- 显示器拔插；
- 分辨率变化；
- 窗口尺寸变化。

v0.0.1 可以先使用 Tauri monitor API 定位至主显示器右下区域。若出现任务栏遮挡，再由 `platform/windows/work_area.rs` 使用 Windows work area API 修正。

位置计算必须封装在 `WindowPlacementService`，不能写进 tray callback 或 `lib.rs`。

## 10.5 托盘设计

v0.0.1 托盘菜单：

```text
dopet
├─ 显示/隐藏
└─ 退出
```

行为：

- 点击“显示/隐藏”：只控制主窗口可见性；
- 点击“退出”：明确退出整个进程；
- 关闭主窗口事件默认转换为隐藏，而不是导致无托盘残留进程；
- Windows 会话结束或系统关闭时允许正常退出；
- v0.0.1 不提供开机启动开关。

托盘模块将来可扩展：

- 暂停互动；
- 勿扰模式；
- 设置；
- 检查更新；
- 麦克风状态；
- 摄像头状态；
- 网络状态；
- 退出账号。

---

## 11. IPC、命令和事件规范

## 11.1 原则

- command 用于请求/响应；
- event 用于异步通知；
- 高频音视频数据不能通过普通 Tauri JSON IPC 逐帧传输；
- 命令名稳定且带模块前缀；
- DTO 不暴露 Win32、Tauri 或第三方 SDK 类型；
- 错误统一序列化；
- 不允许组件直接拼字符串调用 `invoke`。

## 11.2 v0.0.1 命令

只需要：

```text
lifecycle_frontend_ready
```

返回：

```ts
type FrontendReadyResult = {
  shown: boolean;
};
```

TypeScript client：

```ts
export async function notifyFrontendReady(): Promise<FrontendReadyResult> {
  return invoke<FrontendReadyResult>('lifecycle_frontend_ready');
}
```

## 11.3 命名规范

```text
<module>_<action>
```

示例：

```text
window_set_interaction_mode
network_send_request
media_request_microphone
ai_start_conversation
settings_get
settings_update
```

事件名：

```text
dopet://<module>/<event>
```

示例：

```text
dopet://network/status-changed
dopet://ai/token
dopet://media/microphone-state
dopet://input/global-shortcut
```

## 11.4 错误结构

```ts
export type AppErrorDto = {
  code: string;
  message: string;
  retryable: boolean;
  details?: Record<string, unknown>;
};
```

示例错误码：

```text
WINDOW_NOT_FOUND
WINDOW_OPERATION_FAILED
NETWORK_TIMEOUT
NETWORK_OFFLINE
PERMISSION_DENIED
MEDIA_DEVICE_UNAVAILABLE
AI_RATE_LIMITED
AI_AUTH_FAILED
```

用户可见文案与底层错误必须分离。

---

## 12. Capability 和安全边界

Tauri v2 使用 capability / permission 控制 WebView 可访问的能力。

v0.0.1 原则：

- 只授予主窗口真正需要的命令；
- 不启用 shell；
- 不启用 filesystem；
- 不启用 HTTP；
- 不启用 global shortcut；
- 不启用 opener；
- 不启用 clipboard；
- 不把所有 core permission 一次性开放；
- 鼠标事件策略在 Rust 侧设置；前端仅获授 `core:window:allow-start-dragging` 用于拖拽移动窗口（只能移动，不能缩放/关闭/创建），穿透开关不开放；
- production 禁用 DevTools；
- CSP 只允许本地资源。

示例 `capabilities/main.json`：

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "main-window",
  "description": "Minimal capabilities for the dopet window. `core:window:allow-start-dragging` lets the user reposition the overlay by dragging the visible surface; nothing else is granted.",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:window:allow-start-dragging"
  ]
}
```

在实际项目中，应进一步检查 `core:default` 展开的权限，能缩减则缩减。每增加一个插件时，必须同时提交：

1. 插件依赖；
2. capability 变更；
3. 威胁说明；
4. 测试；
5. 卸载或禁用路径。

## 12.1 CSP

建议起始 CSP：

```text
default-src 'self';
img-src 'self' asset: http://asset.localhost;
style-src 'self' 'unsafe-inline';
font-src 'self';
connect-src 'self';
media-src 'self';
object-src 'none';
frame-src 'none';
base-uri 'self';
form-action 'none';
```

说明：

- Vite/React 的具体构建结果可能要求调整；
- v0.0.1 禁止远程脚本；
- 不把 AI API 域名提前加入 `connect-src`；
- 未来网络请求若统一从 Rust 发出，前端 CSP 无需开放供应商域名；
- 不渲染未经处理的远程 HTML；
- 不使用 `dangerouslySetInnerHTML` 显示 AI 输出。

---

## 13. 为未来输入能力预留的设计

## 13.1 鼠标

未来可能的需求：

- 点击宠物；
- 拖拽（基础版已随 v0.0.1 落地：按住可见区域移动窗口）；
- hover；
- 右键菜单；
- 全局鼠标位置；
- 穿透透明区域；
- 多显示器移动。

接口：

```rust
pub trait PointerInputPort {
    fn set_interaction_enabled(&self, enabled: bool) -> Result<(), InputError>;
    fn subscribe_pointer_events(&self) -> Result<(), InputError>;
}
```

React 侧只处理窗口内部语义事件，例如：

```text
PET_CLICKED
PET_DRAG_STARTED
PET_DRAG_ENDED
```

不应把原始全局鼠标事件持续发送到 React。

## 13.2 键盘

区分：

- 窗口焦点内键盘输入；
- 全局快捷键；
- 全局按键监听。

推荐优先级：

1. 普通输入框使用 React DOM 事件；
2. 全局动作使用明确注册的 global shortcut；
3. 不做全量键盘记录；
4. 不采集用户输入内容；
5. 所有全局快捷键必须可禁用和重新绑定。

## 13.3 摄像头与麦克风

未来媒体模块：

```text
modules/media/
├─ domain/
├─ application/
├─ adapters/web-media/
├─ adapters/windows/
└─ ui/
```

设计原则：

- 默认关闭；
- 只能由明确用户动作触发权限请求；
- 托盘和主界面持续显示启用状态；
- 设备停止使用时立即释放 track；
- 摄像头帧尽量在 WebView 内处理；
- 不通过 Tauri JSON IPC 逐帧传输原始视频；
- 语音识别可选择本地 Web Audio pipeline 或独立原生模块；
- 上传音频前必须显示用途和状态；
- 权限拒绝是正常状态，不视为异常崩溃；
- Windows WebView2 会区分摄像头和麦克风权限，主应用需规划宿主侧 permission handling；
- 跨平台时应通过 `MediaPermissionPort` 隔离各平台行为。

---

## 14. 为未来网络连接预留的设计

## 14.1 网络模块分层

```text
React Feature
  -> Application Client
  -> Tauri Command
  -> Rust Network Service
  -> HttpTransport Port
  -> Tauri HTTP / reqwest Adapter
```

建议接口：

```rust
#[async_trait]
pub trait HttpTransport {
    async fn execute(
        &self,
        request: HttpRequest,
    ) -> Result<HttpResponse, NetworkError>;
}
```

`HttpRequest` 不直接暴露 reqwest 类型。

## 14.2 网络策略

默认要求：

- HTTPS；
- 明确域名 allowlist；
- 连接、读取和总请求超时；
- 支持取消；
- 有限重试；
- 指数退避和抖动；
- 限制响应体大小；
- 结构化日志中隐藏 token、cookie 和隐私数据；
- 离线状态可恢复；
- 不在 React 组件中直接 fetch 外部域名；
- 不信任远程响应；
- JSON schema 或 DTO 校验；
- 请求 ID 用于追踪；
- 未来支持代理和企业网络时单独评估。

## 14.3 流式连接

AI 或实时功能可能使用：

- Server-Sent Events；
- WebSocket；
- chunked HTTP response。

推荐：

- Rust 负责连接管理；
- 将语义化 chunk 或 token 通过事件发送给前端；
- 支持 cancel command；
- 每个 stream 有唯一 `stream_id`；
- 前端卸载组件时取消订阅；
- 对事件进行节流或批量发送，避免每个字符一次 IPC。

---

## 15. AI API 架构

## 15.1 推荐拓扑

正式产品：

```text
dopet desktop
  -> dopet backend gateway
     -> AI provider
```

后端网关负责：

- 供应商密钥；
- 用户认证；
- 额度；
- 限流；
- 内容策略；
- 模型路由；
- 成本监控；
- 日志脱敏；
- 版本兼容；
- 故障切换。

## 15.2 用户自带密钥模式

若未来支持 BYOK：

- 明确告诉用户密钥保存位置；
- 使用系统凭据存储或加密存储；
- 不写入普通 JSON、localStorage 或日志；
- 前端不能读取明文密钥；
- Rust 侧使用后立即缩短生命周期；
- 提供删除密钥功能；
- 错误上报时自动脱敏。

## 15.3 AI 模块接口

```rust
#[async_trait]
pub trait AiConversationPort {
    async fn start(
        &self,
        request: StartConversation,
    ) -> Result<ConversationHandle, AiError>;

    async fn cancel(
        &self,
        conversation_id: ConversationId,
    ) -> Result<(), AiError>;
}
```

React 侧只看到：

```ts
type ConversationEvent =
  | { type: 'started'; conversationId: string }
  | { type: 'delta'; text: string }
  | { type: 'completed' }
  | { type: 'failed'; error: AppErrorDto };
```

不要让 React 直接依赖某一家 AI SDK 的类型。

---

## 16. 跨平台策略

虽然 v0.0.1 只发布 Windows，但从第一版遵守以下规则。

## 16.1 配置拆分

```text
tauri.conf.json
tauri.windows.conf.json
tauri.macos.conf.json
tauri.linux.conf.json
```

v0.0.1 只提交 Windows 配置；其他平台配置在真正开始移植时创建。

## 16.2 编译条件集中

允许：

```rust
#[cfg(target_os = "windows")]
mod windows;
```

禁止在大量业务文件中散落：

```rust
#[cfg(target_os = "windows")]
```

## 16.3 平台差异清单

| 能力 | Windows v0.0.1 | macOS 未来 | Linux 未来 |
|---|---|---|---|
| WebView | WebView2 / Chromium | WKWebView | WebKitGTK |
| 透明窗口 | 支持 | 有额外限制 | 依赖 compositor |
| 始终置顶 | 支持 | 支持方式不同 | 取决于窗口管理器 |
| 托盘 | 支持 | 菜单栏模式 | 桌面环境差异大 |
| 鼠标穿透 | 支持 | 需单独适配 | Wayland/X11 差异 |
| 摄像头/麦克风 | WebView2 权限 | 系统 entitlements | Portal/设备权限 |
| 安装包 | NSIS/MSI | DMG/App bundle | AppImage/deb/rpm |

## 16.4 Web 代码兼容规则

- 不假设所有平台都是 Chromium；
- 不使用 WebView2 专有 API直接写在 feature 中；
- 新 Web API必须做 feature detection；
- CSS 特效必须有降级；
- 媒体 codec 必须验证多平台；
- 文件路径通过 Tauri path API 或 Rust port；
- 不拼接 `C:\` 路径；
- 不依赖 Windows 字体作为唯一字体；
- UI 使用 logical pixels。

---

## 17. 日志和可观测性

v0.0.1 最低日志：

- 应用启动；
- 应用版本；
- 平台和架构；
- 主窗口初始化成功或失败；
- greeting 模块加载成功；
- 托盘初始化；
- 前端 ready；
- 正常退出；
- panic 和未捕获前端异常。

日志级别：

```text
ERROR：功能失败，需要处理
WARN：使用回退或非致命异常
INFO：生命周期
DEBUG：开发诊断
TRACE：默认关闭
```

隐私规则：

- 不记录摄像头或麦克风内容；
- 不记录完整用户输入；
- 不记录 API key；
- 不记录 Authorization header；
- AI 对话默认不写本地日志；
- 远程日志未来必须显式征得用户同意。

v0.0.1 可先仅写开发控制台和 Rust 标准日志。正式启用文件日志时加入滚动和大小限制。

---

## 18. 性能目标

v0.0.1 建议目标：

| 指标 | 目标 |
|---|---|
| 冷启动到可见 | 常规机器尽量低于 2 秒 |
| 空闲 CPU | 接近 0%，通常低于 1% |
| 内存 | 记录基线，不人为承诺绝对值 |
| greeting 动画 | 视觉稳定，无明显掉帧 |
| 后台网络 | 0 |
| 权限请求 | 0 |
| 窗口白闪 | 不可见或极短 |
| 崩溃 | Windows 冒烟测试无崩溃 |

优化原则：

- 不加入大型 UI 框架；
- 不加入路由器；
- 不加入 Redux；
- 不加载远程字体；
- 不使用持续 requestAnimationFrame；
- 动画完成后不运行定时器；
- greeting 只随机一次；
- 使用 production build 测量；
- DevTools 数据不能代表 release 性能；
- 不为了几 MB 过早编写复杂原生渲染。

---

## 19. 测试策略

## 19.1 前端单元测试

使用 Vitest 和 React Testing Library。

测试：

- `selectRandomGreeting`；
- 空列表回退；
- greeting 数据合法；
- `GreetingTypewriter` 能渲染选择结果；
- `FloatingSurface` 不产生滚动；
- bootstrap 调用 ready client；
- Tauri client 被 mock 后类型正确；
- 错误边界显示安全回退文本。

不要测试第三方库内部的逐字符计时细节。

## 19.2 Rust 单元测试

测试：

- 位置计算；
- DPI 转换；
-窗口尺寸边界；
- lifecycle 状态；
- tray action 映射；
- command 返回错误结构；
- platform port 的 mock 实现；
- 窗口不存在时不会 panic。

## 19.3 集成测试

测试链路：

```text
frontend_ready
  -> Rust command
  -> WindowService
  -> show window
```

使用 mock `WindowPort` 验证调用顺序：

```text
prepare
move
click-through
show
```

## 19.4 Windows 手工冒烟测试矩阵

至少覆盖：

| 系统 | 缩放 | 显示器 | 检查 |
|---|---:|---|---|
| Windows 10 | 100% | 单屏 | 启动、动画、退出 |
| Windows 10 | 150% | 单屏 | 尺寸、清晰度、位置 |
| Windows 11 | 100% | 单屏 | 透明、置顶、托盘 |
| Windows 11 | 125% | 双屏 | 位置、焦点、拖拽 |
| Windows 11 | 150% | 双屏 | DPI、任务栏遮挡 |

还需验证：

- 任务栏在底部；
- 任务栏自动隐藏；
- 远程桌面；
- 睡眠恢复；
- 显示器拔插；
- Explorer 重启后托盘恢复；
- WebView2 未安装或损坏的安装路径；
- 杀毒软件基本扫描；
- 普通用户权限安装与运行。

---

## 20. 代码质量门禁

每次提交必须通过：

```powershell
pnpm lint
pnpm typecheck
pnpm test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm --filter @dopet/desktop tauri build
```

TypeScript：

- `"strict": true`；
- 禁止隐式 `any`；
- 禁止未检查的 type assertion；
- 尽量使用 discriminated union；
- 外部数据必须运行时校验；
- 不在组件中捕获并静默忽略错误。

Rust：

- 禁止业务路径使用 `unwrap()` 和 `expect()`；
- composition root 启动失败可使用明确 `expect`；
- 错误使用结构化 enum；
- public API 有文档；
- platform 模块覆盖错误映射；
- Clippy warning 作为 error。

---

## 21. CI/CD

## 21.1 CI workflow

触发：

- push；
- pull request。

Jobs：

1. frontend lint/typecheck/test；
2. Rust fmt/clippy/test；
3. Windows Tauri build；
4. 上传未签名构建产物供内部测试。

CI 不应：

- 自动发布正式版；
- 暴露签名证书；
- 在 PR 中执行真实 AI API；
- 访问生产密钥。

## 21.2 Release workflow

触发：

```text
tag: dopet-v*
```

流程：

1. 验证版本号；
2. 运行全部检查；
3. Windows release 构建；
4. 代码签名；
5. 生成 NSIS 安装包；
6. 生成 checksum；
7. 生成 release notes；
8. 上传发布渠道；
9. 保留符号文件供崩溃分析。

v0.0.1 内测可以暂不签名，但公开发布应规划 Windows 代码签名，否则用户可能看到 SmartScreen 警告。

## 21.3 安装包选择

首选 NSIS：

- 适合普通下载安装；
- 可控制安装流程；
- 不依赖 MSI 构建环境的额外细节。

MSI 可用于企业部署，但不作为 v0.0.1 唯一产物。

WebView2 策略：

- 使用 Tauri 安装器提供的 WebView2 runtime 安装策略；
- 对 Windows 10 缺少 WebView2 的情况提供清晰错误或安装；
- 测试离线安装场景后再决定 bootstrapper 或 offline installer。

---

## 22. 分阶段实施任务

## 阶段 0：仓库和工具链

交付：

- Git 仓库；
- pnpm workspace；
- Cargo workspace；
- React + TypeScript + Tauri 可运行；
- lint、format、typecheck、test 命令；
- Windows CI 基础。

任务：

1. 用官方脚手架生成项目；
2. 移动到 `apps/desktop`；
3. 配置 workspace；
4. 增加共享 ESLint/TS 配置；
5. 增加 rust-toolchain；
6. 验证 `tauri dev`；
7. 验证 release build。

完成标准：

- 干净机器按 README 可启动；
- `pnpm check` 通过；
- Windows CI 通过。

## 阶段 1：模块骨架

交付：

- `app`；
- `modules/greeting`；
- `modules/window-shell`；
- `platform/tauri`；
- Rust `window`、`lifecycle`、`tray`；
- dependency rules 文档。

任务：

1. 拆分默认脚手架 Demo；
2. 删除无关图片和示例 command；
3. 添加路径别名；
4. 编写模块出口 `index.ts`；
5. 建立 Rust ports；
6. 编写架构测试或 lint 规则，防止越层导入。

## 阶段 2：greeting 功能

交付：

- greeting JSON；
- 随机选择逻辑；
- `react-type-animation` wrapper；
- 静态样式；
- 单元测试。

完成标准：

- 启动时随机一条；
- 每次启动只选择一次；
- 动画结束后保持；
- 空列表有回退；
- 不依赖网络。

## 阶段 3：桌面窗口

交付：

- 透明无边框窗口；
- always-on-top；
- 可见区域可拖拽移动（click-through 关闭）；
- 非 focusable；
- ready 后显示；
- 默认位置；
- 多 DPI 验证。

完成标准：

- 不拦截鼠标；
- 不抢焦点；
- 不出现明显白闪；
- 不产生滚动条；
- Windows 10/11 可见。

## 阶段 4：托盘和生命周期

交付：

- 托盘图标；
- 显示/隐藏；
- 退出；
- close-to-hide；
- Explorer 恢复测试；
- 无控制台窗口 release build。

## 阶段 5：质量和发布

交付：

- Windows 测试矩阵；
- CI；
- NSIS；
- README；
- 安装和卸载测试；
- v0.0.1 acceptance report；
- 已知问题列表。

---

## 23. 建议任务拆分方式

为了便于分模块 vibe coding，每个任务必须提供明确输入、输出和禁止修改范围。

示例任务卡：

```text
任务：实现 greeting 随机选择器

允许修改：
- apps/desktop/src/modules/greeting/domain/**
- apps/desktop/src/modules/greeting/tests/**

禁止修改：
- src-tauri/**
- workspace 配置
- package lockfile，除非新增依赖已获批准

输入：
- readonly string[]
- 可注入 random() 函数

输出：
- 永不返回 undefined
- 空数组使用默认 greeting

验收：
- Vitest 覆盖边界
- pnpm typecheck 通过
```

每个 agent 开发规则：

1. 不跨模块修改；
2. 不随意新增依赖；
3. 不修改 lockfile，除非任务需要；
4. 不把通用逻辑直接放 `utils.ts`；
5. 新增 Tauri permission 必须说明原因；
6. Windows 专有代码只能进入 platform/windows；
7. 变更公共 contract 必须同步两端；
8. 不在 UI 组件中增加网络请求；
9. 不在日志输出 secrets；
10. 提交时附测试和已知限制。

---

## 24. 风险清单

| 风险 | 影响 | 缓解 |
|---|---|---|
| 透明窗口白闪 | 启动体验差 | `visible:false`、ready 后 show、真机测试 |
| 拖拽失效或窗口拦截点击 | 窗口无法移动或挡住其下方操作 | `mousedown → startDragging` 链路集中在 `windowClient.ts`、Windows 冒烟测试覆盖拖拽、托盘可隐藏窗口 |
| `react-type-animation` props 不更新 | 后续轮播异常 | 统一 wrapper、使用 key remount 或替换实现 |
| 无任务栏且无退出入口 | 用户无法正常关闭 | v0.0.1 必须提供托盘退出 |
| DPI 定位偏移 | 窗口出屏或遮挡任务栏 | 独立 placement service、多缩放测试 |
| WebView2 版本差异 | CSS/Web API 行为不同 | 使用保守 Web 能力、feature detection、安装器策略 |
| 过早模块化 | 大量空目录和样板 | 只实现当前模块，未来模块仅在文档定义接口 |
| Tauri permission 过宽 | 安全面扩大 | capability 最小化、每次插件评审 |
| AI key 放客户端 | 费用和安全风险 | 自有后端网关；BYOK 使用安全存储 |
| 媒体权限体验差 | 隐私和信任风险 | 明确用户动作、状态指示、可撤销 |
| 多平台透明行为不同 | 移植成本 | platform ports、平台配置拆分、避免 Chromium-only UI |
| 依赖升级破坏窗口行为 | 回归 | lockfile、月度升级、Windows 构建与手测 |

---

## 25. v0.0.1 完成后的推荐路线图

### v1.1：基础设置

- 设置窗口；
- greeting 语言和字体；
- 窗口位置；
- 透明度；
- 开机启动；
- 自动更新；
- window-state；
- 勿扰模式。

### v1.2：鼠标互动

- 可点击区域；
- 拖拽完整版（基础拖拽已随 v0.0.1 交付，此处指与状态机/持久化联动）；
- 右键菜单；
- click-through 状态机；
- 位置持久化；
- 多显示器。

### v1.3：文本交流

- 普通聊天窗口；
- 键盘输入；
- 本地会话模型；
- 本地数据库；
- 网络状态；
- 后端 API；
- 流式响应。

### v1.4：语音

- 麦克风权限；
- 录音状态；
- 语音活动检测；
- STT；
- TTS；
- 隐私控制。

### v1.5：视觉输入

- 摄像头权限；
- 设备选择；
- 本地帧处理；
- 视觉模型 API；
- 清晰的启用状态；
- 数据保留策略。

### v2：多平台

- macOS 平台窗口实现；
- Linux X11/Wayland 分析；
- WebKit 兼容；
- 平台安装包；
- 权限和签名；
- 多平台 CI。

---

## 26. Definition of Done

一项功能只有满足以下条件才算完成：

- 产品行为符合验收描述；
- 模块边界正确；
- 没有扩大无关 capability；
- TypeScript strict 通过；
- ESLint 通过；
- 前端测试通过；
- Rust fmt/clippy/test 通过；
- Windows release build 通过；
- 错误路径已处理；
- 没有 secrets；
- 文档更新；
- 真机冒烟测试；
- 不引入无法解释的新依赖；
- 不降低未来跨平台可替换性。

---

## 27. 最终推荐的 v0.0.1 最小依赖集

前端生产依赖：

```text
react
react-dom
react-type-animation
@tauri-apps/api
```

前端开发依赖：

```text
typescript
vite
@vitejs/plugin-react
vitest
@testing-library/react
@testing-library/jest-dom
eslint
prettier
@tauri-apps/cli
```

Rust：

```text
tauri
tauri-build
serde
serde_json
thiserror
```

按实际托盘实现需要启用 Tauri 对应 feature 或 API。

v0.0.1 暂不加入：

```text
zustand
redux
react-router
axios
tanstack-query
three.js
pixi.js
framer-motion
tauri-plugin-http
tauri-plugin-sql
tauri-plugin-fs
tauri-plugin-shell
tauri-plugin-global-shortcut
tauri-plugin-updater
tauri-plugin-autostart
```

等真正出现需求后再加入。

---

## 28. 参考资料

以下资料用于核对本文的 Tauri 2、WebView2 和 `react-type-animation` 设计：

- [Tauri：创建项目](https://v2.tauri.app/start/create-project/)
- [Tauri：Windows 开发前置条件](https://v2.tauri.app/start/prerequisites/)
- [Tauri：项目结构](https://v2.tauri.app/start/project-structure/)
- [Tauri：配置参考](https://v2.tauri.app/reference/config/)
- [Tauri：窗口自定义](https://v2.tauri.app/learn/window-customization/)
- [Tauri：权限系统](https://v2.tauri.app/security/permissions/)
- [Tauri：Content Security Policy](https://v2.tauri.app/security/csp/)
- [Tauri：官方插件和功能](https://v2.tauri.app/plugin/)
- [Tauri：HTTP Client 插件](https://v2.tauri.app/plugin/http-client/)
- [Tauri：WebView 版本说明](https://v2.tauri.app/reference/webview-versions/)
- [Tauri Rust API：WebviewWindow](https://docs.rs/tauri/latest/tauri/webview/struct.WebviewWindow.html)
- [react-type-animation GitHub](https://github.com/maxeth/react-type-animation)
- [Microsoft WebView2 权限概览](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/overview-features-apis)
- [Microsoft WebView2 Permission Kind](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/winrt/microsoft_web_webview2_core/corewebview2permissionkind)

---

## 29. 实施结论

`dopet` v0.0.1 应当是一个小而完整的产品，而不是未来所有功能的半成品。

首版最重要的工程决策是：

1. 使用 Tauri 2 + React + TypeScript + Rust；
2. greeting 作为独立 feature；
3. 第三方打字动画只存在于一个 adapter component 中；
4. 窗口系统能力集中在 Rust window module；
5. v0.0.1 默认 non-focusable，可见区域可拖拽移动（click-through 保持关闭）；
6. 必须提供托盘退出；
7. capabilities 保持最小；
8. 网络、AI、输入和媒体通过 ports 预留，而不提前实现；
9. Windows 代码隔离到 platform/windows；
10. 使用 workspace 和严格依赖方向支持后续分模块 vibe coding。

按照本文阶段推进，可以先快速获得稳定的 Windows v0.0.1，同时避免未来加入聊天、语音、视觉和网络能力时推翻整个工程。
