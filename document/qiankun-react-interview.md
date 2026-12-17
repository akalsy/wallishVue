# qiankun + React 微前端面试题详解

> 面向中高级前端岗位，覆盖 **微前端概念与方案选型 → qiankun 核心原理（沙箱 / 样式隔离 / HTML Entry / 生命周期 / 通信）→ React 主/子应用接入实战 → 常见踩坑** 四大板块。每题按「核心结论 → 原理解析 → 代码/配置示例 → 追问」组织，文末附速答清单。qiankun 以 2.x 为准，React 覆盖 17/18 差异。

---

## 目录

- [第一部分：微前端基础](#第一部分微前端基础)
  - [1. 什么是微前端？解决什么问题](#1-什么是微前端解决什么问题)
  - [2. 微前端方案对比](#2-微前端方案对比)
  - [3. 为什么选 qiankun](#3-为什么选-qiankun)
- [第二部分：qiankun 核心原理](#第二部分qiankun-核心原理)
  - [4. qiankun 与 single-spa 的关系](#4-qiankun-与-single-spa-的关系)
  - [5. qiankun 的整体运行原理](#5-qiankun-的整体运行原理)
  - [6. 应用加载流程与生命周期](#6-应用加载流程与生命周期)
  - [7. HTML Entry 原理](#7-html-entry-原理)
  - [8. JS 沙箱原理（三种沙箱）](#8-js-沙箱原理三种沙箱)
  - [9. CSS 样式隔离方案](#9-css-样式隔离方案)
  - [10. 应用间通信](#10-应用间通信)
  - [11. 路由与 activeRule](#11-路由与-activerule)
  - [12. 预加载 prefetch](#12-预加载-prefetch)
  - [13. 应用缓存与保活](#13-应用缓存与保活)
- [第三部分：React 接入 qiankun](#第三部分react-接入-qiankun)
  - [14. React 子应用如何接入](#14-react-子应用如何接入)
  - [15. React 主应用如何注册子应用](#15-react-主应用如何注册子应用)
  - [16. 主/子应用路由如何处理](#16-主子应用路由如何处理)
  - [17. React 18 与 qiankun 的兼容问题](#17-react-18-与-qiankun-的兼容问题)
  - [18. 双 React 实例与版本冲突](#18-双-react-实例与版本冲突)
  - [19. 样式与状态共享](#19-样式与状态共享)
- [第四部分：常见踩坑](#第四部分常见踩坑)
- [第五部分：面试速答清单](#第五部分面试速答清单)

---

# 第一部分：微前端基础

## 1. 什么是微前端？解决什么问题

**核心结论**：微前端（Micro-Frontend）是把一个大型前端应用**按业务域拆分成多个可独立开发、独立构建、独立部署的小应用**，再由一个「主应用（基座）」把它们组装成一个整体，运行时可共存、可切换的架构风格。

**它解决的问题**：

| 痛点 | 微前端如何解决 |
|------|----------------|
| 巨石应用难维护 | 按业务拆分，各自独立仓库/团队 |
| 技术栈历史包袱 | 不同子应用可用不同框架/版本（Vue2 + React + Vue3 共存） |
| 发布耦合 | 子应用**独立构建、独立部署**，互不影响 |
| 团队协作冲突 | 各团队负责自己的子应用，边界清晰 |
| 增量升级 | 老系统逐步用新技术重写，平滑迁移 |

**与 iframe 的本质区别**：iframe 是「硬隔离」，但路由、通信、弹窗层级、SEO、性能都受限；微前端追求「软隔离 + 体验统一」，本质是一个 SPA 里动态加载/卸载子应用。

**追问：什么场景适合/不适合微前端？**
- 适合：多团队协作的中大型平台、需新旧系统共存、需按业务独立发布。
- 不适合：小团队/小项目（引入成本大于收益）、对极致性能敏感的场景（额外加载/沙箱开销）。

---

## 2. 微前端方案对比

| 方案 | 隔离性 | 技术栈无关 | 接入成本 | 特点/缺点 |
|------|--------|-----------|----------|-----------|
| **iframe** | 强（完全隔离） | ✅ | 低 | 路由/通信/弹窗/刷新体验差，性能不佳，不推荐做正经微前端 |
| **single-spa** | 弱 | ✅ | 高 | 鼻祖，只提供路由调度，沙箱/样式隔离需自己搞 |
| **qiankun**（阿里） | 较强（JS 沙箱 + 样式隔离） | ✅ | 中 | 基于 single-spa，开箱即用沙箱/样式隔离/HTML Entry，生态成熟 |
| **Module Federation**（Webpack5） | 弱（模块级共享） | ✅ | 中 | 构建时共享模块，适合共享依赖/组件；运行时隔离弱，无沙箱 |
| **micro-app**（京东） | 较强（类 WebComponent） | ✅ | 低 | 基于 CustomElement + 虚拟沙箱，接入简单 |
| **wujie**（无界，腾讯） | 强（iframe 沙箱 + 代理） | ✅ | 低 | 用 iframe 做 JS 沙箱，WebComponent 渲染，隔离强、性能好 |
| **Web Components** | 中 | ✅ | 中 | 原生组件隔离，生态/通信/路由较弱 |

**追问：qiankun 和 Module Federation 的区别？**
- qiankun 是 **运行时**集成：主应用运行时 fetch 子应用 HTML/JS 并沙箱执行，子应用是完整独立应用，隔离强。
- Module Federation 是 **构建时/运行时** 模块共享：通过 `remotes` 加载远程模块，适合「共享组件/依赖」，但**没有沙箱和样式隔离**，本质是模块级集成而非应用级集成。
- 实践中常结合：业务应用用 qiankun，公共依赖/组件用 Module Federation 共享。

---

## 3. 为什么选 qiankun

- **开箱即用的沙箱**：JS 沙箱（Proxy）+ 样式隔离，无需自己实现隔离。
- **技术栈无关**：子应用可以是 React/Vue/Angular 任意框架，只要导出标准生命周期。
- **HTML Entry**：子应用接入几乎零改造（按普通 SPA 开发，qiankun 解析其 HTML）。
- **成熟稳定**：蚂蚁内部大规模使用，社区生态好，文档完善。
- **基于 single-spa**：路由调度经过验证。

局限：沙箱并非绝对安全（对 `document`、部分全局对象劫持不完整），对某些依赖全局的库可能需要额外处理；React 18 的 `createRoot` 需注意卸载。

---

# 第二部分：qiankun 核心原理

## 4. qiankun 与 single-spa 的关系

**核心结论**：**qiankun 是 single-spa 的二次封装/增强**，在 single-spa「路由调度 + 生命周期」能力之上，补齐了 **HTML Entry、JS 沙箱、样式隔离、应用通信、预加载** 等能力。

- **single-spa 负责**：监听路由变化，根据注册的 `activeRule` 决定加载/卸载哪个子应用，调用子应用的 `bootstrap/mount/unmount` 生命周期。
- **qiankun 在 single-spa 基础上额外提供**：
  - `import-html-entry`：直接加载子应用 HTML，自动解析出 JS/CSS 并执行（不用自己配 entry JS 地址）。
  - JS 运行时沙箱（隔离全局变量）。
  - CSS 样式隔离（scoped / shadow DOM）。
  - `initGlobalState` 全局通信。
  - `loadMicroApp` 手动加载、预加载等。

**一句话**：single-spa 解决「应用怎么调度」，qiankun 再加「应用怎么隔离与通信」。

---

## 5. qiankun 的整体运行原理

```text
主应用 registerMicroApps([...], lifeCycles) + start()
   │
   ▼
① 路由劫持（single-spa 重写 pushState/replaceState + 监听 popstate/hashchange）
   ▼
② 路由变化 → 匹配各子应用的 activeRule
   ▼
③ 命中某子应用 → 通过 import-html-entry：
     fetch 子应用 HTML → 解析出 HTML 模板 / JS 列表 / CSS 列表
   ▼
④ 创建运行时沙箱（proxySandbox）→ 在沙箱里执行子应用的 JS
     执行过程中子应用注册了 bootstrap/mount/unmount 生命周期
   ▼
⑤ 执行子应用 bootstrap（只执行一次）
   ▼
⑥ 将子应用 HTML 模板塞进主应用的容器（container）→ 执行 mount，子应用渲染
   ▼
⑦ 路由切走 → 执行 unmount，清空容器、销毁沙箱副作用
   ▼
⑧ 再次进入 → 若已缓存则直接 mount（不重新 fetch/执行 JS）
```

**要点**：qiankun 的核心 = **single-spa 路由调度** + **import-html-entry 资源加载** + **沙箱执行 JS** + **容器渲染 HTML**。

---

## 6. 应用加载流程与生命周期

子应用需导出 **三个生命周期**（可以是函数数组或返回 Promise 的函数）：

```js
// 子应用入口文件（如 index.js）
let root = null

export async function bootstrap () {
  console.log('应用初始化（只执行一次）')
}

export async function mount (props) {
  // props 含 container（DOM 容器）、主应用下发的通信方法等
  root = ReactDOM.createRoot(props.container.querySelector('#root'))
  root.render(<App {...props} />)
}

export async function unmount () {
  root.unmount()
  root = null
  // 清理副作用：定时器、事件监听等
}

// qiankun 2.x 可选：更新钩子
export async function update (props) {}
```

**生命周期执行时机**

| 生命周期 | 时机 | 次数 |
|----------|------|------|
| `bootstrap` | 应用首次加载时 | 一次 |
| `mount` | 每次进入（路由命中） | 多次 |
| `unmount` | 每次离开（路由切走） | 多次 |
| `update` | 主应用手动调用 `updateMicroApp` 时 | 按需 |

**registerMicroApps 的全局钩子**：`beforeLoad` / `beforeMount` / `afterMount` / `beforeUnmount` / `afterUnmount`，用于埋点、加 loading、鉴权等。

追问：`mount` 的 `props.container` 是什么？
是 qiankun 在主应用里为子应用分配的一个 DOM 容器（`<div id="__qiankun_microapp_wrapper_for_xxx__">`），子应用应把它当作自己的根节点进行渲染，而不是直接用 `document.getElementById('root')`（否则可能挂到错误的 DOM）。

---

## 7. HTML Entry 原理

**核心结论**：qiankun 用 **`import-html-entry`** 库实现「HTML Entry」——直接以子应用的 **HTML 文件**作为入口，运行时 fetch 该 HTML，解析出其中的 `<script>` 和 `<style>`，再在沙箱中执行/注入。

**流程**：

```text
fetch(子应用 entry: http://child.com/index.html)
   ▼
用正则 / 解析器解析 HTML：
   - 提取 <script src> 列表（外链 JS）
   - 提取 <style> / <link rel=stylesheet>
   - 提取 <body> 内的 HTML 作为 template
   ▼
执行处理：
   - CSS：以 <style> 形式动态注入 document.head（配合样式隔离）
   - JS：在沙箱环境中 eval/执行，子应用在此过程完成生命周期注册
   ▼
返回 { template, execScripts, getExternalScripts, getExternalStyleSheets }
   ▼
qiankun 把 template 塞进容器，触发 mount
```

**优点**：子应用**几乎零改造**——按正常 SPA 开发（有 `index.html`、打包出 JS/CSS）即可接入，不像 single-spa 要求子应用额外暴露 entry 地址。

**注意**：所以子应用的 `publicPath`（资源基础路径）必须正确，否则 HTML 里引用的相对路径 JS/CSS 会 404（见踩坑章节）。

---

## 8. JS 沙箱原理（三种沙箱）

**核心目的**：多个子应用运行在同一 `window` 下，沙箱要**隔离全局变量**（子应用 `window.xxx = 1` 不污染主应用和其他子应用），并在卸载时清理副作用。

qiankun 提供三种沙箱，对应不同浏览器能力：

### 8.1 snapshotSandbox（快照沙箱，降级方案）

- **适用**：不支持 `Proxy` 的老浏览器（IE）。
- **原理**：子应用激活时，**遍历 `window` 快照一份**；子应用挂载期间直接改真实 `window` 并记录变更；卸载时对比快照，**把 window 恢复原状**（还原被改的属性、删除新增的属性）。
- **缺点**：会污染真实 `window`（运行期间），且**只能同时运行一个子应用**。

```text
激活：diff = 快照 window 的属性
运行：直接改 window，记录修改/新增
卸载：用快照还原 window（删除新增 + 还原修改）
```

### 8.2 legacySandbox（单实例 Proxy 沙箱）

- **适用**：支持 Proxy、但同一时间只跑一个子应用。
- **原理**：用 `Proxy` 代理 `window`，记录 `addedPropsMap`（新增）、`modifiedPropsMap`（修改）、`currentUpdatedPropsValueMap`；激活时把上次的值重新赋到 window，卸载时还原。仍会污染真实 window（但能精确还原）。

### 8.3 proxySandbox（多实例 Proxy 沙箱，默认推荐）

- **适用**：支持 Proxy，**可同时运行多个子应用**。
- **原理**：为每个子应用创建一个「**假的 window（fakeWindow）**」对象；子应用读全局变量时，**先查 fakeWindow，没有再查真实 window**；写全局变量时，**只写到自己的 fakeWindow**，完全不动真实 window。
- **优点**：**互不污染**（每个子应用有自己的 fakeWindow）、支持多实例同时运行、卸载即丢弃 fakeWindow，无还原成本。

```js
// 简化示意
const fakeWindow = Object.create(null)
const sandbox = new Proxy(fakeWindow, {
  get (target, key) {
    if (key in target) return target[key]      // 先读自己的
    return window[key]                          // 再兜底读真实 window
  },
  set (target, key, value) {
    target[key] = value                         // 写只写到 fakeWindow
    return true
  }
})
```

**如何选择**：qiankun 默认 `proxySandbox`（支持多实例）；老浏览器降级 `snapshotSandbox`。

**追问：沙箱能完全隔离吗？**
不能。`document`、`location`、某些浏览器原生对象难以完整劫持；部分通过 `document` 直接操作 DOM、或依赖真实 `window` 行为的库可能绕过沙箱，需要额外处理。

---

## 9. CSS 样式隔离方案

qiankun 提供两种模式（通过 `start({ sandbox: { experimentalStyleIsolation / strictStyleIsolation } })` 配置）：

| 方案 | 配置 | 原理 | 优缺点 |
|------|------|------|--------|
| **scoped 样式隔离** | `experimentalStyleIsolation: true` | 运行时给子应用的 CSS 选择器**加上子应用容器前缀属性**，如 `.title` → `div[data-qiankun="app1"] .title` | 隔离相对轻量，**不支持嵌套/伪类等复杂场景**，动态插入的样式可能漏 |
| **Shadow DOM 隔离** | `strictStyleIsolation: true` | 把子应用包在 **Shadow DOM** 里，样式天然作用域隔离 | 隔离彻底，但**弹窗/下拉等挂到 body 的元素无法显示**，第三方库兼容问题多 |

**默认建议**：一般开 `experimentalStyleIsolation`（scoped）即可；或团队约定 **CSS 命名规范（BEM）+ CSS Module + 前缀** 从源头避免冲突。

**追问：为什么 strictStyleIsolation（Shadow DOM）不推荐？**
子应用里很多组件库的弹窗、下拉、Message 会 `appendChild` 到 `document.body`，而 Shadow DOM 外的元素拿不到 Shadow DOM 内的样式，导致样式丢失；且 Shadow DOM 与部分第三方库、`querySelector` 行为有差异。

---

## 10. 应用间通信

qiankun 提供两种官方方式 + 一种常用补充：

### 10.1 props 传参（主 → 子，简单）

```js
// 主应用注册时，通过 props 下发
registerMicroApps([{ name: 'react-app', entry: '//localhost:3001', container: '#subapp',
  activeRule: '/react',
  props: { userInfo: { name: 'Tom' }, onMessage: (msg) => console.log(msg) }
}])
```

```js
// 子应用 mount 中通过 props 接收
export async function mount (props) {
  const { userInfo, onMessage } = props
  // ...
}
```

### 10.2 initGlobalState（官方全局状态，双向）

```js
// 主应用
import { initGlobalState } from 'qiankun'
const actions = initGlobalState({ theme: 'light', user: null })
actions.onGlobalStateChange((state, prev) => {
  console.log('状态变化', state, prev)
}, true) // true 表示立即触发一次

actions.setGlobalState({ theme: 'dark' })

// 子应用（qiankun 会把 actions 挂到 props 上）
export async function mount (props) {
  props.onGlobalStateChange((state, prev) => {
    // 子应用内响应全局状态变化
  }, true)
  props.setGlobalState({ user: { name: 'Jerry' } })
}
```

原理：`initGlobalState` 内部维护一份 state + 一组监听回调，`setGlobalState` 合并 state 并通知所有监听者。

### 10.3 EventBus（补充，复杂事件）

针对点对点事件，常自己基于 `mitt` / `EventEmitter` 封装一个事件总线，通过 props 下发。

**追问：全局状态通信有什么坑？**
`initGlobalState` 的 state 是**浅合并**，且只有「主应用的 actions」能感知完整变化；子应用的 `props.setGlobalState` 本质也是调用同一套机制。深层对象修改要注意不可变更新（返回新对象），否则监听不触发。

---

## 11. 路由与 activeRule

**核心结论**：qiankun 通过 **`activeRule`** 匹配决定当前激活哪个子应用，底层靠 single-spa 劫持路由。

- 主应用路由变化时，single-spa 会遍历注册的应用，命中的 `activeRule` 就 mount，失配的就 unmount。
- `activeRule` 可以是**路径前缀字符串**（`/react`）、**函数** `(location) => location.pathname.startsWith('/react')`，或**数组**。

```js
registerMicroApps([
  { name: 'react-app', entry: '//localhost:3001', container: '#subapp',
    activeRule: '/react' },   // pathname 以 /react 开头即激活
])
```

**路由带来的关键约束**：

1. **子应用路由 basename 必须与 activeRule 对齐**，否则子应用内部路由跳转会和主应用冲突。
2. qiankun 劫持了 `history.pushState/replaceState`，子应用的路由跳转会被感知，主应用据此切换应用。
3. 子应用**独立运行**时没有 basename，接入主应用时要有 basename → 需兼容「双模式」（见踩坑）。

---

## 12. 预加载 prefetch

**核心结论**：预加载在主应用**空闲时**提前 fetch 子应用的资源（HTML/JS/CSS），缩短首次进入子应用的等待时间。

```js
import { start } from 'qiankun'

start({
  prefetch: true,          // 首次 mount 后预加载所有子应用
  // 或 'all'：立即预加载所有
  // 或函数：自定义预加载时机，返回要预加载的应用名
  prefetch: (apps) => apps.map(a => a.name)
})
```

- `true`：主应用首次渲染完成后，**空闲时**预加载全部子应用。
- `'all'`：`start` 立即预加载全部。
- 函数：自定义（如只预加载高频子应用）。

追问：预加载会不会浪费带宽？
预加载只在空闲时进行，且资源有缓存（再次进入直接命中缓存）；可只预加载高频子应用，避免一次性拉全部。

---

## 13. 应用缓存与保活

- **默认**：子应用卸载（unmount）但**已加载的 JS 会缓存**（再次进入不重新 fetch/执行，直接 mount），因为 qiankun 缓存了应用的 `template`、脚本执行结果与生命周期。
- **状态保活**：qiankun 本身 `unmount` 会卸载 DOM，若想保留子应用状态（如切换 Tab 回来还在原位置），需要 `loadMicroApp` + 手动控制 mount/unmount，或用 `keep-alive` 思路自己维护容器显隐。

**手动加载 loadMicroApp**：

```js
import { loadMicroApp } from 'qiankun'
const microApp = loadMicroApp({
  name: 'react-app',
  entry: '//localhost:3001',
  container: '#subapp',
  props: {}
})
// 可通过 microApp.mount() / microApp.unmount() / microApp.update(props) 手动控制
```

**要点**：`registerMicroApps` 是「路由驱动」自动挂载；`loadMicroApp` 是「代码驱动」手动挂载，适合弹窗里嵌子应用、需要精细控制生命周期的场景。

---

# 第三部分：React 接入 qiankun

## 14. React 子应用如何接入

React 子应用接入 qiankun 需要做 **三件事**：导出生命周期、配置打包格式（UMD）、设置 publicPath。

### 14.1 导出生命周期

```jsx
// src/index.js（子应用入口）
import React from 'react'
import ReactDOM from 'react-dom'
import App from './App'

let root = null

// 独立运行时的挂载（当子应用被单独启动时）
function render (props = {}) {
  const { container } = props
  const dom = container
    ? container.querySelector('#root')
    : document.getElementById('root')
  // React 17：
  ReactDOM.render(<App />, dom)
  // React 18：root = ReactDOM.createRoot(dom); root.render(<App />)
}

// 判断是否运行在 qiankun 环境下
if (!window.__POWERED_BY_QIANKUN__) {
  render()
}

export async function bootstrap () {}

export async function mount (props) {
  // 关键：使用 qiankun 提供的 container，而不是固定的 #root
  render(props)
}

export async function unmount (props) {
  const { container } = props
  const dom = container
    ? container.querySelector('#root')
    : document.getElementById('root')
  // React 17：
  ReactDOM.unmountComponentAtNode(dom)
  // React 18：root.unmount()
}
```

**要点**

- 通过 `window.__POWERED_BY_QIANKUN__` 判断运行环境：**独立运行**直接 render；**被 qiankun 挂载**则走生命周期。
- `mount` 必须用 **`props.container`** 定位渲染节点，不能用全局 `#root`（否则多实例会冲突）。
- `unmount` 里务必调用卸载 API，清理副作用（定时器、监听、订阅）。

### 14.2 打包成 UMD（子应用需暴露生命周期到 window）

qiankun 需要在子应用加载后能拿到 `bootstrap/mount/unmount`，因此子应用的打包产物必须是 **UMD** 格式（挂到 window 上）。

```js
// config-overrides.js（craco）或 webpack 配置
module.exports = {
  webpack: (config) => {
    config.output.library = 'react-app'          // 打包出的全局变量名
    config.output.libraryTarget = 'umd'          // 必须是 umd
    config.output.publicPath = 'http://localhost:3001/' // 关键：资源的绝对路径
    return config
  }
}
```

> CRA 项目常配合 `react-app-rewired` + `customize-cra` 或 `craco` 覆盖 webpack；Vite 项目则用 `vite-plugin-qiankun` 或手动配置 `build.lib` + `format: 'umd'`。

### 14.3 跨域（子应用允许主应用 fetch 其 HTML）

主应用要 fetch 子应用的 HTML/JS，子应用 dev server 必须允许跨域：

```js
// 子应用 dev server 设置响应头
headers: {
  'Access-Control-Allow-Origin': '*'
}
```

**追问：为什么 `publicPath` 一定要设成绝对地址？**
子应用是被主应用在**主应用的域名**下加载的，若 `publicPath` 是相对路径，HTML 里的 JS/CSS 会相对于主应用域名解析 → 404。设为子应用自己的绝对地址才能正确加载。

---

## 15. React 主应用如何注册子应用

```jsx
// 主应用入口
import React from 'react'
import { registerMicroApps, start, initGlobalState } from 'qiankun'

// 全局通信（可选）
const actions = initGlobalState({ theme: 'light' })
actions.onGlobalStateChange((state) => console.log('global state', state))

registerMicroApps(
  [
    {
      name: 'react-app',
      entry: '//localhost:3001',        // 子应用地址（HTML 入口）
      container: '#subapp-container',    // 主应用里承载子应用的 DOM 容器
      activeRule: '/react',              // 命中 /react 时激活
      props: { actions }                 // 下发给子应用的 props
    }
  ],
  {
    beforeLoad: [app => console.log('before load', app.name)],
    beforeMount: [app => console.log('before mount', app.name)],
    afterUnmount: [app => console.log('after unmount', app.name)]
  }
)

start({
  prefetch: true,
  sandbox: { experimentalStyleIsolation: true } // scoped 样式隔离
})
```

主应用的 index.html（或布局组件）里要有对应容器：

```html
<div id="subapp-container"></div>
```

**追问：主应用 start 的时机？**
应在**主应用挂载后**（React `useEffect`/`componentDidMount` 里）调用 `start()`，确保容器 DOM 已存在，且避免路由初始匹配时序问题。

---

## 16. 主/子应用路由如何处理

**核心结论**：activeRule 与子应用路由的 `basename` 要对齐；主/子路由要「分段清楚、互不抢占」。

- 主应用用 `BrowserRouter`，`/` 是首页，`/react/*` 交给子应用。
- 子应用接入主应用时用 `basename="/react"`，独立运行时用 `basename="/"`。

```jsx
// 子应用：根据是否在 qiankun 中决定 basename
import { BrowserRouter, Routes, Route } from 'react-router-dom'

const basename = window.__POWERED_BY_QIANKUN__ ? '/react' : '/'

function App () {
  return (
    <BrowserRouter basename={basename}>
      <Routes>
        <Route path="/" element={<Home />} />
        <Route path="/detail/:id" element={<Detail />} />
      </Routes>
    </BrowserRouter>
  )
}
```

**关键约束**

1. **子应用 basename = activeRule**（都是 `/react`），否则子应用内 `navigate('/detail')` 会跳成 `/detail`，脱离微应用、导致路由错乱。
2. **主应用路由不要「吃掉」子应用路径**：主应用若也监听 `*`，要保证对其余路径放行，不要渲染 404。
3. 一个子应用完全占用某个前缀（如 `/react/*`），其他子应用用不同前缀（`/vue/*`），**前缀不重叠**即可互不干扰。

追问：hash 路由能用 qiankun 吗？
可以，但 `activeRule` 需匹配 hash（如 `#/react`），且主应用也用 hash 模式；实践更推荐 BrowserRouter + 服务器配置 history 兜底，hash 会带来 URL 观感和跳转的额外复杂度。

---

## 17. React 18 与 qiankun 的兼容问题

**核心结论**：React 18 的 `ReactDOM.createRoot` 是「并发渲染」的根，qiankun 2.x 早期对它支持有一些坑，主要体现在 **卸载和重复 mount**。

### 常见问题

1. **`unmountComponentAtNode` 已废弃**：React 18 下需保存 `root` 实例并调用 `root.unmount()`，而不是 `unmountComponentAtNode`。
2. **重复 `createRoot` 同一节点报错**：同一个 DOM 节点不能被 `createRoot` 两次；mount/unmount 频繁切换时要保证每次 unmount 真正卸载并置空 `root`，下次 mount 重新 `createRoot`。
3. **未卸载导致内存泄漏 & 重复渲染**：忘记 `root.unmount()` 会造成容器里残留旧 React 树。

```jsx
// React 18 正确写法
import { createRoot } from 'react-dom/client'
let root = null

export async function mount (props) {
  const dom = props.container ? props.container.querySelector('#root')
                              : document.getElementById('root')
  root = createRoot(dom)
  root.render(<App />)
}

export async function unmount () {
  if (root) {
    root.unmount()
    root = null           // 必须置空，避免复用时复用已卸载的 root
  }
}
```

追问：React 18 严格模式下效果？
`React.StrictMode` 会**双重调用** `useEffect` 等（开发环境），若副作用没正确清理会表现异常；与 qiankun 无关，但接入调试时要留意。

---

## 18. 双 React 实例与版本冲突

**核心结论**：主应用和子应用**各自打包了一份 React**，运行时是**两个独立的 React 实例**，通常没问题（各自独立渲染）。但若「主应用把 React 组件/Context 传给子应用」或「共享依赖」就会出现实例不一致的问题。

**典型问题**：

1. **Context 无法跨应用传递**：主应用的 `Provider` 对子应用（另一份 React）无效，因为 Context 对象在两个 React 实例里是不同的。
2. **Hooks 报错 `Invalid hook call`**：通常是「多份 React 副本」导致，需保证单实例。
3. **共享组件库**：若共享的组件库依赖 React，要注意它用哪一份 React。

**解决思路**：

- **通信不要用 React Context 跨应用**，改用 `initGlobalState` / EventBus / 普通 props（与框架无关）。
- 若确实需要共享组件，用 **Module Federation** 把 React 作为 `singleton` 共享依赖（`shared: { react: { singleton: true } }`），保证运行时单实例。
- 子应用内部保持自包含，不依赖主应用的 React 生态。

追问：qiankun 场景下如何保证 React 单实例？
qiankun 默认各子应用独立打包 React（不共享），这是「隔离」的正常表现；若因 Module Federation 共享依赖导致重复，需在 `shared` 里声明 `singleton: true` + 版本兼容范围。

---

## 19. 样式与状态共享

**样式共享**：

- 子应用可使用主应用的 CSS 变量 / 设计 token（通过 `:root` CSS 变量天然跨应用生效），实现主题统一。
- 组件库样式各自打包，靠 qiankun 的 scoped 隔离 + 命名规范避免冲突。

**状态共享边界**：

| 需求 | 方案 |
|------|------|
| 跨应用全局状态（主题、用户信息） | `initGlobalState` |
| 一次性传参 | props |
| 事件通知（如「刷新列表」） | EventBus（mitt） |
| 各应用内部状态 | 各自状态库（Redux/Zustand/Pinia） |

**要点**：**不要把 React Context/Redux store 直接跨应用共享**（实例不通用），跨应用统一走 qiankun 的与框架无关的通信方案。

---

# 第四部分：常见踩坑

### 1. 子应用资源 404
- **现象**：子应用 JS/CSS 加载失败。
- **原因**：`publicPath` 用了相对路径，在主应用域名下解析错误。
- **解决**：设 `publicPath` 为子应用绝对地址；生产环境用 CDN 域名。

### 2. 子应用路由跳转到主应用/白屏
- **原因**：子应用 `basename` 与 `activeRule` 不一致。
- **解决**：两者保持一致（如都为 `/react`），子应用内跳转自动带 basename。

### 3. 切换回来状态丢失
- **原因**：unmount 卸载了 DOM。
- **解决**：用 `loadMicroApp` 手动控制或容器显隐做保活，或接受重挂载并在子应用里持久化关键状态。

### 4. 弹窗/Message 样式丢失（strictStyleIsolation）
- **原因**：Shadow DOM 隔离后，挂到 body 的弹窗拿不到样式。
- **解决**：改用 scoped 隔离（`experimentalStyleIsolation`），或统一弹窗挂载容器。

### 5. 全局变量污染 / 某些库异常
- **原因**：沙箱对部分全局对象拦截不完整，或库强依赖真实 window。
- **解决**：尽量在生命周期内初始化第三方库；必要时用 `avoidEscape`/调整沙箱配置；把库初始化放到 mount、销毁放到 unmount。

### 6. 重复 mount 报「createRoot 已存在」
- **原因**：React 18 `unmount` 未正确执行或未置空 root。
- **解决**：unmount 中 `root.unmount(); root = null`。

### 7. keep-alive 与路由缓存
- qiankun 官方不带 keep-alive，需要自己实现「容器保留 + 显隐切换」或用 `loadMicroApp` 管理实例。

### 8. 主应用与子应用样式互相污染
- 开 `experimentalStyleIsolation` + 子应用 CSS Modules/BEM 命名 + 避免全局标签选择器。

### 9. 部署后子应用跨域
- 子应用静态资源服务器要允许跨域（`Access-Control-Allow-Origin`），否则主应用 fetch 其 HTML 被拦截。

### 10. 子应用本地开发 404 / 白屏
- 确认子应用 dev server 已启动、端口正确、`entry` 地址正确、`activeRule` 与访问路径匹配。

---

# 第五部分：面试速答清单

1. **微前端是什么**：把大应用拆成可独立开发/构建/部署的子应用，主应用运行时组装，解决巨石应用、技术栈共存、独立发布问题。
2. **方案对比**：iframe（强隔离但体验差）、single-spa（调度）、qiankun（调度+沙箱+样式隔离）、Module Federation（模块共享、无沙箱）、micro-app/wujie（新方案）。
3. **qiankun 与 single-spa**：qiankun 基于 single-spa，额外提供 HTML Entry、JS 沙箱、样式隔离、通信、预加载。
4. **qiankun 原理**：路由劫持匹配 activeRule → import-html-entry fetch 解析 HTML → 沙箱执行 JS → 容器渲染 → 生命周期管理。
5. **生命周期**：bootstrap（一次）、mount（多次）、unmount（多次）、update（按需）；全局钩子 beforeLoad/beforeMount/afterMount 等。
6. **HTML Entry**：以子应用 HTML 为入口，fetch 后解析 JS/CSS，零改造接入；依赖正确的 publicPath。
7. **三种沙箱**：snapshotSandbox（快照、降级 IE、单实例）、legacySandbox（Proxy 单实例）、proxySandbox（fakeWindow、多实例、默认）。
8. **样式隔离**：`experimentalStyleIsolation`（scoped 加属性前缀）、`strictStyleIsolation`（Shadow DOM，弹窗有问题）。
9. **通信**：props（主→子）、`initGlobalState`（全局双向）、EventBus（事件）；不要用 React Context 跨应用。
10. **activeRule**：字符串前缀/函数/数组，决定命中激活；子应用 basename 必须与之对齐。
11. **预加载**：prefetch true/'all'/函数，空闲时提前拉子应用资源。
12. **loadMicroApp vs registerMicroApps**：前者代码手动控制、后者路由自动驱动。
13. **React 子应用接入三件事**：导出生命周期（用 props.container 渲染）、打包成 UMD（library+libraryTarget）、设绝对 publicPath。
14. **React 18 兼容**：用 createRoot + root.unmount()，unmount 后置空 root，避免重复 createRoot 报错。
15. **双 React 实例**：主/子各一份 React，Context 不通用；共享依赖用 Module Federation singleton。
16. **路由**：BrowserRouter + basename（qiankun 环境为 activeRule，独立运行为 /）；主/子前缀不重叠。
17. **常见坑**：publicPath 404、basename 错乱、Shadow DOM 弹窗丢样式、unmount 未清理、跨域、状态丢失。

---

> 配套阅读：`cicd-nginx-interview.md`（微前端产物部署与 Nginx 托管）、`vue-optimization.md`（构建分包与性能）。结合可覆盖「微前端 + 工程化 + 部署」综合面试专题。
