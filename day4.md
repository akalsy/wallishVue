# Vue 3 面试 5 天复习计划 — Day 4：性能优化与工程化

> 面向中高级前端岗位，以 Vue 3 + Composition API 为主线，兼顾 Vue 2 知识对比与工程化（Pinia / Vue Router / Vite）。

---

## Day 4 主题：性能优化与工程化

| 核心考点 | 面试频率 |
|----------|----------|
| 虚拟 DOM Diff 算法 | ★★★★☆ |
| v-once / v-memo | ★★★★☆ |
| 异步组件与代码分割 | ★★★★★ |
| Vite 构建优化 | ★★★★☆ |
| SSR 基础 | ★★★☆☆ |
| 防抖与节流 | ★★★☆☆ |
| 长列表虚拟滚动 | ★★★☆☆ |
| 资源加载优化（图片、字体、CSS） | ★★★☆☆ |

---

# 1. 虚拟 DOM 与 Diff 算法

## 1.1 虚拟 DOM 是什么

虚拟 DOM（VNode）是一个用 JavaScript 对象模拟真实 DOM 节点的轻量对象。Vue 在渲染前先对比新旧虚拟 DOM，再把差异最小化地应用到真实 DOM 上。

```js
// 简化版 VNode 结构
{
  type: 'div',
  props: { id: 'app', class: 'container' },
  children: [
    { type: 'span', props: null, children: 'Hello' }
  ]
}
```

## 1.2 Vue 3 Diff 算法的核心改进

| 特性 | 说明 |
|------|------|
| **同层比较** | 只比较同层级节点，避免跨层递归，复杂度从 O(n³) 降到 O(n) |
| **静态提升（hoistStatic）** | 编译时把静态节点提升到 render 函数外，多次渲染复用同一个 VNode，跳过 diff |
| **块（Block）追踪** | 编译器为包含动态绑定的模板生成“块”，只追踪块内动态节点，忽略静态子树 |
| **PatchFlag** | 编译时在 VNode 上打标记，标明该节点哪些属性可能变化（如 class、style、text），diff 时只检查标记位 |

### Vue 2 vs Vue 3 Diff

- **Vue 2**：全量 diff，即使静态内容也会递归遍历对比，性能开销较大。
- **Vue 3**：基于块（Block）和静态标记，动态节点更少、比对范围更窄，大幅提升列表和嵌套组件渲染性能。

## 1.3 `key` 的作用（与 Day 1 呼应）

`key` 给 Diff 算法提供节点身份，避免在列表增删时错误复用 DOM。数组增删排序时，推荐使用稳定唯一 ID，不要使用 `index`。

---

# 2. 模板性能优化指令

## 2.1 `v-once`

只渲染一次，后续数据变化不再更新。适合**完全静态**或**仅首屏需要**的内容。

```vue
<div v-once>
  <p>这个内容只会渲染一次</p>
  <p>{{ staticText }}</p>
</div>
```

适用场景：页脚版权、首屏不变的欢迎语、不会更新的配置展示。

> 注意：`v-once` 作用于子树，子组件内部如果依赖响应式数据，可能不会如预期更新，需谨慎使用。

## 2.2 `v-memo`（Vue 3.2+）

缓存模板渲染结果。当依赖项未变化时，跳过该子树的重新渲染。

```vue
<template>
  <ul>
    <li
      v-for="item in largeList"
      :key="item.id"
      v-memo="[item.value]"
    >
      {{ item.value }}
    </li>
  </ul>
</template>
```

- 数组内任意一项变化，该模板才会重新渲染；
- 数组为空 `[]` 时表示永不更新；
- 适合大列表中单行开销较大、局部数据频繁变化但整体结构不变的场景。

### `v-once` vs `v-memo`

| 指令 | 行为 | 适用场景 |
|------|------|----------|
| `v-once` | 渲染一次，永不更新 | 真正静态内容 |
| `v-memo` | 依赖变化时才重新渲染 | 大列表单行、局部动态内容 |

---

# 3. 异步组件与代码分割

## 3.1 `defineAsyncComponent`

按需加载组件，首屏不包含该组件代码，减小初始包体积。

```vue
<script setup>
import { defineAsyncComponent } from 'vue'

const AsyncSearchResult = defineAsyncComponent(() => 
  import('./components/AsyncSearchResult.vue')
)
</script>

<template>
  <AsyncSearchResult />
</template>
```

### 高级配置

```js
const AsyncSearchResult = defineAsyncComponent({
  loader: () => import('./AsyncSearchResult.vue'),
  loadingComponent: LoadingSpinner,      // 加载中显示
  errorComponent: ErrorBox,              // 加载失败显示
  delay: 200,                            // 延迟 200ms 再显示 loading，避免闪烁
  timeout: 3000,                         // 超时时间
  suspensible: true,                     // 允许被 Suspense 捕获（Vue 3.3+ 默认 true）
  onError(error, retry, fail, attempts) {
    if (error.message.match(/fetch/) && attempts <= 3) {
      retry()                            // 重试
    } else {
      fail()                             // 显示 errorComponent
    }
  }
})
```

## 3.2 路由级代码分割（与 Day 3 呼应）

```js
const routes = [
  {
    path: '/search',
    component: () => import('@/views/SearchPage.vue'),
    meta: { preload: true }   // 可配合构建插件做预加载
  }
]
```

## 3.3 Preload 与 Prefetch

Vite 构建时，对异步组件会自动生成 `<link rel="modulepreload">`：

- **preload**：高优先级，当前页面可能需要的资源；
- **prefetch**：低优先级，后续页面可能需要的资源，空闲时加载。

可在 `vite.config.ts` 中调整：

```js
build: {
  rollupOptions: {
    output: {
      manualChunks(id) {
        if (id.includes('node_modules')) {
          return 'vendor'   // 第三方库单独打包
        }
      }
    }
  }
}
```

---

# 4. Vite 构建优化

## 4.1 为什么 Vite 快

- **开发环境**：基于 ESM，浏览器按需加载模块，无需打包，启动极快；
- **生产环境**：使用 Rollup + esbuild 进行打包，压缩与 tree-shaking 效率高。

## 4.2 常见优化手段

### 1. 手动代码分割（`manualChunks`）

```js
// vite.config.ts
export default defineConfig({
  build: {
    rollupOptions: {
      output: {
        manualChunks(id) {
          if (id.includes('vue-router')) return 'vue-router'
          if (id.includes('pinia')) return 'pinia'
          if (id.includes('node_modules')) return 'vendor'
        }
      }
    }
  }
})
```

### 2. Tree-shaking

- 默认开启（ESM 模块）；
- 避免副作用导致无法 tree-shaking：在 `package.json` 中声明 `"sideEffects": false`；
- 只引入需要的函数，如 `import { ref } from 'vue'` 而不是 `import * as Vue from 'vue'`。

### 3. 环境变量

Vite 只暴露以 `VITE_` 开头的变量到客户端：

```js
// .env
VITE_API_BASE_URL=https://api.example.com

// 代码中
import.meta.env.VITE_API_BASE_URL
```

### 4. 分析构建产物

```bash
npm run build
# 查看 dist/ 目录体积
# 或使用 rollup-plugin-visualizer 分析包体积
```

---

# 5. SSR（服务端渲染）基础

## 5.1 什么是 SSR

SSR 是指在服务器端预渲染 Vue 组件为 HTML 字符串，发送给浏览器后，客户端再“激活”（hydrate）这些 HTML，使其变成可交互的 Vue 应用。

```text
CSR:   浏览器下载 JS → 渲染空壳 → 请求数据 → 渲染内容（首屏慢，SEO 差）
SSR:   服务端渲染完整 HTML → 浏览器直接显示内容 → hydrate 绑定事件（首屏快，SEO 好）
```

## 5.2 Vue 3 SSR 核心概念

- `@vue/server-renderer`：官方 SSR 渲染器；
- `createSSRApp`：创建 SSR 应用实例；
- `renderToString`：将组件渲染为 HTML 字符串；
- Hydration：客户端接收 HTML 后，通过 `hydrate` 挂载事件监听，恢复交互能力。

```js
// 服务端伪代码
import { createSSRApp } from 'vue'
import { renderToString } from '@vue/server-renderer'
import App from './App.vue'

const app = createSSRApp(App)
const html = await renderToString(app)
```

## 5.3 SSR 的优缺点

| 优点 | 缺点 |
|------|------|
| 首屏加载快（FCP 更早） | 构建与部署复杂度高 |
| SEO 友好（搜索引擎能直接抓取 HTML） | 服务器 CPU/内存负担增加 |
| 对移动端弱网更友好 | 部分浏览器 API（window、document）在服务端不可用 |

## 5.4 与 SSG 的区别

- **SSR**：每次请求都在服务端实时渲染（适合动态数据频繁变化的站点）。
- **SSG**：构建时预先生成静态 HTML（适合博客、文档等内容较静态的站点）。

Vue 3 中 SSR 通常配合 **Nuxt 3** 使用，面试时了解概念即可，除非岗位明确要求 SSR 经验。

---

# 6. 其他常见性能优化

## 6.1 防抖（debounce）与节流（throttle）

### 防抖：在连续事件触发后，等待一段时间没有新事件才执行

适合：搜索输入框、窗口resize

```js
function debounce(fn, delay) {
  let timer = null
  return function (...args) {
    clearTimeout(timer)
    timer = setTimeout(() => fn.apply(this, args), delay)
  }
}

// Vue 组件中使用
<script setup>
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const query = ref('')
const results = ref([])

const handleSearch = debounce(async (val) => {
  if (!val.trim()) return
  results.value = await invoke('search_wallpapers', { keyword: val, count: 18 })
}, 300)
</script>

<template>
  <input v-model="query" @input="handleSearch(query)" />
</template>
```

### 节流：固定时间间隔内只执行一次

适合：滚动监听、鼠标移动、点击防重复

```js
function throttle(fn, delay) {
  let last = 0
  return function (...args) {
    const now = Date.now()
    if (now - last >= delay) {
      last = now
      fn.apply(this, args)
    }
  }
}
```

## 6.2 图片优化

- **懒加载**：使用 `loading="lazy"` 或 `IntersectionObserver`；
- **响应式图片**：`srcset` / `sizes` 根据屏幕密度加载不同尺寸；
- **格式**：优先使用 WebP / AVIF，提供 fallback；
- **占位**：加载前显示骨架屏或 blur placeholder。

```vue
<img 
  src="placeholder.jpg" 
  data-src="wallpaper.jpg" 
  class="lazy" 
  loading="lazy" 
  alt="壁纸"
/>
```

## 6.3 长列表虚拟滚动

当列表超过几百项时，只渲染可视区域内的 DOM，离屏节点不创建。

推荐库：`vue-virtual-scroller`、`vue-virtual-scroller` 等。

```vue
<template>
  <RecycleScroller
    class="scroller"
    :items="wallpapers"
    item-size="200"
    key-field="id"
    v-slot="{ item }"
  >
    <WallpaperCard :item="item" />
  </RecycleScroller>
</template>
```

原理：维护一个固定数量的 DOM 池，滚动时复用并更新数据。

## 6.4 事件委托

在父元素上统一监听事件，通过 `event.target` 判断触发源，减少监听器数量。

```vue
<ul @click="handleItemClick">
  <li v-for="item in items" :key="item.id">{{ item.name }}</li>
</ul>
```

---

# 7. wallish 项目结合建议

1. **搜索输入框防抖**：给 `homeQuery` 的 `@input` 绑定防抖函数，避免每次输入都调用 Tauri 命令。
2. **图片懒加载**：给壁纸预览图和搜索结果图添加 `loading="lazy"`，或自定义 `v-lazy` 指令。
3. **大列表虚拟滚动**：如果收藏列表或搜索结果较多，尝试引入虚拟滚动组件。
4. **组件懒加载**：给 `CounterPage`、`SearchPage`、`VideoDownload` 等不常用页面组件加 `defineAsyncComponent`，配合 `Suspense` 显示加载占位。
5. **分析构建产物**：执行 `npm run build`，查看 `dist/` 中各 JS/CSS 体积，确认是否有未按需引入的大体积第三方库。
6. **v-memo**：在搜索结果列表的每一项中尝试 `v-memo="[item.url]"`，减少不相关数据变化时的重复渲染。

---

# 8. Day 4 自测清单

- [ ] 能画出 Vue 3 Diff 算法的核心改进（块追踪、静态提升、PatchFlag）
- [ ] 能说清 `v-once` 与 `v-memo` 的区别及适用场景
- [ ] 能写出 `defineAsyncComponent` 的完整配置（loading / error / delay / timeout）
- [ ] 能解释路由级代码分割与组件级代码分割的区别
- [ ] 能列举 Vite 构建优化的 3 种以上手段
- [ ] 能解释 SSR 与 CSR 的区别，并说出 SSR 的优缺点
- [ ] 能写出防抖与节流函数，并说明适用场景
- [ ] 能说清长列表虚拟滚动的原理
- [ ] 能解释 `loading="lazy"` 与 `IntersectionObserver` 图片懒加载的区别
- [ ] 能说出 Vite 中 `VITE_` 前缀环境变量的作用

---

# 9. 建议练习（结合 wallish 项目）

1. 给 `App.vue` 的搜索输入框加一个 300ms 防抖，减少 `invoke("search_wallpapers")` 调用频率。
2. 给壁纸预览图和搜索缩略图添加原生 `loading="lazy"`。
3. 尝试把 `SearchPage` 改为异步组件，配合 `Suspense` 显示搜索加载占位。
4. 在 `vite.config.ts` 中添加 `manualChunks`，把 `vue`、`vue-router`、`pinia` 单独打包，再执行 `npm run build` 对比 `dist/` 体积变化。
5. 如果条件允许，给收藏列表或搜索结果引入虚拟滚动组件，观察滚动性能变化。

---

> 下一阶段：Day 5 — 手写题与综合实战（手写简易响应式、手写简易 Vue Router、手写简易 Pinia、项目架构与常见问题排查）。