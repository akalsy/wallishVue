# Vue 2 / Vue 3 项目性能优化详解

> 面向中高级前端岗位与真实项目调优。本文从「加载性能 → 代码层面 → 运行时渲染 → 构建工程化 → 监控度量」五个维度拆解优化手段，同时标注 **Vue 2 / Vue 3 的差异点**（Vue 3 编译期优化单独成章），并给出可落地的配置与代码示例，适合面试深挖与项目复盘。

---

## 目录

- [1. 优化总纲：先度量，再优化](#1-优化总纲先度量再优化)
- [2. 加载性能优化](#2-加载性能优化)
- [3. 代码层面优化（通用）](#3-代码层面优化通用)
- [4. 运行时与渲染优化](#4-运行时与渲染优化)
- [5. 构建与工程化优化](#5-构建与工程化优化)
- [6. Vue 2 专属优化点](#6-vue-2-专属优化点)
- [7. Vue 3 专属优化点（编译期 + 组合式）](#7-vue-3-专属优化点编译期--组合式)
- [8. 监控与度量](#8-监控与度量)
- [9. 优化 Checklist](#9-优化-checklist)
- [10. 面试速答清单](#10-面试速答清单)

---

## 1. 优化总纲：先度量，再优化

性能优化最忌「凭感觉优化」。正确姿势是 **度量 → 定位瓶颈 → 针对性优化 → 回归验证**。

### 1.1 关注的核心指标

| 指标 | 含义 | 目标 |
|------|------|------|
| **FCP**（First Contentful Paint） | 首次内容绘制 | < 1.8s |
| **LCP**（Largest Contentful Paint） | 最大内容绘制 | < 2.5s |
| **TTI**（Time to Interactive） | 可交互时间 | < 3.8s |
| **TBT**（Total Blocking Time） | 总阻塞时间 | < 200ms |
| **CLS**（Cumulative Layout Shift） | 累积布局偏移 | < 0.1 |
| **首屏时间 / 白屏时间** | 用户视角的加载体验 | 业务自定义 |

### 1.2 常用度量工具

- **Lighthouse / PageSpeed Insights**：一次性体检，给出评分与建议。
- **Chrome DevTools Performance 面板**：火焰图定位长任务、重绘重排。
- **Chrome DevTools Network 面板**：看资源体积、瀑布流、加载时机。
- **web-vitals 库**：在真实用户环境（RUM）采集 FCP/LCP/CLS 等。
- **Vue DevTools**：看组件渲染次数、耗时（Performance 面板 + 组件高亮更新）。
- **`webpack-bundle-analyzer` / `rollup-plugin-visualizer`**：分析产物体积构成。

### 1.3 优化维度总览

```
┌─────────────────────────────────────────────────────┐
│  加载性能：更快看到 & 更快可用                          │
│   代码分割 / 懒加载 / 预加载 / 体积压缩 / 缓存 / CDN     │
├─────────────────────────────────────────────────────┤
│  代码层面：写得对，减少无谓开销                         │
│   v-if/v-show / key / computed / 响应式粒度 / 销毁清理  │
├─────────────────────────────────────────────────────┤
│  运行时渲染：减少 patch 与重渲染成本                    │
│   虚拟列表 / keep-alive / v-once / 节流防抖 / 异步更新  │
├─────────────────────────────────────────────────────┤
│  构建工程化：产物更小更快                              │
│   按需引入 / tree-shaking / 分包 / 缓存 / 现代模式      │
├─────────────────────────────────────────────────────┤
│  Vue 3 编译优化：静态提升 / patchFlag / Block / v-memo │
└─────────────────────────────────────────────────────┘
```

---

## 2. 加载性能优化

### 2.1 路由懒加载（代码分割）

按路由拆分 chunk，首屏只加载当前路由代码。

```js
// Vue Router 3 / Vue 2
const routes = [
  {
    path: '/about',
    component: () => import(/* webpackChunkName: "about" */ '@/views/About.vue')
  }
]

// Vue Router 4 / Vue 3（写法一致，推荐配合魔法注释分组）
const routes = [
  {
    path: '/user',
    component: () => import(/* webpackChunkName: "user" */ '@/views/User.vue')
  }
]
```

> 注意：**不要再把第三方库挂到全局**（Vue 2 时代常见 `Vue.use` 全量引入组件库），应改用按需引入。

### 2.2 组件异步加载

非首屏的重组件（弹窗、图表、富文本编辑器）用异步组件，按需加载。

```js
// Vue 2
const HeavyChart = () => import('@/components/HeavyChart.vue')
export default { components: { HeavyChart } }

// Vue 3 + defineAsyncComponent（可配 loading / error / delay）
import { defineAsyncComponent } from 'vue'
const HeavyChart = defineAsyncComponent({
  loader: () => import('@/components/HeavyChart.vue'),
  delay: 200,
  loadingComponent: Loading,
  errorComponent: ErrorComp,
  timeout: 3000
})
```

### 2.3 组件库按需引入

```js
// Vue 2 + Element UI（babel-plugin-component）
import { Button, Select } from 'element-ui'
Vue.use(Button).use(Select)

// Vue 3 + Element Plus（unplugin-vue-components 自动按需）
// vite.config.ts
import Components from 'unplugin-vue-components/vite'
import { ElementPlusResolver } from 'unplugin-vue-components/resolvers'
export default {
  plugins: [
    Components({ resolvers: [ElementPlusResolver()] })
  ]
}
```

### 2.4 图片优化

- **懒加载**：`<img loading="lazy">` 或 `vant/lazyload`、`vue-lazyload`。
- **格式**：优先 `webp` / `avif`，配合 `<picture>` 兜底。
- **尺寸**：按实际展示尺寸出图，避免大图缩小显示。
- **雪碧图 / 图标字体 / SVG symbol**：减少请求数。
- **CDN + 对象存储**：图片走 CDN，开启长缓存。

```html
<img src="a.webp" loading="lazy" decoding="async" width="400" height="300" alt="" />
```

### 2.5 首屏优化：SSR / 预渲染 / 骨架屏

- **SSR（服务端渲染）**：Nuxt 2/3、Vite SSR、Vue 官方 `vue-server-renderer`，解决首屏白屏与 SEO。
- **预渲染（Prerender）**：`prerender-spa-plugin`（webpack）/ `vite-plugin-prerender`，适合少量静态页。
- **骨架屏**：`vue-skeleton-webpack-plugin` 或手写骨架组件，缩短「白屏→有内容」的感知时间。

### 2.6 资源压缩与传输

- **Gzip / Brotli**：Nginx 开启 `gzip on` 或 `brotli on`（Brotli 压缩率更高）。
- **HTTP 缓存**：静态资源 `Cache-Control: max-age=31536000, immutable` + 文件名 hash。
- **CDN 加速**：静态资源放 CDN，就近分发。
- **HTTP/2 / HTTP/3**：多路复用，减少握手开销。

### 2.7 预加载 / 预连接

```html
<!-- 预连接 DNS / TCP -->
<link rel="preconnect" href="https://cdn.example.com" crossorigin />
<link rel="dns-prefetch" href="https://cdn.example.com" />

<!-- 预加载关键资源（当前页确定要用的） -->
<link rel="preload" href="/fonts/main.woff2" as="font" type="font/woff2" crossorigin />

<!-- 预获取下一步可能要用的（空闲时加载） -->
<link rel="prefetch" href="/js/about.[hash].js" />
```

Webpack 魔法注释也能声明预加载：

```js
import(/* webpackPrefetch: true */ './views/Next.vue')
import(/* webpackPreload: true */ './views/Critical.vue')
```

---

## 3. 代码层面优化（通用）

### 3.1 v-if 与 v-show 的选择

| 场景 | 选择 | 原因 |
|------|------|------|
| 频繁切换显隐 | `v-show` | 只切 CSS `display`，不销毁重建 DOM |
| 初始不渲染 / 切换少 | `v-if` | 惰性渲染，减少初始开销与组件实例 |

### 3.2 v-for 必须加 key，且不要和 v-if 同用

```html
<!-- ✅ 用唯一 id 作 key -->
<li v-for="item in list" :key="item.id">{{ item.name }}</li>

<!-- ❌ 用 index 作 key：列表增删/排序时会导致错误复用、状态错乱 -->
<li v-for="(item, i) in list" :key="i">{{ item.name }}</li>
```

```html
<!-- ❌ v-if 和 v-for 同元素：v-for 优先级更高，每次循环都判断，浪费 -->
<li v-for="item in list" v-if="item.visible" :key="item.id">

<!-- ✅ 用 computed 先过滤，或用 template 包裹 -->
<li v-for="item in visibleList" :key="item.id">
```

> Vue 3 中 `v-if` 优先级 **高于** `v-for`（Vue 2 相反），因此 `v-if` 里往往拿不到 `v-for` 的作用域变量，更加剧了「不要在同一个元素上使用」的原则。

### 3.3 合理使用 computed / methods / watch

- **computed**：有缓存，依赖不变不重算，适合「派生状态」。**不要在模板里写复杂表达式或调用方法做计算**——`{{ formatPrice(price) }}` 每次重渲染都会执行，改用 computed。
- **methods**：无缓存，用于事件处理或需要实时求值的逻辑。
- **watch**：处理副作用（异步、开销大的操作），避免在 computed 里做副作用。

```js
// ❌ 模板中调用方法，每次更新都执行
computed: { }
// 模板：{{ getFullName() }}

// ✅ 用 computed 缓存
computed: {
  fullName () { return this.firstName + ' ' + this.lastName }
}
```

### 3.4 控制响应式数据粒度

**原则：不是所有数据都需要响应式**。非响应式数据（纯展示、常量配置、不需要驱动视图的大数据）应避免被劫持。

```js
// Vue 2：Object.freeze 冻结大数据，observe 会因不可扩展而跳过
export default {
  data () {
    return {
      list: Object.freeze(hugeArray) // 冻结后不劫持，省初始化与内存
    }
  }
}

// Vue 3：用 shallowRef / markRaw / shallowReactive
import { shallowRef, markRaw, shallowReactive } from 'vue'
const bigData = shallowRef(hugeArray)          // 只有 .value 整体替换才响应
const chartInstance = markRaw(echarts.init(el)) // 标记永不响应式
```

### 3.5 避免频繁创建响应式对象 / 内联对象

```html
<!-- ❌ 每次渲染都创建新对象作为 prop，触发子组件无谓更新 -->
<Child :config="{ size: 10, color: 'red' }" />

<!-- ✅ 抽到 data/computed 中复用 -->
<Child :config="config" />
```

### 3.6 及时销毁副作用，防内存泄漏

```js
// Vue 2
mounted () {
  this.timer = setInterval(this.poll, 1000)
  window.addEventListener('resize', this.onResize)
  this.$once('hook:beforeDestroy', () => {   // 或用 beforeDestroy 钩子
    clearInterval(this.timer)
    window.removeEventListener('resize', this.onResize)
  })
}

// Vue 3
import { onMounted, onBeforeUnmount } from 'vue'
onMounted(() => { window.addEventListener('resize', onResize) })
onBeforeUnmount(() => { window.removeEventListener('resize', onResize) })
```

要清理的典型对象：**定时器、事件监听、WebSocket、IntersectionObserver、ResizeObserver、第三方实例（ECharts/地图/编辑器）**。

### 3.7 拆分组件 & 合理拆包

- 大组件拆小，缩小重渲染范围（数据变化只影响局部子树）。
- 列表项 `v-for` 的场景尽量独立成子组件，配合 `key` 减少 diff 范围。
- 与业务无关的通用组件可 `keep-alive` 或做缓存。

### 3.8 v-once 与静态内容

```html
<!-- 内容永远不会变，只渲染一次，后续更新跳过 -->
<span v-once>{{ staticText }}</span>
```

---

## 4. 运行时与渲染优化

### 4.1 虚拟列表（长列表优化）

一次性渲染上万条 DOM 会严重卡顿。虚拟列表只渲染「可视区域 + 缓冲区」的少量节点，滚动时动态复用。

```bash
# 成熟方案
npm i vue-virtual-scroller        # Vue 2 / 3 通用
npm i vue-virtual-scroll-list     # 备选
```

```html
<!-- Vue 2 / 3 示例（vue-virtual-scroller） -->
<RecycleScroller
  class="list"
  :items="bigList"
  :item-size="50"
  key-field="id"
  v-slot="{ item }"
>
  <div class="row">{{ item.name }}</div>
</RecycleScroller>
```

原理：监听滚动容器的 `scrollTop`，计算可视区间 `[startIndex, endIndex]`，只渲染这段数据的 DOM，并用 `transform: translateY` 或上下 `padding` 撑起总高度。

> 同理，**大数据表格**要用分页或虚拟滚动；**大量图片**要懒加载。

### 4.2 keep-alive 缓存组件

对于频繁切换、重建成本高的组件（路由页、Tab 面板），用 `keep-alive` 保留实例，避免重复创建和销毁。

```html
<!-- Vue 2 -->
<keep-alive :include="['UserList', 'OrderList']" :max="10">
  <router-view />
</keep-alive>

<!-- Vue 3（写法一致） -->
<router-view v-slot="{ Component }">
  <keep-alive :include="cachedViews">
    <component :is="Component" />
  </keep-alive>
</router-view>
```

**注意**：被缓存组件不会触发 `destroyed`/`unmounted`，进入时改走 `activated`/`deactivated`，副作用清理逻辑要相应调整。

### 4.3 节流 / 防抖

高频事件（滚动、resize、输入、mousemove）务必节流防抖，避免每帧触发重计算或请求。

```js
// 防抖：停止触发后 n 毫秒才执行（搜索输入）
function debounce (fn, delay = 300) {
  let timer
  return (...args) => {
    clearTimeout(timer)
    timer = setTimeout(() => fn.apply(this, args), delay)
  }
}

// 节流：每 n 毫秒最多执行一次（滚动监听）
function throttle (fn, interval = 100) {
  let last = 0
  return (...args) => {
    const now = Date.now()
    if (now - last >= interval) {
      last = now
      fn.apply(this, args)
    }
  }
}
```

### 4.4 避免不必要的重渲染

- **减少响应式数据的读写频次**，批量修改后再统一触发。
- **利用异步更新队列**：同一 tick 内多次改数据只渲染一次（Vue 2/Watcher、Vue 3/scheduler 都已内置）。
- **大计算用 `requestIdleCallback` / Web Worker** 挪出主线程，避免长任务阻塞渲染。

```js
// Web Worker 处理大数据（避免主线程卡顿）
const worker = new Worker(new URL('./heavy.worker.js', import.meta.url))
worker.postMessage(bigData)
worker.onmessage = (e) => { formatter.value = e.data }
```

### 4.5 事件处理函数复用

模板中避免内联箭头函数（每次渲染都创建新函数，且影响子组件 `props` 比较）：

```html
<!-- ❌ 每次渲染新建函数 -->
<button @click="() => handleClick(item.id)">点我</button>

<!-- ✅ 用方法 + 传参（Vue 3 编译器还会自动缓存事件 handler） -->
<button @click="handleClick(item.id)">点我</button>
```

> Vue 3 编译器会缓存事件处理函数（见 7.2），但显式写法仍是好习惯。

### 4.6 合理使用 fragment / 减少无意义包裹

减少无意义的包裹 DOM（如多余的 `div`），Vue 3 支持多根节点（Fragment），可减少层级、减轻 diff 与样式负担。

---

## 5. 构建与工程化优化

### 5.1 生产环境构建

```js
// Webpack：确保生产模式，自动开启压缩、tree-shaking
// vue.config.js
module.exports = {
  productionSourceMap: false, // 不生成 sourcemap（或改用 source-map 仅用于监控上报）
  css: { extract: true }      // CSS 提取成独立文件
}
```

```js
// Vite：build 默认生产优化，可关闭 sourcemap 减小体积
// vite.config.ts
export default {
  build: {
    sourcemap: false,
    minify: 'esbuild',        // 默认，快；也可 terser
    target: 'es2015',
    chunkSizeWarningLimit: 500
  }
}
```

### 5.2 代码分割与分包

```js
// Webpack splitChunks：把 vue/vuex/vue-router 等公共依赖拆成 vendor
// vue.config.js
module.exports = {
  configureWebpack: {
    optimization: {
      splitChunks: {
        chunks: 'all',
        cacheGroups: {
          vue: {
            test: /[\\/]node_modules[\\/](vue|vuex|vue-router)[\\/]/,
            name: 'vue-vendor',
            priority: 20
          },
          vendors: {
            test: /[\\/]node_modules[\\/]/,
            name: 'vendors',
            priority: 10
          }
        }
      }
    }
  }
}
```

```ts
// Vite 手动分包
// vite.config.ts
export default {
  build: {
    rollupOptions: {
      output: {
        manualChunks: {
          'vue-vendor': ['vue', 'vue-router', 'pinia']
        }
      }
    }
  }
}
```

### 5.3 Tree Shaking

- 使用 ES Module（`import/export`）而非 CommonJS，才能被静态分析摇树。
- `package.json` 标注 `"sideEffects": false`（或列出有副作用的文件），让打包器放心裁剪。
- 组件库按需引入（见 2.3），避免全量打包。

### 5.4 构建缓存

```js
// Webpack 5 持久化缓存，二次构建显著提速
// vue.config.js（webpack5）
module.exports = {
  configureWebpack: {
    cache: { type: 'filesystem' }
  }
}
```

Vite 使用 esbuild 预构建 + 依赖缓存（`node_modules/.vite`），冷启动后二次极快。

### 5.5 体积分析

```bash
# Webpack
npm i -D webpack-bundle-analyzer
# vue.config.js 中 new BundleAnalyzerPlugin()

# Vite
npm i -D rollup-plugin-visualizer
```

```ts
import { visualizer } from 'rollup-plugin-visualizer'
export default {
  plugins: [visualizer({ open: true, gzipSize: true })]
}
```

通过可视化找出「体积大头」（如 `moment`、`lodash`、全量图标库），用轻量替代（`dayjs`、按需 lodash、SVG 按需）。

### 5.6 依赖优化

- 用 `dayjs` 替换 `moment`（体积从 ~290KB 降到 ~2KB）。
- `lodash` 按需引入：`import debounce from 'lodash/debounce'` 或 `lodash-es`。
- 图标按需：`@iconify` 或 SVG symbol，避免全量图标字体。
- 大库评估：是否有更轻的替代、能否 CDN 外链、能否懒加载。

### 5.7 现代化构建

- **Vite**：开发用原生 ESM + esbuild 预构建，HMR 极快；生产用 Rollup 打包。
- **Webpack 5**：持久化缓存、模块联邦（微前端）、更好的 tree-shaking。
- **esbuild / SWC** 替代 Babel 做转译，构建速度提升数倍。

---

## 6. Vue 2 专属优化点

| 优化点 | 说明 |
|--------|------|
| `Object.freeze` | 冻结不需要响应式的大数据，跳过 `defineProperty` 劫持，降低初始化与内存开销 |
| 函数式组件 `functional: true` | 无状态、无实例，渲染开销更低，适合纯展示的叶子组件 |
| `Vue.observable` | 轻量创建响应式对象（替代 Vuex 做简单共享状态） |
| 避免 `$set/$delete` 滥用 | 提前在 `data` 中声明好所有字段，减少运行时 `$set` |
| 路由懒加载 + 组件异步 | 见第 2 节 |
| `keep-alive` + `activated` | 缓存高频页面，注意副作用清理 |
| `v-if` 惰性渲染大组件 | 非首屏重组件用 `v-if` 延迟渲染 |

```js
// 函数式组件（Vue 2）
export default {
  functional: true,
  props: ['item'],
  render (h, { props }) {
    return h('div', props.item.name)
  }
}
```

```js
// Vue.observable 轻量状态
import Vue from 'vue'
export const store = Vue.observable({ count: 0 })
export const mutations = {
  add () { store.count++ }
}
```

> **注意**：Vue 2 的响应式是「属性级 `defineProperty` + 递归劫持」，初始化时对大对象/深对象开销明显，所以 `Object.freeze`、控制数据层级、减少 `data` 体量对它收益更大（详见 `vue2-reactivity.md`）。

---

## 7. Vue 3 专属优化点（编译期 + 组合式）

Vue 3 除通用手段外，最大优势是**编译期优化**：把很多运行时的 diff/依赖收集工作前置到编译阶段。

### 7.1 静态提升（hoistStatic）

模板中不含响应式绑定的**静态节点/属性**会被提升到 `render` 函数外部，只创建一次，不再参与每次渲染。

```html
<div>
  <p class="static">纯静态文本</p>   <!-- 被提升，constants 复用 -->
  <p>{{ dynamic }}</p>              <!-- 动态，每次参与 diff -->
</div>
```

### 7.2 补丁标志（patchFlag）与 Block Tree

- 编译时为动态节点打上 **patchFlag**（如 `TEXT`=文本、`CLASS`=class、`PROPS`=动态属性、`NEED_PATCH`）。
- 运行时 diff 直接**根据 patchFlag 精确更新**，跳过静态部分，无需逐个属性对比。
- **Block Tree**：把模板切成若干 Block，diff 时只遍历动态节点，复杂度从「全树遍历」降到「动态节点级别」。

同时，**事件处理函数会被缓存**（`_cache`），避免每次渲染新建函数。

### 7.3 v-memo：细粒度记忆

`v-memo` 可缓存一段子树的渲染结果，只有依赖数组变化时才重新 patch（类似 `useMemo`），适合大列表中的性能热点。

```html
<!-- 只有 item.id 或 selected 变化才重新渲染该行 -->
<div v-for="item in list" :key="item.id" v-memo="[item.id === selected]">
  <ExpensiveRow :item="item" />
</div>
```

### 7.4 shallowRef / shallowReactive / markRaw

减少无谓的深层响应式开销：

```ts
import { shallowRef, shallowReactive, markRaw } from 'vue'

// 只对 .value 整体替换响应，内部对象不做深层劫持
const list = shallowRef([...huge])
list.value = newArr           // 触发
list.value.push(x)            // 不触发（内部未响应式）

// 只对第一层属性响应
const state = shallowReactive({ a: 1, nested: { b: 2 } })
state.a = 2                   // 触发
state.nested.b = 3            // 不触发（如需手动参考 markRaw）

// 永久标记为不需要响应式（如第三方实例、大常量对象）
const chart = markRaw(echarts.init(el))
```

### 7.5 更好的 Tree-shaking

Vue 3 所有 API（`ref`、`computed`、`watch`、组件）都支持命名导入，未被使用的会被摇掉；`defineComponent`、`<script setup>` 编译产物更精简。这也是 Vue 3 基础包更小的原因之一。

### 7.6 其他

- **Teleport**：把弹窗/抽屉渲染到 `body`，避免深层嵌套带来的样式与重排开销。
- **Suspense**：统一管理异步依赖的加载态（实验性，配合异步组件）。
- **`<script setup>` + 组合式函数**：逻辑复用更轻，避免 `mixins` 命名冲突与隐式依赖，利于按功能拆分与懒加载。
- **`v-once` + 编译缓存**：静态内容零开销。
- **`app.config.performance = true`**：开启组件性能追踪，配合 Vue DevTools 看渲染耗时。

---

## 8. 监控与度量

### 8.1 运行时性能采集

```ts
// web-vitals：采集核心指标并上报
import { onLCP, onFCP, onCLS, onINP } from 'web-vitals'
const report = ({ name, value, rating }) => {
  navigator.sendBeacon('/api/perf', JSON.stringify({ name, value, rating }))
}
onLCP(report); onFCP(report); onCLS(report); onINP(report)
```

### 8.2 自定义埋点（首屏、接口、路由）

```js
// 首屏时间：performance.now() 在 mounted / 首屏接口返回后打点
performance.mark('first-screen')
const perf = performance.getEntriesByName('first-screen')[0]

// 路由切换耗时（Vue Router 全局守卫）
router.beforeEach((to, from, next) => {
  window.__routeStart = performance.now()
  next()
})
router.afterEach(() => {
  console.log('路由耗时', performance.now() - window.__routeStart)
})
```

### 8.3 错误与异常监控

- 全局 `app.config.errorHandler`（Vue 3）/ `Vue.config.errorHandler`（Vue 2）。
- `window.onerror` / `unhandledrejection` 捕获 JS 异常。
- 接入 Sentry / 阿里云 ARMS 等做聚合。

### 8.4 Vue 组件级性能

```ts
// Vue 3 开启性能追踪
app.config.performance = true   // 组件在 DevTools Performance 面板可见耗时
```

Vue DevTools 的 Performance 面板能看每个组件的渲染次数与耗时，快速定位「渲染热点」。

---

## 9. 优化 Checklist

**加载性能**
- [ ] 路由懒加载 / 组件异步加载
- [ ] 组件库按需引入、图标按需
- [ ] 图片懒加载 + webp + 合理尺寸 + CDN
- [ ] 首屏 SSR / 预渲染 / 骨架屏
- [ ] Gzip/Brotli、HTTP 缓存、HTTP/2、CDN
- [ ] 关键资源 preload、下一步 prefetch

**代码层面**
- [ ] `v-for` 加稳定 key，不与 `v-if` 混用
- [ ] 高频显隐用 `v-show`，惰性渲染用 `v-if`
- [ ] 派生状态用 computed，避免模板内调方法
- [ ] 非响应式大数据用 `Object.freeze` / `shallowRef` / `markRaw`
- [ ] 组件拆分，缩小重渲染范围
- [ ] 定时器 / 监听 / 第三方实例及时销毁

**运行时渲染**
- [ ] 长列表虚拟滚动、大表格分页
- [ ] 高频切换组件 `keep-alive`
- [ ] 滚动/resize/输入 节流防抖
- [ ] 大数据计算用 Worker / requestIdleCallback
- [ ] Vue 3 静态内容用 `v-once`，列表热点用 `v-memo`

**构建工程化**
- [ ] 生产模式 + 关闭 sourcemap（或仅监控用）
- [ ] 合理分包（vendor 拆分）、tree-shaking
- [ ] 体积分析，替换重依赖（moment→dayjs 等）
- [ ] 构建缓存（webpack5 filesystem / vite 预构建）
- [ ] 评估 Vite / Webpack5 / SWC 等现代方案

**监控度量**
- [ ] Lighthouse 打分 + web-vitals 真实用户采集
- [ ] 首屏/路由/接口 打点
- [ ] 错误监控接入（errorHandler / onerror / Sentry）

---

## 10. 面试速答清单

**Q1：Vue 项目怎么做性能优化？（整体思路）**
A：分五个维度——①加载：路由懒加载、按需引入、图片优化、SSR/预渲染、Gzip/CDN；②代码：v-for 加 key、v-if/v-show 合理选择、computed 缓存、控制响应式粒度、及时销毁副作用；③运行时：虚拟列表、keep-alive、节流防抖、Worker；④构建：分包、tree-shaking、体积分析、缓存；⑤监控：Lighthouse + web-vitals 度量后再优化。

**Q2：v-if 和 v-show 的区别与选择？**
A：`v-if` 是真正的条件渲染，切换时销毁/重建 DOM 与组件，惰性、初始开销小；`v-show` 只切换 `display`，切换成本低但初始必渲染。频繁切换用 v-show，初始不渲染或切换少用 v-if。

**Q3：为什么 v-for 要用 key，为什么不用 index？**
A：key 帮助 diff 算法正确复用节点、减少销毁重建。用 index 作 key，在列表增删/排序时会造成节点错误复用、组件状态错乱（如输入框内容错位），所以要用唯一且稳定的 id。

**Q4：Vue 3 相比 Vue 2 有哪些性能提升？**
A：①编译期优化：静态提升、patchFlag、Block Tree、事件缓存，运行时 diff 只处理动态节点；②Tree-shaking 更好，按需引入；③响应式改用 Proxy，惰性代理、支持增删属性与集合；④`v-memo`、`shallowRef`、`markRaw` 提供细粒度控制；⑤`<script setup>` 产物更精简。

**Q5：computed 为什么能优化性能？**
A：computed 基于依赖缓存，依赖不变时重复访问直接返回缓存值（Vue 2 靠 lazy Watcher 的 dirty 标记，Vue 3 靠 effect 的 dirty），避免在模板里写复杂表达式或调方法导致的重复计算。

**Q6：如何处理长列表卡顿？**
A：用虚拟滚动（vue-virtual-scroller / 自研），只渲染可视区 + 缓冲区节点，滚动时动态复用；大数据表格用分页或虚拟滚动；同时给列表项稳定 key、拆分组件缩小 diff 范围。

**Q7：keep-alive 的原理与注意点？**
A：缓存组件实例，切换时保留状态、避免重建。注意被缓存组件不会触发 destroyed/unmounted，需用 activated/deactivated 管理副作用；可用 include/exclude 和 max 控制缓存范围。

**Q8：如何减小打包体积？**
A：路由懒加载分包、组件库按需引入、tree-shaking（ESM + sideEffects）、替换重依赖（moment→dayjs、lodash 按需）、体积分析定位大头、关闭 sourcemap、图片/CDN 外链、开启 gzip/brotli。

**Q9：Vue 3 的 patchFlag 是什么？**
A：编译期给动态节点打的标记（文本、class、props 等），运行时 diff 只根据 flag 精确更新对应部分，跳过静态内容，大幅降低 diff 成本；配合 Block Tree 只遍历动态节点。

**Q10：如何度量优化效果？**
A：开发期用 Lighthouse、Performance 面板、bundle-analyzer；线上用 web-vitals 采集 FCP/LCP/CLS/INP 等真实指标，配合首屏/路由/接口打点与错误监控，形成「度量→优化→回归」闭环。

---

> 配套阅读：`vue2-reactivity.md`、`vue3-reactivity.md`（响应式原理，理解优化为何有效的基础）。三篇结合可覆盖「Vue 性能优化」「响应式原理」类面试的深挖点。
