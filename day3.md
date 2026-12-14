# Vue 3 面试 5 天复习计划 — Day 3：状态管理与路由

> 面向中高级前端岗位，以 Vue 3 + Composition API 为主线，兼顾 Vue 2 知识对比与工程化（Pinia / Vue Router / Vite）。

---

## Day 3 主题：状态管理与路由

| 核心考点 | 面试频率 |
|----------|----------|
| Pinia 核心（state / getter / action） | ★★★★★ |
| Pinia vs Vuex 的差异 | ★★★★★ |
| Vuex 5 大核心概念（回顾） | ★★★★☆ |
| Vue Router 4 基础与动态路由 | ★★★★★ |
| 导航守卫（全局 / 路由独享 / 组件内） | ★★★★★ |
| 路由懒加载与代码分割 | ★★★★☆ |
| History 模式 vs Hash 模式 | ★★★★☆ |
| 路由传参与 props 解耦 | ★★★☆☆ |

---

# 1. Pinia（Vue 官方推荐的状态管理）

## 1.1 为什么有了 Vuex 还要 Pinia

Pinia 是 Vue 3 官方推荐的状态管理库，被定位为 Vuex 的“下一代”。核心改进：

- **API 更简洁**：去掉了 `mutation`，`action` 既可同步也可异步；
- **完善的 TS 支持**：类型推导近乎完美，无需额外声明；
- **无嵌套模块**：多个 store 平铺，天然支持代码分割；
- **支持 Composition API 写法**（setup 风格 store）；
- **更轻量**：约 1KB，且 devtools 支持更好；
- 支持 SSR、热更新（HMR）。

## 1.2 两种 Store 定义方式

### 方式一：Options 风格（类似 Vuex）

```js
// stores/counter.js
import { defineStore } from 'pinia'

export const useCounterStore = defineStore('counter', {
  state: () => ({
    count: 0,
    name: 'wallish'
  }),

  getters: {
    double: (state) => state.count * 2,
    // 访问其他 getter 需用 this
    doublePlusOne() {
      return this.double + 1
    }
  },

  actions: {
    increment() {
      this.count++
    },
    async fetchSomething() {
      const res = await fetch('/api')
      this.name = await res.text()
    }
  }
})
```

### 方式二：Setup 风格（推荐，Composition API 思维）

```js
// stores/counter.js
import { defineStore } from 'pinia'
import { ref, computed } from 'vue'

export const useCounterStore = defineStore('counter', () => {
  // state
  const count = ref(0)
  const name = ref('wallish')

  // getters
  const double = computed(() => count.value * 2)

  // actions
  function increment() {
    count.value++
  }
  async function fetchSomething() {
    const res = await fetch('/api')
    name.value = await res.text()
  }

  return { count, name, double, increment, fetchSomething }
})
```

> Setup 风格本质就是一个组合式函数，`ref` 即 state，`computed` 即 getter，函数即 action。**记得 return 所有要暴露的内容。**

## 1.3 在组件中使用

```vue
<script setup>
import { storeToRefs } from 'pinia'
import { useCounterStore } from '@/stores/counter'

const counter = useCounterStore()

// 解构 state / getter 必须用 storeToRefs，否则丢失响应性
const { count, double } = storeToRefs(counter)

// action 可以直接解构，因为不需要响应性
const { increment } = counter
</script>

<template>
  <p>{{ count }} / {{ double }}</p>
  <button @click="increment">+</button>
</template>
```

### 为什么解构要 `storeToRefs`

```js
// ❌ 直接解构 state，丢失响应性
const { count } = counter
count.value++  // 视图不更新（拿到的是普通值的快照）

// ✅ storeToRefs 转成 ref，保持响应性
const { count } = storeToRefs(counter)
count.value++  // 正常

// action 直接解构没问题（函数不需要响应式）
const { increment } = counter
```

## 1.4 Store 之间的互相调用

```js
import { useUserStore } from './user'

export const useCartStore = defineStore('cart', {
  actions: {
    checkout() {
      const user = useUserStore()
      console.log(user.name)
    }
  }
})
```

> 注意：在 action 内部调用 `useXxxStore()`，不要在模块顶层直接调用（避免循环依赖和初始化顺序问题）。

## 1.5 修改 state 的方式

```js
const store = useCounterStore()

// 方式 1：直接修改（推荐简单场景）
store.count++

// 方式 2：$patch 修改多个（性能更好，批量）
store.$patch({ count: 10, name: 'vue' })
store.$patch((state) => {
  state.count++
  state.name = 'vue'
})

// 方式 3：整体替换
store.$state = { count: 0, name: 'new' }

// 方式 4：通过 action（推荐复杂逻辑）
store.increment()

// 重置
store.$reset()
```

## 1.6 订阅 state 变化

```js
// 类似 watch，state 变化回调
store.$subscribe((mutation, state) => {
  localStorage.setItem('cart', JSON.stringify(state))
})

// 订阅 action 调用
store.$onAction(({ name, args, after, onError }) => {
  console.log(`Action ${name} 被调用，参数：`, args)

  after((result) => {
    console.log('action 完成', result)
  })

  onError((error) => {
    console.error('action 出错', error)
  })
})
```

## 1.7 持久化

Pinia 本身不支持持久化，常用插件 `pinia-plugin-persistedstate`：

```js
import piniaPluginPersistedstate from 'pinia-plugin-persistedstate'

pinia.use(piniaPluginPersistedstate)

// store 内开启
defineStore('user', {
  state: () => ({ token: '' }),
  persist: true
})
```

---

# 2. Pinia vs Vuex 对比（必考）

| 维度 | Vuex | Pinia |
|------|------|-------|
| 是否官方推荐 | Vue 3 中逐步被 Pinia 替代 | Vue 3 官方推荐 |
| mutation | **有**（修改 state 必须走 mutation） | **无**，action 直接改 state |
| 异步 | action 负责异步，mutation 同步 | action 可同步可异步 |
| 模块 | 嵌套 modules，需命名空间 | 多个独立 store 平铺，无嵌套 |
| TS 支持 | 较弱，需额外类型处理 | 原生强类型推导 |
| 代码分割 | 不好 | 天然支持 |
| API 风格 | Options 居多 | Options / Setup 两种 |
| 体积 | 较大 | ~1KB 轻量 |
| devtools | 支持 | 支持，体验更好 |
| 适用 | Vue 2 项目 / 历史项目 | Vue 3 新项目首选 |

### Vuex 的 5 大核心概念（回顾，面试常对比）

1. **State**：单一状态树，存放数据。
2. **Getter**：类似 computed，基于 state 派生。
3. **Mutation**：**唯一可以同步修改 state 的方式**（`store.commit`）。
4. **Action**：处理异步逻辑，最终 `commit` mutation（`store.dispatch`）。
5. **Module**：把 store 拆分成模块，解决单一状态树臃肿问题。

```js
// Vuex 修改流程：异步走 action → commit → mutation → 修改 state
store.dispatch('fetchUser')   // action 处理异步
// → commit('SET_USER', data)   // mutation 同步修改
// → state.user 更新
```

> **面试要点**：Vuex 强制 mutation 同步修改的初衷是让状态变更可追踪（devtools 时间旅行）。Pinia 去掉了 mutation，是因为它用 devtools 的插件机制同样能追踪变更，同时简化了样板代码。

---

# 3. Vue Router 4 基础

## 3.1 创建与挂载

```js
// router/index.js
import { createRouter, createWebHistory } from 'vue-router'
import Home from '@/views/Home.vue'

const routes = [
  {
    path: '/',
    name: 'home',
    component: Home
  },
  {
    path: '/about',
    name: 'about',
    component: () => import('@/views/About.vue')   // 懒加载
  }
]

const router = createRouter({
  history: createWebHistory(),   // History 模式
  routes
})

export default router
```

```js
// main.js
import { createApp } from 'vue'
import App from './App.vue'
import router from './router'

createApp(App).use(router).mount('#app')
```

## 3.2 在组件中使用

```vue
<script setup>
import { useRouter, useRoute } from 'vue-router'

const router = useRouter()   // 路由器实例，用于跳转
const route = useRoute()     // 当前路由信息，用于读取参数

// 编程式导航
function go() {
  router.push({ name: 'about' })
  // router.replace() 不产生历史记录
  // router.go(-1) 后退
}
</script>

<template>
  <!-- 声明式导航 -->
  <RouterLink to="/about">关于</RouterLink>
  <RouterLink :to="{ name: 'home' }">首页</RouterLink>

  <!-- 渲染匹配到的组件 -->
  <RouterView />
  <p>当前路径：{{ route.path }}</p>
</template>
```

## 3.3 动态路由

路径中带参数，用 `:` 标记：

```js
const routes = [
  {
    path: '/user/:id',
    name: 'user',
    component: () => import('@/views/User.vue')
  },
  // 可选参数：加 ?，如 /user/:id?
  // 多级参数：/user/:id/post/:postId
]
```

```vue
<script setup>
import { useRoute } from 'vue-router'
const route = useRoute()
console.log(route.params.id)
</script>
```

## 3.4 路由传参：query vs params

| 方式 | 写法 | URL 表现 | 是否刷新丢失 |
|------|------|----------|--------------|
| `query` | `router.push({ path: '/user', query: { id: 1 } })` | `/user?id=1` | 不丢失 |
| `params` | `router.push({ name: 'user', params: { id: 1 } })` | `/user/1`（动态路由） | 刷新会丢失（若未定义在 path） |

> Vue Router 4 中，`params` 只对 `name` 跳转生效，且必须在路由 `path` 中定义占位符，否则刷新丢失。

## 3.5 `props` 解耦（推荐）

让路由组件通过 `props` 接收参数，而非耦合 `useRoute`：

```js
const routes = [
  {
    path: '/user/:id',
    component: User,
    props: true              // 将 route.params 作为 props 传入
  },
  // 函数形式，可自定义
  {
    path: '/post/:id',
    component: Post,
    props: (route) => ({ id: route.params.id, query: route.query })
  }
]
```

```vue
<script setup>
const props = defineProps({ id: String })
</script>

<template>
  <p>{{ id }}</p>
</template>
```

---

# 4. 导航守卫（面试高频）

## 4.1 守卫分类

### 全局守卫（router 实例上）

```js
// 全局前置守卫：每次导航前触发
router.beforeEach((to, from, next) => {
  // to: 目标路由；from: 来源路由；next: 放行函数
  const token = localStorage.getItem('token')
  if (to.meta.requiresAuth && !token) {
    next({ name: 'login' })   // 重定向到登录
  } else {
    next()                    // 放行
  }
})

// 全局解析守卫：在 beforeEach 之后、组件内守卫之前
router.beforeResolve((to, from, next) => {
  next()
})

// 全局后置钩子：导航完成后触发，无 next
router.afterEach((to, from) => {
  document.title = to.meta.title || 'Wallish'
})
```

### 路由独享守卫（路由配置内）

```js
{
  path: '/admin',
  component: Admin,
  beforeEnter: (to, from, next) => {
    // 只对该路由生效
    next()
  }
}
```

### 组件内守卫

```vue
<script setup>
import { onBeforeRouteLeave, onBeforeRouteUpdate } from 'vue-router'

// 离开当前路由前触发（常用于未保存提示）
onBeforeRouteLeave((to, from) => {
  const answer = window.confirm('确认离开？未保存的更改会丢失')
  if (!answer) return false   // 返回 false 取消导航
})

// 当前路由参数变化时触发（组件复用时）
onBeforeRouteUpdate((to, from) => {
  // 根据新参数重新请求数据
})
</script>
```

## 4.2 完整的导航解析流程（面试常问顺序）

```text
1. 导航被触发
2. 调用失活组件的 beforeRouteLeave 守卫
3. 调用全局 beforeEach 守卫
4. 调用重用组件的 beforeRouteUpdate 守卫
5. 调用路由独享的 beforeEnter 守卫
6. 解析异步路由组件
7. 调用被激活组件的 beforeRouteEnter 守卫
8. 调用全局 beforeResolve 守卫
9. 导航被确认
10. 调用全局 afterEach 钩子
11. 触发 DOM 更新
12. 调用 beforeRouteEnter 守卫中传给 next 的回调函数
```

> 记忆：**离开 → 全局前置 → 组件更新 → 路由独享 → 解析异步组件 → 组件进入 → 全局解析 → 确认 → 后置 → DOM 更新 → next 回调**。

## 4.3 `next` 的用法（Vue Router 4 中仍可用，但推荐返回值）

```js
// Vue Router 4 推荐返回布尔/路由代替 next
router.beforeEach((to, from) => {
  if (!isAuth()) return { name: 'login' }   // 返回路由 = 重定向
  return true                                // 返回 true = 放行
  // return false = 取消导航
})
```

## 4.4 用 `meta` 做权限控制

```js
{
  path: '/admin',
  component: Admin,
  meta: { requiresAuth: true, roles: ['admin'] }
}

router.beforeEach((to) => {
  if (to.meta.requiresAuth && !store.isLoggedIn) {
    return { name: 'login', query: { redirect: to.fullPath } }
  }
})
```

---

# 5. 路由懒加载与代码分割

## 5.1 路由级懒加载

```js
const routes = [
  {
    path: '/home',
    component: () => import('@/views/Home.vue')   // 动态 import
  },
  {
    path: '/user',
    // 魔法注释：指定 chunk 名称，便于调试
    component: () => import(/* webpackChunkName: "user" */ '@/views/User.vue')
  }
]
```

- Vite 中使用 `import()` 会自动代码分割；
- 每个路由生成独立 chunk，首屏只加载当前路由代码。

## 5.2 分组打包

```js
// 多个路由打包到同一个 chunk
component: () => import(/* webpackChunkName: "group-user" */ '@/views/User.vue')
component: () => import(/* webpackChunkName: "group-user" */ '@/views/UserEdit.vue')
```

> Vite 中通过 `build.rollupOptions.output.manualChunks` 做更精细的分包。

---

# 6. History 模式 vs Hash 模式

| 维度 | Hash 模式 | History 模式 |
|------|-----------|--------------|
| URL 表现 | `example.com/#/home` | `example.com/home` |
| 实现 | `createWebHashHistory()` | `createWebHistory()` |
| 底层 | 监听 `hashchange` | HTML5 History API（pushState/replaceState） |
| 服务器配置 | 不需要 | **需要**服务端 fallback 到 index.html |
| SEO | 较差（# 后不参与） | 较好 |
| 兼容性 | 全兼容 | 需 HTML5 |

## 6.1 History 模式的服务器配置

由于 History 模式的路由路径在服务器上并不存在，刷新会 404，需要服务端把所有请求重定向到 `index.html`：

```nginx
# Nginx
location / {
  try_files $uri $uri/ /index.html;
}
```

```js
// Vite dev server 默认已处理
// 生产环境需在部署配置中加 fallback
```

> Tauri 应用用的是本地文件协议，通常用 Hash 模式或内存模式（`createMemoryHistory`）更省心。如果是纯 SPA 部署到 Web，用 History 模式并配好 Nginx。

---

# 7. 其他常见考点

## 7.1 `RouterView` 与过渡动画

```vue
<RouterView v-slot="{ Component }">
  <Transition name="fade" mode="out-in">
    <component :is="Component" />
  </Transition>
</RouterView>
```

## 7.2 `RouterView` 与 `KeepAlive` 配合缓存页面

```vue
<RouterView v-slot="{ Component }">
  <KeepAlive :include="['Home', 'SearchPage']">
    <component :is="Component" />
  </KeepAlive>
</RouterView>
```

## 7.3 滚动行为

```js
const router = createRouter({
  history: createWebHistory(),
  routes,
  scrollBehavior(to, from, savedPosition) {
    if (savedPosition) {
      return savedPosition        // 浏览器前进/后退时恢复位置
    }
    if (to.hash) {
      return { el: to.hash, behavior: 'smooth' }   // 锚点滚动
    }
    return { top: 0 }             // 其他情况滚动到顶部
  }
})
```

## 7.4 路由元信息 `meta`

```js
{ path: '/home', meta: { title: '首页', requiresAuth: false } }
```

配合守卫实现标题、权限、面包屑等。

---

# 8. Day 3 自测清单

- [ ] 能说出 Pinia 相比 Vuex 的 5 个改进点
- [ ] 能分别用 Options 风格和 Setup 风格写出一个 Pinia store
- [ ] 能解释为什么解构 Pinia state 要用 `storeToRefs`
- [ ] 能说出 Vuex 的 5 大核心概念及数据修改流程
- [ ] 能解释 Vuex 的 mutation 为什么必须同步
- [ ] 能写出 Vue Router 4 的动态路由及获取参数的两种方式
- [ ] 能说清 `query` 与 `params` 的区别及刷新丢失问题
- [ ] 能画出完整的导航守卫执行流程图
- [ ] 能说出 History 模式与 Hash 模式的区别及服务器配置
- [ ] 能写出 `KeepAlive` + `RouterView` 缓存页面的写法

---

# 9. 建议练习（结合 wallish 项目）

1. **引入 Pinia**：把 `App.vue` 中散落的 `snapshot`、`level`、`favorites`、`counterOpen` 等状态迁移到 Pinia store，统一管理。
2. **持久化**：给“每日计数”相关 store 接 `pinia-plugin-persistedstate`，替代现有 `localStorage` 手动读写。
3. **路由化改造**：把当前用 `v-if` 切换页面的方式改为 Vue Router 路由（`/counter`、`/search`、`/settings` 等），配合 `RouterView` + `KeepAlive`。
4. **懒加载**：给每个页面路由加 `() => import()` 实现代码分割，减小首屏体积。
5. **导航守卫**：写一个 `beforeEach` 守卫，统一处理页面标题 `document.title` 和返回逻辑。
6. **滚动行为**：配置 `scrollBehavior`，让收藏列表、搜索页返回时恢复滚动位置。

---

> 下一阶段：Day 4 — 性能优化与工程化（虚拟 DOM Diff、v-memo / v-once、代码分割、异步组件、Vite 构建、SSR 基础）。