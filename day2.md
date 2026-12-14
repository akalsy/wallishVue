# Vue 3 面试 5 天复习计划 — Day 2：组件深度与进阶

> 面向中高级前端岗位，以 Vue 3 + Composition API 为主线，兼顾 Vue 2 知识对比与工程化（Pinia / Vue Router / Vite）。

---

## Day 2 主题：组件深度与进阶

| 核心考点 | 面试频率 |
|----------|----------|
| 插槽（Slot / Scoped Slot / v-slot） | ★★★★★ |
| Provide / Inject（跨层级通信） | ★★★★☆ |
| Mixin / 自定义指令（Vue 2 遗留与 Vue 3 风格） | ★★★☆☆ |
| KeepAlive（缓存与生命周期） | ★★★★☆ |
| Teleport（DOM 挂载位置控制） | ★★★☆☆ |
| Suspense（异步组件与加载状态） | ★★★☆☆ |
| 动态组件 `<component :is>` | ★★★☆☆ |

---

# 1. 插槽系统（Slot）

## 1.1 默认插槽

父组件将内容插入子组件的 `<slot>` 位置。

```vue
<!-- Child.vue -->
<template>
  <div class="card">
    <slot>默认内容：未提供插槽内容时显示</slot>
  </div>
</template>

<!-- Parent.vue -->
<template>
  <Child>
    <p>这是父组件传入的插槽内容</p>
  </Child>
</template>
```

## 1.2 具名插槽

用 `name` 区分多个插槽位置。

```vue
<!-- Child.vue -->
<template>
  <div class="layout">
    <header><slot name="header"></slot></header>
    <main><slot></slot></main>
    <footer><slot name="footer"></slot></footer>
  </div>
</template>

<!-- Parent.vue -->
<template>
  <Child>
    <template v-slot:header>
      <h1>页面标题</h1>
    </template>

    <template #default>
      <p>正文内容</p>
    </template>

    <template #footer>
      <span>版权信息</span>
    </template>
  </Child>
</template>
```

> Vue 2.6+ 推荐简写语法：`#header` 等价于 `v-slot:header`。

## 1.3 作用域插槽（Scoped Slot）

子组件将数据传递给插槽内容，父组件决定如何渲染。

```vue
<!-- Child.vue -->
<script setup>
import { ref } from 'vue'
const items = ref([{ id: 1, name: 'Vue' }, { id: 2, name: 'React' }])
</script>

<template>
  <ul>
    <li v-for="item in items" :key="item.id">
      <slot name="item" :item="item">
        {{ item.name }}
      </slot>
    </li>
  </ul>
</template>

<!-- Parent.vue -->
<template>
  <Child v-slot="{ item }">
    <span style="color: blue">{{ item.name }} - {{ item.id }}</span>
  </Child>
</template>
```

### 作用域插槽在 Vue 2 与 Vue 3 的区别

- Vue 2：`<slot-scope="props">`
- Vue 3：`v-slot="props"` 或 `#default="props"`

## 1.4 插槽与 `v-slot` 绑定对象

```vue
<!-- 子组件 -->
<slot :user="user" :index="index"></slot>

<!-- 父组件 -->
<template v-slot:default="slotProps">
  {{ slotProps.user.name }}
</template>
```

---

# 2. Provide / Inject（跨层级通信）

## 2.1 基本用法

祖先组件提供，后代组件注入，中间组件无需感知。

```vue
<!-- Ancestor.vue -->
<script setup>
import { provide, ref } from 'vue'
const theme = ref('dark')
provide('appTheme', theme)
</script>

<template>
  <Descendant />
</template>

<!-- Descendant.vue -->
<script setup>
import { inject } from 'vue'
const theme = inject('appTheme')
</script>

<template>
  <p>当前主题：{{ theme }}</p>
</template>
```

## 2.2 注入默认值

```js
const theme = inject('appTheme', 'light')
```

## 2.3 响应式 Provide / Inject

**错误做法：直接提供 ref 对象，子组件失去响应性**

```js
provide('theme', ref('dark'))
// 子组件 inject 后直接使用 theme，不会自动解包
```

**正确做法：提供 computed 或 readonly 代理**

```js
// 祖先
const theme = ref('dark')
provide('appTheme', computed(() => theme.value))

// 后代
const theme = inject('appTheme') // 已是 computed，模板自动解包
```

或：

```js
// 祖先
provide('appTheme', readonly(theme))

// 后代
const theme = inject('appTheme')
watch(theme, (newVal) => { ... }) // 监听响应式变化
```

## 2.4 注入 key 类型

字符串或 Symbol 推荐用 Symbol 避免冲突：

```js
// keys.js
export const AppThemeKey = Symbol('appTheme')

// 祖先
provide(AppThemeKey, theme)

// 后代
const theme = inject(AppThemeKey)
```

---

# 3. Mixin（混合）与 Vue 3 风格替代

## 3.1 Vue 2 Mixin 回顾

```js
// Vue 2 风格
const myMixin = {
  created() { console.log('mixin created') },
  methods: { sayHi() { console.log('hi') } }
}
export default {
  mixins: [myMixin]
}
```

## 3.2 Vue 3 推荐替代：自定义 Hook（Composable）

Vue 3 中不再推荐 `mixins`（属性来源不明、易冲突、难维护），建议用 Composition API 封装逻辑复用。

```js
// useCounter.js
import { ref } from 'vue'
export function useCounter(initial = 0) {
  const count = ref(initial)
  const increment = () => count.value++
  return { count, increment }
}
```

```vue
<script setup>
import { useCounter } from './useCounter.js'
const { count, increment } = useCounter(10)
</script>
```

## 3.3 自定义指令

Vue 3 自定义指令钩子：

| 钩子 | 时机 |
|------|------|
| `created` | 绑定元素属性或事件监听器前 |
| `beforeMount` | 元素插入 DOM 前 |
| `mounted` | 元素插入 DOM 后 |
| `beforeUpdate` | 更新前 |
| `updated` | 更新后 |
| `beforeUnmount` | 卸载前 |
| `unmounted` | 卸载后 |

```js
// v-focus.js
export const vFocus = {
  mounted(el) {
    el.focus()
  }
}
```

```vue
<script setup>
import { vFocus } from './vFocus.js'
</script>

<template>
  <input v-focus />
</template>
```

注册为全局指令：

```js
// main.js
import { createApp } from 'vue'
import App from './App.vue'
import { vFocus } from './directives/vFocus.js'

const app = createApp(App)
app.directive('focus', vFocus)
app.mount('#app')
```

---

# 4. KeepAlive（组件缓存）

## 4.1 基础用法

```vue
<template>
  <router-view v-for="route in matchedRoutes" :key="route" />
  <!-- 错误示范，正确如下 -->

  <KeepAlive>
    <component :is="currentComponent" />
  </KeepAlive>

  <!-- 排除特定组件不缓存 -->
  <KeepAlive :exclude="['SettingsPage']">
    <component :is="currentComponent" />
  </KeepAlive>

  <!-- 仅缓存特定组件 -->
  <KeepAlive :include="['CounterPage', 'SearchPage']">
    <component :is="currentComponent" />
  </KeepAlive>

  <!-- 最多缓存 15 个组件实例（Vue 3.2.34+） -->
  <KeepAlive :max="15">
    <component :is="currentComponent" />
  </KeepAlive>
</template>
```

## 4.2 KeepAlive 的生命周期

被缓存的组件**不会触发** `beforeUnmount` / `unmounted`，而是触发：

| 钩子 | 时机 |
|------|------|
| `activated` | 组件被激活（从缓存中取出挂载） |
| `deactivated` | 组件被停用（移入缓存） |

```vue
<script setup>
import { onActivated, onDeactivated } from 'vue'

onActivated(() => {
  // 组件从缓存恢复，重新请求数据
  fetchData()
})

onDeactivated(() => {
  // 组件进入缓存，清理定时器
  clearInterval(timer)
})
</script>
```

## 4.3 与 `v-if` / `v-for` 配合

```vue
<KeepAlive>
  <component
    v-for="tab in tabs"
    :key="tab.name"
    :is="tab.component"
  />
</KeepAlive>
```

> 注意：`<component :is>` 配合 `v-for` 时，`key` 应绑定组件标识，避免复用错误。

---

# 5. Teleport（传送门）

## 5.1 基础用法

将组件内部的 DOM 移动到页面其他位置，常用于弹窗、通知、遮罩层。

```vue
<template>
  <button @click="openModal = true">打开弹窗</button>

  <Teleport to="body">
    <div v-if="openModal" class="modal">
      <p>我是弹窗内容，挂载到 body 下</p>
      <button @click="openModal = false">关闭</button>
    </div>
  </Teleport>
</template>
```

## 5.2 `disabled` 属性

```vue
<Teleport to="body" :disabled="isDesktop">
  <!-- 桌面端不传送，保留在原位 -->
</Teleport>
```

## 5.3 与 Vue 3 `Suspense` 配合

Teleport 内部内容若依赖异步数据，可结合 `Suspense` 处理加载状态。

---

# 6. Suspense（异步组件与加载状态）

## 6.1 基础语法

```vue
<template>
  <Suspense>
    <!-- 异步组件 -->
    <template #default>
      <AsyncComponent />
    </template>

    <!-- 加载状态 -->
    <template #fallback>
      <div>加载中...</div>
    </template>
  </Suspense>
</template>
```

## 6.2 与 `<script setup>` 顶层 `await` 配合

```vue
<script setup>
const { data } = await fetchUser()
</script>

<template>
  <Suspense>
    <template #default>
      <UserProfile :user="data" />
    </template>
    <template #fallback>
      <div>加载用户信息中...</div>
    </template>
  </Suspense>
</template>
```

## 6.3 注意事项

- `Suspense` 只能捕获**直接子组件**或顶层 `await` 触发的异步依赖。
- 嵌套异步组件需逐层包裹或使用 `Suspense` 的 `suspensible` 选项。
- `#fallback` 中不建议放置过重的逻辑，只做加载占位。

---

# 7. 动态组件 `<component :is>`

```vue
<script setup>
import { ref } from 'vue'
import CounterPage from './components/CounterPage.vue'
import SearchPage from './components/SearchPage.vue'

const current = ref('counter')
const components = { counter: CounterPage, search: SearchPage }
</script>

<template>
  <component :is="components[current]" />
  <button @click="current = 'counter'">计数</button>
  <button @click="current = 'search'">搜索</button>
</template>
```

配合 `KeepAlive` 可缓存切换的动态组件状态。

---

# 8. Day 2 自测清单

- [ ] 能写出具名插槽和作用域插槽的完整代码
- [ ] 能解释 `v-slot` / `#` 简写与 Vue 2 `slot-scope` 的区别
- [ ] 能说清 `provide` / `inject` 的数据流方向及响应式陷阱
- [ ] 能说出 Vue 3 中替代 `mixins` 的推荐方案（composable）
- [ ] 能写出一个自定义指令并说明其钩子函数
- [ ] 能说清 `KeepAlive` 中 `activated` / `deactivated` 的触发时机
- [ ] 能说出 `KeepAlive` 中 `include`、`exclude`、`max` 的作用
- [ ] 能写出 `Teleport` 的用法及常见场景（弹窗）
- [ ] 能说清 `Suspense` 的 `#default` 与 `#fallback` 分别渲染什么
- [ ] 能说出动态组件 `:is` 与 `KeepAlive` 配合缓存的原理

---

# 9. 建议练习（结合 wallish 项目）

1. **插槽**：给 `SettingsPage.vue` 或 `CustomPreview.vue` 增加具名插槽，支持自定义页头和页脚内容。
2. **Provide/Inject**：把当前 App.vue 中的 `snapshot`、`level` 等状态通过 `provide` 向下传递，避免层层 `props` 透传。
3. **自定义指令**：写一个 `v-click-outside` 指令，用于点击弹窗外部自动关闭（可用于 `CustomPreview` 或搜索下拉）。
4. **KeepAlive**：在 `App.vue` 的页面切换中包裹 `KeepAlive`，缓存 `CounterPage` 和 `SearchPage` 的滚动位置或输入状态。
5. **Teleport**：把 `CustomPreview` 的预览图框通过 `Teleport` 挂载到 `body`，避免被父容器 `overflow: hidden` 裁剪。
6. **Suspense**：尝试给 `SearchPage` 的搜索结果包裹 `Suspense`，在 `invoke("search_wallpapers")` 返回前显示加载占位。

---

> 下一阶段：Day 3 — 状态管理与路由（Pinia / Vue Router 4 / Vuex 对比）。