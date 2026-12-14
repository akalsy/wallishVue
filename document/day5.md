# Vue 3 面试 5 天复习计划 — Day 5：手写题与综合实战

> 面向中高级前端岗位，以 Vue 3 + Composition API 为主线，兼顾 Vue 2 知识对比与工程化（Pinia / Vue Router / Vite）。

---

## Day 5 主题：手写题与综合实战

| 核心考点 | 面试频率 |
|----------|----------|
| 手写简易响应式（reactive / effect / ref） | ★★★★★ |
| 手写简易 computed / watch | ★★★★☆ |
| 手写简易 Vue Router | ★★★★☆ |
| 手写简易 Pinia | ★★★★☆ |
| 项目架构设计与模块划分 | ★★★★☆ |
| 常见问题排查（白屏、响应式丢失、内存泄漏） | ★★★★★ |
| 高频口述题串讲 | ★★★★★ |

---

# 1. 手写简易响应式系统

> 对应 Day 1 的 `effect` / `track` / `trigger` 原理。面试常要求白板写出可运行的简化版。

## 1.1 核心数据结构

```text
targetMap: WeakMap<object, Map<key, Set<effect>>>
                │
                ├─ target (响应式对象)
                │     └─ depsMap: Map
                │           ├─ key → Set<effect>
                │           └─ key → Set<effect>
```

- 用 `WeakMap` 关联原始对象，对象被回收时依赖图可自动 GC；
- 每个属性对应一个 `Set`，存放依赖该属性的副作用函数。

## 1.2 最小实现：`reactive` + `effect`

```js
let activeEffect = null
const targetMap = new WeakMap()

function track(target, key) {
  if (!activeEffect) return
  let depsMap = targetMap.get(target)
  if (!depsMap) {
    targetMap.set(target, (depsMap = new Map()))
  }
  let dep = depsMap.get(key)
  if (!dep) {
    depsMap.set(key, (dep = new Set()))
  }
  dep.add(activeEffect)
}

function trigger(target, key) {
  const depsMap = targetMap.get(target)
  if (!depsMap) return
  const dep = depsMap.get(key)
  if (dep) {
    // 复制一份再遍历，避免执行时 Set 被修改导致漏跑/死循环
    ;[...dep].forEach((effect) => effect())
  }
}

function effect(fn) {
  const runner = () => {
    activeEffect = runner
    try {
      fn()
    } finally {
      activeEffect = null
    }
  }
  runner() // 立即执行一次，完成依赖收集
  return runner
}

function reactive(obj) {
  return new Proxy(obj, {
    get(target, key, receiver) {
      const res = Reflect.get(target, key, receiver)
      track(target, key)
      // 深层响应：访问嵌套对象时继续代理
      return res !== null && typeof res === 'object' ? reactive(res) : res
    },
    set(target, key, value, receiver) {
      const oldValue = target[key]
      const result = Reflect.set(target, key, value, receiver)
      if (oldValue !== value) {
        trigger(target, key)
      }
      return result
    }
  })
}
```

### 使用示例

```js
const state = reactive({ count: 0, user: { name: 'wallish' } })

effect(() => {
  console.log('count =', state.count)
})

state.count++          // 打印 count = 1
state.user.name = 'x'  // 若 effect 依赖了 name，也会触发
```

### 面试追问要点

| 问题 | 回答要点 |
|------|----------|
| 为什么用 `WeakMap`？ | key 为对象弱引用，无强引用阻止 GC |
| 为什么 `set` 里要比较新旧值？ | 避免相同值重复触发，减少无效更新 |
| 深层嵌套如何处理？ | `get` 时若值为对象，递归 `reactive` |
| Vue 2 为什么做不到？ | `defineProperty` 无法拦截新增/删除属性 |

---

# 2. 手写简易 `ref` / `computed` / `watch`

## 2.1 `ref`

```js
function ref(raw) {
  const wrapper = {
    get value() {
      track(wrapper, 'value')
      return raw
    },
    set value(newVal) {
      if (raw !== newVal) {
        raw = newVal
        trigger(wrapper, 'value')
      }
    }
  }
  // 标记，便于 isRef 判断（真实 Vue 用 __v_isRef）
  wrapper.__v_isRef = true
  return wrapper
}

function isRef(r) {
  return !!(r && r.__v_isRef)
}

function unref(r) {
  return isRef(r) ? r.value : r
}
```

要点：`ref` 本质是对 `{ value }` 做依赖追踪；模板中自动解包，JS 中需 `.value`。

## 2.2 `computed`

```js
function computed(getter) {
  let value
  let dirty = true // 脏检查：依赖变了才重算

  const runner = effect(() => {
    value = getter()
    dirty = false
  })

  // 上面 effect 会立刻跑；我们改成懒计算更贴近真实 Vue
  // 更完整写法：
  const obj = {
    get value() {
      if (dirty) {
        value = getter()
        dirty = false
      }
      track(obj, 'value')
      return value
    }
  }

  // 重新收集 getter 依赖：依赖变化时把 dirty 设为 true
  effect(() => {
    getter() // 触发 track
    dirty = true
    trigger(obj, 'value')
  })

  obj.__v_isRef = true
  return obj
}
```

> 面试版可只写「懒计算 + dirty 标志 + 依赖变化时 dirty = true」的思路，不必一次写出生产级调度器。

### 口述版（更稳妥）

1. `computed` 内部有一个懒执行的 `effect`；
2. 读取 `.value` 时：若 `dirty`，重新执行 getter 并收集依赖；
3. 依赖 `trigger` 时只把 `dirty = true`，不立刻重算（缓存）；
4. 下次再读 `.value` 才真正计算。

## 2.3 `watch`（简化）

```js
function watch(source, cb, options = {}) {
  let getter
  if (typeof source === 'function') {
    getter = source
  } else if (isRef(source)) {
    getter = () => source.value
  } else {
    getter = () => source // reactive 对象可配合遍历，这里简化
  }

  let oldValue
  const job = () => {
    const newValue = getter()
    cb(newValue, oldValue)
    oldValue = newValue
  }

  const runner = effect(() => {
    const val = getter()
    if (options.immediate && oldValue === undefined) {
      cb(val, undefined)
    }
    oldValue = val
  })

  // 依赖变化时执行 job（真实 Vue 会进调度队列）
  // 简化：在 trigger 路径里直接调；完整版需 scheduler
  return () => {
    /* stop：从 dep 中删除 runner */
  }
}
```

### `watch` vs `watchEffect`

| API | 特点 |
|-----|------|
| `watchEffect` | 立即执行，自动收集依赖，无 oldValue |
| `watch` | 可指定源，默认可懒执行，有 new/old，可 `deep` / `immediate` |

---

# 3. 手写简易 Vue Router

> 对应 Day 3。面试常见：Hash 模式路由 + 动态组件切换。

## 3.1 最小 Hash Router

```js
import { ref, computed, shallowRef } from 'vue'

export function createRouter(options) {
  const { routes } = options
  const currentPath = ref(window.location.hash.slice(1) || '/')

  // 当前匹配到的组件
  const current = shallowRef(null)

  function match(path) {
    return routes.find((r) => r.path === path) || routes.find((r) => r.path === '*')
  }

  function resolve() {
    const matched = match(currentPath.value)
    current.value = matched ? matched.component : null
  }

  function push(path) {
    window.location.hash = path
  }

  function replace(path) {
    const url = window.location.href.replace(/#(.*)$/, '') + '#' + path
    window.location.replace(url)
  }

  window.addEventListener('hashchange', () => {
    currentPath.value = window.location.hash.slice(1) || '/'
    resolve()
  })

  resolve()

  return {
    currentPath: computed(() => currentPath.value),
    current,
    push,
    replace,
    install(app) {
      app.config.globalProperties.$router = this
      app.provide('router', this)
    }
  }
}
```

## 3.2 `<RouterView>` / `<RouterLink>` 简化

```vue
<!-- RouterView.vue -->
<script setup>
import { inject, computed } from 'vue'
const router = inject('router')
const Comp = computed(() => router.current.value)
</script>

<template>
  <component :is="Comp" v-if="Comp" />
</template>
```

```vue
<!-- RouterLink.vue -->
<script setup>
import { inject } from 'vue'
const props = defineProps({ to: { type: String, required: true } })
const router = inject('router')
function navigate(e) {
  e.preventDefault()
  router.push(props.to)
}
</script>

<template>
  <a :href="'#' + to" @click="navigate"><slot /></a>
</template>
```

## 3.3 History 模式要点（口述）

```js
function push(path) {
  history.pushState(null, '', path)
  currentPath.value = path
  resolve()
}

window.addEventListener('popstate', () => {
  currentPath.value = window.location.pathname
  resolve()
})
```

- `pushState` / `replaceState` 不刷新页面；
- 需服务端把所有路径 fallback 到 `index.html`，否则刷新 404；
- 导航守卫可在 `push` / `resolve` 前后插入钩子（`beforeEach`）。

## 3.4 简易 `beforeEach`

```js
const guards = []

function beforeEach(fn) {
  guards.push(fn)
}

async function push(path) {
  for (const guard of guards) {
    const result = await guard(path, currentPath.value)
    if (result === false) return          // 取消导航
    if (typeof result === 'string') {     // 重定向
      return push(result)
    }
  }
  window.location.hash = path
}
```

---

# 4. 手写简易 Pinia

> 对应 Day 3。抓住「store = reactive 状态 + 方法」即可。

## 4.1 最小 `defineStore`

```js
import { reactive, computed, effectScope, toRefs } from 'vue'

const stores = new Map()

export function createPinia() {
  const pinia = {
    install(app) {
      app.provide('pinia', pinia)
      app.config.globalProperties.$pinia = pinia
    },
    _s: stores
  }
  return pinia
}

export function defineStore(id, setup) {
  return function useStore() {
    if (!stores.has(id)) {
      // Options 风格：{ state, getters, actions }
      if (typeof setup === 'object') {
        const state = reactive(setup.state ? setup.state() : {})
        const store = reactive({
          ...toRefs(state),
          ...setup.actions
        })
        // getters → computed
        if (setup.getters) {
          for (const [key, fn] of Object.entries(setup.getters)) {
            store[key] = computed(() => fn.call(store, state))
          }
        }
        stores.set(id, store)
      } else {
        // Setup 风格：() => ({ count, double, increment })
        const store = reactive(setup())
        stores.set(id, store)
      }
    }
    return stores.get(id)
  }
}
```

## 4.2 Setup 风格更贴真实用法

```js
export const useCounterStore = defineStore('counter', () => {
  const count = ref(0)
  const double = computed(() => count.value * 2)
  function increment() {
    count.value++
  }
  return { count, double, increment }
})
```

手写时要说明：

1. **单例**：同一 `id` 多次 `useStore()` 返回同一实例；
2. **响应式**：state 包在 `reactive` / `ref` 里；
3. **无 mutation**：直接改 state 或通过 action；
4. **可拆分**：多个 store 平铺，天然代码分割。

## 4.3 `$patch` / `$reset`（加分项）

```js
store.$patch = (partial) => {
  if (typeof partial === 'function') {
    partial(store)
  } else {
    Object.assign(store, partial)
  }
}

store.$reset = () => {
  const fresh = setup.state()
  Object.assign(store, fresh)
}
```

---

# 5. 项目架构与综合设计

## 5.1 中大型 Vue 3 项目常见分层

```text
src/
├── api/          # 请求封装、接口定义
├── assets/       # 静态资源
├── components/   # 通用 UI 组件
├── composables/  # 可复用 Composition 逻辑（useXxx）
├── layouts/      # 布局壳
├── router/       # 路由表与守卫
├── stores/       # Pinia stores
├── views/        # 页面级组件
├── utils/        # 纯工具函数
└── App.vue
```

### 设计原则（口述）

- **页面（views）**：拼装业务，尽量薄；
- **组件（components）**：可复用、可配置，避免直接调业务 API；
- **composables**：抽离有状态逻辑（如 `useSearch`、`useFavorites`）；
- **stores**：跨页面共享状态；仅页面内用的状态放组件/`ref`；
- **api**：统一错误处理、鉴权头、baseURL。

## 5.2 结合 wallish 的架构反思

当前 wallish 大致是：

- `App.vue` 承担首页状态、多个面板开关、Tauri `invoke`、定时刷新；
- `components/*` 承载设置、搜索、收藏、计数器、视频下载等功能页；
- `api.js` / Tauri 命令负责壁纸与词条数据。

面试可主动说的优化方向：

1. **面板状态 → 路由或 store**：`settingsOpen` / `searchOpen` 等布尔值多了难以维护，可改为路由或一个 `ui` store；
2. **搜索逻辑 → `useSearch` composable**：`homeQuery`、防抖、`invoke('search_wallpapers')` 抽出去；
3. **收藏列表 → Pinia store**：多页面共享收藏，避免 props 层层传递；
4. **异步页面组件**：低频面板用 `defineAsyncComponent` + `Suspense`（Day 4）。

## 5.3 组件通信选型速查

| 场景 | 方案 |
|------|------|
| 父子 | props / emit |
| 隔代少量 | provide / inject |
| 跨页面共享 | Pinia |
| 任意解耦事件 | mitt / 自定义 event bus（慎用） |
| 插槽定制 UI | slot / scoped slot |
| 命令式调用子方法 | `ref` + `defineExpose` |

---

# 6. 常见问题排查（高频踩坑）

## 6.1 响应式丢失

```js
// ❌ 解构 reactive 丢失响应
const { count } = reactive({ count: 0 })

// ✅
const state = reactive({ count: 0 })
const { count } = toRefs(state)

// ❌ props 解构丢失
const { title } = props

// ✅
const { title } = toRefs(props)
// 或直接 props.title
```

## 6.2 白屏 / 组件不渲染

排查顺序：

1. 控制台是否有运行时错误（未捕获 Promise、模板写错）；
2. 路由组件是否正确懒加载、路径是否匹配；
3. `v-if` 条件是否一直为 `false`；
4. SSR hydrate 不匹配（服务端 HTML ≠ 客户端首轮 vnode）；
5. 异步组件加载失败（网络 / 路径错误），是否配置了 `errorComponent`。

## 6.3 内存泄漏

常见来源：

- `setInterval` / `addEventListener` 未在 `onUnmounted` 清理；
- 全局事件总线订阅未取消；
- 闭包持有大型 DOM / 数据引用；
- KeepAlive 缓存过多页面。

```js
onMounted(() => {
  const id = setInterval(refresh, 30_000)
  window.addEventListener('resize', onResize)
  onUnmounted(() => {
    clearInterval(id)
    window.removeEventListener('resize', onResize)
  })
})
```

wallish 中定时换词条的 interval，必须随设置关闭或组件卸载而清理（Day 1 生命周期呼应）。

## 6.4 列表更新错乱

- `v-for` 缺少稳定 `key`，或用了 `index` 导致增删错位；
- 直接改数组下标 / 长度在 Vue 2 需 `Vue.set`；Vue 3 Proxy 无此问题，但仍建议不可变思路便于调试。

## 6.5 `nextTick` 使用时机

DOM 更新是异步批处理的：改完数据立刻读 DOM 可能仍是旧值。

```js
count.value++
await nextTick()
console.log(document.querySelector('.count').textContent)
```

## 6.6 性能相关排查

| 现象 | 可能原因 | 手段 |
|------|----------|------|
| 输入卡顿 | 每次 input 触发重请求/重渲染 | 防抖、`v-memo` |
| 首屏慢 | 包体积大、同步加载所有页面 | 路由/组件懒加载、`manualChunks` |
| 长列表卡 | DOM 过多 | 虚拟滚动 |
| 无意义重渲染 | 父组件更新带子树 | 合理拆分、`computed`、props 稳定 |

---

# 7. 高频口述题串讲（5 天总复习）

按「一句话 + 展开点」练习，控制在 1–2 分钟。

### Q1：Vue 3 响应式原理？

> Proxy 拦截 get/set → track 收集 effect → trigger 通知更新。相比 Vue 2 的 `defineProperty`，能监听增删、数组索引，配合编译期静态提升与 PatchFlag 提升 diff 效率。

### Q2：`ref` 和 `reactive` 怎么选？

> 基本类型用 `ref`；对象两者皆可，团队统一即可。注意 `reactive` 解构丢响应要用 `toRefs`；`ref` 在脚本里要 `.value`。

### Q3：Composition API 比 Options 好在哪？

> 按功能组织代码，逻辑复用用 composable，TS 友好；Options 按选项拆分，复杂组件易碎片化。

### Q4：Pinia 和 Vuex 区别？

> 去掉 mutation，action 可同步可异步；完美 TS；无嵌套 module；更轻；官方推荐。

### Q5：路由守卫执行顺序？

> 全局 `beforeEach` → 路由独享 `beforeEnter` → 组件 `beforeRouteEnter` → 解析异步组件 → `beforeRouteUpdate` / 全局 `beforeResolve` → 导航确认 → `afterEach`；离开时还有 `beforeRouteLeave`。

### Q6：如何做 Vue 性能优化？

> 编译优化（静态提升、PatchFlag）+ 运行时（`v-once`/`v-memo`、合理 `key`）+ 工程化（懒加载、代码分割、图片懒加载、虚拟列表、防抖节流）。

### Q7：手写过响应式吗？核心三步？

> `track` / `trigger` / `effect`，外加 `Proxy` 的 get/set。能画依赖图、讲清 `activeEffect` 即可。

### Q8：KeepAlive 的坑？

> 缓存的是 VNode/组件实例；用 `include`/`exclude`/`max` 控制；激活用 `onActivated`，停用用 `onDeactivated`；注意内存与状态残留。

### Q9：SSR 解决什么问题？

> 首屏更快、SEO 更好；代价是服务端压力与复杂度。Nuxt 是常见方案。

### Q10：如何设计一个可维护的 Vue 项目？

> 分层清晰（api / composables / stores / views）、状态归属明确、路由懒加载、统一错误与 loading、关键逻辑可测可复用。

---

# 8. Day 5 自测清单

- [ ] 能手写 `reactive` + `effect` + `track` + `trigger`（约 40 行）
- [ ] 能说明 `ref` 的实现思路与 `__v_isRef`
- [ ] 能口述 `computed` 的 dirty / 懒计算机制
- [ ] 能手写 Hash 模式简易 Router（匹配 + `push` + `RouterView`）
- [ ] 能手写简易 `defineStore`（单例 + reactive state + actions）
- [ ] 能画出中大型项目目录分层并说明职责
- [ ] 能排查响应式丢失、定时器泄漏、列表 key 错误
- [ ] 能流利回答本节 10 道口述题
- [ ] 能结合 wallish 说出 3 个架构/性能改进点

---

# 9. 建议练习（结合 wallish 项目）

1. **手写文件**：在仓库外或 `playground/` 下新建 `mini-vue.js`，实现本节的 `reactive` / `ref` / `effect`，用 Node 或浏览器跑通 `count++` 触发日志。
2. **抽 composable**：把搜索相关逻辑抽成 `useWallpaperSearch.js`（防抖 + `invoke` + `searchResults`），在 `App.vue` / `SearchPage` 中复用。
3. **抽 store**：用 Pinia（或手写 mini-pinia）管理 `favorites` 与面板开关，减少 `App.vue` 布尔状态膨胀。
4. **清理副作用**：检查所有 `setInterval` / `listen` 是否在 `onUnmounted` 中释放（对照 Day 1 / Day 5 内存泄漏节）。
5. **口述彩排**：对着本节 10 题录音，每题控制在 90 秒内；不会的回到对应 Day 文档补漏。

---

# 10. 五天复习收官建议

| 策略 | 做法 |
|------|------|
| 以输出倒逼输入 | 每天至少手写/口述 2 个考点，而不是只看笔记 |
| 项目当案例 | 所有优化与架构题尽量绑定 wallish 真实代码 |
| 对比表优先 | Vue2 vs Vue3、Pinia vs Vuex、watch vs watchEffect 等表格要熟 |
| 手写保底 | 响应式三件套 > Router > Pinia，时间不够先保响应式 |
| 查漏 | 自测清单未勾项优先回看对应 Day 章节 |

---

> 五天内容已覆盖：核心响应式与 Composition API → 组件进阶 → Pinia / Router → 性能与工程化 → 手写与综合实战。建议面试前一天只过自测清单与口述题，保持手感即可。
