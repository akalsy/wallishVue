# Vue 3 面试 5 天复习计划

> 面向中高级前端岗位，以 Vue 3 + Composition API 为主线，兼顾 Vue 2 知识对比与工程化（Pinia / Vue Router / Vite）。

---

## 5 天大纲

| 天数 | 主题 | 核心考点 |
|------|------|----------|
| Day 1 | Vue 3 核心基础 | 响应式系统、Composition API、生命周期、模板语法、组件通信基础 |
| Day 2 | 组件深度与进阶 | 插槽、Provide/Inject、混合（Mixin）/自定义指令、KeepAlive、Teleport、Suspense |
| Day 3 | 状态管理与路由 | Pinia（核心）、Vue Router 4（守卫、懒加载、History 模式）、Vuex 对比 |
| Day 4 | 性能优化与工程化 | 虚拟 DOM Diff、v-memo / v-once、代码分割、异步组件、Vite 构建、SSR 基础 |
| Day 5 | 手写题与综合实战 | 手写简易响应式、手写简易 Vue Router、手写简易 Pinia、项目架构与常见问题排查 |

---

# Day 1 — Vue 3 核心基础（重点掌握）

## 1. Vue 3 响应式系统（面试高频）

### 1.1 响应式 API 对比

| API | 作用 | 返回值 | 适用场景 |
|-----|------|--------|----------|
| `ref()` | 创建基本类型响应式数据 | `{ value }` 包装对象 | string、number、boolean 等原始值 |
| `reactive()` | 创建对象响应式代理 | Proxy 对象 | 对象、数组、Map、Set 等引用类型 |
| `shallowRef()` | 仅追踪 `.value` 本身，不深层响应 | `{ value }` | 大对象不需要深层响应，或自行管理内部变更 |
| `shallowReactive()` | 仅对象第一层属性响应 | Proxy 对象 | 同上，仅第一层属性需响应 |
| `readonly()` | 创建只代理（不可修改） | 只读 Proxy | 只读状态共享 |
| `toRef()` / `toRefs()` | 从响应式对象提取属性的 ref | Ref | 解构响应式对象时保持响应性 |

### 1.2 `ref` 与 `reactive` 的区别（必考）

- `ref` 适用于任何类型，访问/修改需通过 `.value`（模板中自动解包）；
- `reactive` 仅适用于对象，直接访问属性，但**解构会丢失响应性**，需配合 `toRefs`；
- `ref` 内部是通过 `reactive` 包装一个 `{ value: value }` 对象实现的；
- `reactive` 基于 ES6 `Proxy`，无法对原始类型使用。

### 1.3 响应式原理（Vue 3 vs Vue 2）

- **Vue 2**：`Object.defineProperty` + `dep`/`watcher`。缺点：无法检测属性新增/删除、数组索引/长度变更需特殊处理（`Vue.set`）。
- **Vue 3**：`Proxy`（`reactive` / `readonly` 等）。优点：可拦截 `deleteProperty`、`set`、`ownKeys` 等 13 种操作，原生支持 Map/Set，无需 `Vue.set`；缺点：IE 不支持 Proxy，无法 polyfill。

### 1.4 `effect` / `track` / `trigger`（简易版手写重点）

Vue 3 响应式核心三步：
1. `track`：依赖收集（读取属性时，将当前 effect 注册到该属性的 dep 集合）
2. `trigger`：依赖触发（修改属性时，通知所有关联的 effect 重新执行）
3. `effect`：副作用函数，负责执行并追踪依赖

> Day 5 会要求手写一个简易的 `reactive` + `effect` 实现，这里先理解机制即可。

---

## 2. Composition API（`<script setup>`）

### 2.1 基础语法

```vue
<script setup>
import { ref, reactive, computed, watch, onMounted } from 'vue'

const count = ref(0)
const state = reactive({ name: 'wallish' })
const double = computed(() => count.value * 2)

function increment() {
  count.value++
}
</script>

<template>
  <div>{{ count }} {{ double }} {{ state.name }}</div>
  <button @click="increment">+</button>
</template>
```

### 2.2 `<script setup>` 特点（必考）

- 无需 `return`，`setup` 中的变量/函数直接暴露给模板；
- 组件选项（`name`、`inheritAttrs` 等）通过 `defineOptions` 声明；
- `defineProps` / `defineEmits` 编译器宏，无需导入，类型推导友好；
- `defineExpose` 显式暴露给父组件的实例属性/方法；
- 顶层绑定会被编译为 `setup` 返回值，**模板中直接可用**。

### 2.3 `setup()` 选项式 API（Vue 2 风格兼容）

```js
export default {
  setup(props, { emit, slots, attrs, expose }) {
    // props 是响应式的，但解构会丢失响应性，需 toRefs(props)
    return { ... }
  }
}
```

---

## 3. 生命周期（Vue 3）

| 选项式 API | Composition API (`<script setup>`) | 时机 |
|------------|-----------------------------------|------|
| `beforeCreate` | 不需要（`setup()` 执行时即等价） | 组件实例创建前 |
| `created` | 不需要（`setup()` 执行时即等价） | 组件实例创建后 |
| `beforeMount` | `onBeforeMount` | 挂载前 |
| `mounted` | `onMounted` | 挂载后，可操作 DOM |
| `beforeUpdate` | `onBeforeUpdated` | 更新前 |
| `updated` | `onUpdated` | 更新后 |
| `beforeUnmount` | `onBeforeUnmount` | 卸载前 |
| `unmounted` | `onUnmounted` | 卸载后，清理定时器/事件监听 |
| `errorCaptured` | `onErrorCaptured` | 捕获子组件错误 |
| `renderTracked` | `onRenderTracked` | 调试依赖追踪 |
| `renderTriggered` | `onRenderTriggered` | 调试依赖触发 |

> **注意**：`<script setup>` 中 `setup` 是同步执行的，异步操作需用 `onMounted` 或 `<Suspense>` + 顶层 `await`。

---

## 4. 模板语法

### 4.1 插值与指令

- 文本插值：`{{ msg }}`、`{{{ html }}}`（不推荐，有 XSS 风险，用 `v-html`）
- `v-html` / `v-text`
- `v-bind`（`: `） / `v-on`（`@`）
- `v-model`（双向绑定，组件上等价于 `:value` + `@update:modelValue`）
- `v-if` / `v-else-if` / `v-else`
- `v-show`（切换 `display`，始终渲染 DOM，适合高频切换）
- `v-for`（`key` 必须绑定，推荐使用唯一 ID，避免使用 `index`）

### 4.2 `v-if` vs `v-show`

- `v-if`：真实条件渲染，不满足时 DOM 节点不存在，懒加载友好，切换开销大；
- `v-show`：始终渲染，切换 CSS `display`，切换开销小，初始渲染开销大；
- 面试问法：频繁切换用 `v-show`，不常变动用 `v-if`。

---

## 5. Class 与 Style 绑定

### 5.1 Class 绑定

```vue
<!-- 对象语法 -->
<div :class="{ active: isActive, 'text-danger': hasError }"></div>

<!-- 数组语法 -->
<div :class="[activeClass, errorClass]"></div>

<!-- 三元表达式 -->
<div :class="isActive ? 'active' : ''"></div>
```

### 5.2 Style 绑定

```vue
<!-- 对象语法 -->
<div :style="{ color: activeColor, fontSize: fontSize + 'px' }"></div>

<!-- 数组语法（多个样式对象合并） -->
<div :style="[baseStyles, overridingStyles]"></div>

<!-- 自动添加浏览器前缀 -->
<div :style="{ display: ['-webkit-box', '-ms-flexbox', 'flex'] }"></div>
```

---

## 6. 条件渲染与列表渲染

### 6.1 `v-for` 的 `key`

- `key` 给 Vue 的 Diff 算法提供节点身份标识，避免复用错误的 DOM 节点；
- 必须是字符串或数字，推荐使用数据的唯一 ID；
- 不要使用 `Math.random()` 或数组 `index`（当列表增删时会导致 DOM 复用错误、状态混乱）。

### 6.2 `v-for` 与 `v-if` 优先级

- Vue 2：`v-for` 优先级高于 `v-if`，每次循环都求解 `v-if`，性能差；
- Vue 3：`v-if` 优先级高于 `v-for`，推荐在 `v-for` 外层或通过计算属性过滤列表，避免在 `v-for` 内使用 `v-if`。

---

## 7. 事件处理与表单绑定

### 7.1 事件修饰符

- `.stop`：阻止冒泡（`event.stopPropagation()`）
- `.prevent`：阻止默认行为（`event.preventDefault()`）
- `.capture`：捕获模式触发
- `.self`：只当事件目标是自身元素时触发
- `.once`：只触发一次
- `.passive`：滚动事件默认行为不阻塞，提升移动端滚动性能

### 7.2 按键修饰符

- `.enter`、`.tab`、`.delete`、`.esc`、`.space`、`.up`/`.down`/`.left`/`.right`
- 自定义按键别名：`config.keyCodes`

### 7.3 `v-model` 修饰符

- `.lazy`：变更为 `change` 事件而非 `input` 事件
- `.number`：自动将输入转为数字
- `.trim`：自动去除首尾空格

### 7.4 组件上的 `v-model`

Vue 3 组件 `v-model` 默认对应 `:model-value` 和 `@update:modelValue`；可通过 `model { prop: 'value', event: 'input' }` 自定义（需配合 `defineModel` 或 `defineProps`/`defineEmits`）。

---

## 8. 组件通信基础（Day 1 掌握，Day 2 深化）

| 方式 | 方向 | 说明 |
|------|------|------|
| `props` | 父 → 子 | 父组件通过属性传值，子组件通过 `defineProps` 接收 |
| `emit` | 子 → 父 | 子组件通过 `defineEmits` 触发事件，父组件监听 |
| `v-model` | 双向 | 语法糖，等价于 `props` + `emit` |
| `$attrs` / `$listeners` | 透传 | 非 prop 特性透传给子组件（Vue 3 `inheritAttrs: false` 配合） |
| `provide` / `inject` | 祖先 → 后代 | 跨层级通信，Day 2 重点 |
| `ref` + `$parent` / `$root` | 直接访问实例 | 不推荐，破坏数据流单向性 |

### 8.1 `props` 验证

```js
const props = defineProps({
  title: String,
  count: {
    type: Number,
    default: 0,
    required: false
  },
  user: {
    type: Object as () => User,
    required: true
  }
})
```

### 8.2 `emit` 类型声明

```js
const emit = defineEmits(['update:title', 'submit'])
emit('update:title', newValue)
```

---

## 9. Day 1 自测清单

- [ ] 能解释 `ref` 和 `reactive` 的区别，并说明在模板中如何使用
- [ ] 能画出 Vue 3 响应式系统 `track` / `trigger` 的流程图
- [ ] 能说出 Vue 2 与 Vue 3 响应式原理的核心差异（`defineProperty` vs `Proxy`）
- [ ] 能列举 `<script setup>` 的 5 个以上特点
- [ ] 能说出生命周期钩子在 Composition API 中的对应写法
- [ ] 能说清 `v-if` 与 `v-show` 的适用场景
- [ ] 能解释 `v-for` 中 `key` 的作用及 `index` 为什么不推荐
- [ ] 能写出父子组件通过 `props` / `emit` 通信的代码
- [ ] 能解释 `v-model` 在原生元素和组件上的区别

---

## 9.1 Day 1 自测答案

### 1. `ref` 和 `reactive` 的区别及模板用法

- `ref()` 可包装任意值，通过 `.value` 在 JavaScript 中读写；在模板顶层使用时会自动解包，不需要写 `.value`。
- `reactive()` 为对象创建深层响应式代理，直接通过属性访问；把属性解构到普通变量会失去响应性，可用 `toRefs()` 保持响应性。
- 实践中两者都可用于对象；需要整体替换状态时通常用 `ref`，需要直接操作对象属性时常用 `reactive`。

```vue
<script setup>
import { ref, reactive, toRefs } from 'vue'

const count = ref(0)
const state = reactive({ name: 'wallish' })
const { name } = toRefs(state)
</script>

<template>
  <p>{{ count }} / {{ state.name }} / {{ name }}</p>
</template>
```

### 2. `track` / `trigger` 流程

```text
effect 执行
  └─ 读取 reactive 对象的属性（Proxy get）
       └─ track(target, key)：记录当前 effect 到该属性的依赖集合

修改属性（Proxy set / deleteProperty）
  └─ trigger(target, key)：取出该属性的依赖集合
       └─ 调度或重新运行相关 effect
            └─ effect 再次读取属性并更新依赖
```

### 3. Vue 2 与 Vue 3 响应式原理

- Vue 2 主要用 `Object.defineProperty` 为已有属性设置 getter/setter；新增、删除属性及数组索引变化等场景需要额外处理，例如 `Vue.set`。数组常用变更方法由 Vue 特殊拦截。
- Vue 3 主要用 `Proxy` 代理对象，可拦截读取、赋值、删除等操作，能处理新增属性，并更自然地支持数组、Map、Set 等集合类型。
- Proxy 无法通过 polyfill 完整支持旧版不支持它的浏览器（例如 IE）。

### 4. `<script setup>` 的特点

1. 编译时语法糖，减少 `setup()` 中的样板代码。
2. 顶层变量、函数和导入的组件可直接在模板中使用，无需 `return` 或注册组件。
3. `defineProps`、`defineEmits`、`defineExpose` 等是编译器宏，无需从 Vue 导入。
4. 类型声明与 TypeScript 支持较好，编译器可推导 props 和事件类型。
5. 默认不向父组件暴露内部绑定；需要通过 `defineExpose()` 显式公开。
6. 支持顶层 `await`，此时组件会使用异步 setup，通常需要 `<Suspense>` 等待。
7. 可用 `defineOptions()` 声明组件选项（Vue 3.3+）。

### 5. 生命周期钩子对应关系

| 选项式 API | Composition API |
|---|---|
| `beforeCreate` / `created` | 无对应钩子；`setup()` 执行时可完成相应初始化 |
| `beforeMount` | `onBeforeMount` |
| `mounted` | `onMounted` |
| `beforeUpdate` | `onBeforeUpdate` |
| `updated` | `onUpdated` |
| `beforeUnmount` | `onBeforeUnmount` |
| `unmounted` | `onUnmounted` |
| `errorCaptured` | `onErrorCaptured` |
| `activated` / `deactivated` | `onActivated` / `onDeactivated`（配合 `KeepAlive`） |

`onMounted` 常用于依赖 DOM 的操作；`onUnmounted` 常用于清理定时器和事件监听。

### 6. `v-if` 与 `v-show`

- `v-if` 按条件创建或销毁 DOM/组件，初始条件为假时不会渲染，适合不频繁改变或需要按需创建的内容。
- `v-show` 始终渲染，只切换 CSS `display`，适合频繁显示/隐藏的内容。
- 简单判断：切换频繁选 `v-show`；条件少变或初始不需要渲染时选 `v-if`。

### 7. `v-for` 中 `key` 的作用

`key` 为列表节点提供稳定身份，帮助 Vue 在更新时判断节点应复用、移动还是删除。应优先使用数据中稳定且唯一的 ID。数组增删或排序时，`index` 会对应到不同的数据项，可能造成 DOM、输入状态或子组件状态错配；静态且不会重排的列表使用 index 才可能合适。

```vue
<li v-for="item in items" :key="item.id">{{ item.name }}</li>
```

### 8. 父子组件用 `props` / `emit` 通信

子组件通过 props 接收父组件数据，通过 emit 向父组件发送事件；不要直接修改 props。

```vue
<!-- Child.vue -->
<script setup>
const props = defineProps({ count: { type: Number, required: true } })
const emit = defineEmits(['increment'])
</script>

<template>
  <button @click="emit('increment', props.count + 1)">当前值：{{ props.count }}</button>
</template>
```

```vue
<!-- Parent.vue -->
<script setup>
import { ref } from 'vue'
import Child from './Child.vue'

const count = ref(0)
function updateCount(next) {
  count.value = next
}
</script>

<template>
  <Child :count="count" @increment="updateCount" />
</template>
```

### 9. 原生元素和组件上的 `v-model`

- 原生表单元素：Vue 根据元素类型绑定对应 DOM 属性和事件。文本输入通常是 `value` + `input`；checkbox、radio、select 等会按类型使用相应的状态与事件。
- Vue 3 组件：默认是 `modelValue` prop 加 `update:modelValue` 事件；`v-model:title` 等参数形式对应具名 prop 和 `update:title` 事件。它本质上是 prop 与事件的语法糖。
- Vue 3.4+ 可在子组件中用 `defineModel()` 简化组件模型声明。

```vue
<!-- 父组件：两种写法等价 -->
<MyInput v-model="message" />
<MyInput :model-value="message" @update:model-value="message = $event" />
```

---

## 10. Day 1 建议练习（结合 wallish 项目）

1. 打开 `src/App.vue`，尝试把 `homeQuery`、`searchResults` 等改为 `ref` / `reactive`；
2. 给底部 `.wallish-home__desk` 的按钮增加 `v-if` 权限控制（如未登录隐藏“下载视频”）；
3. 尝试写一个自定义 Hook `useCounter.js`，在 `CounterPage.vue` 中复用；
4. 对照 `src/main.js` 和 `src-tauri/src/lib.rs`，梳理 Tauri 命令调用在 Vue 组件中的生命周期位置（`onMounted` 中调用 `invoke`）。

---

> 下一阶段：Day 2 — 组件深度与进阶（插槽、Provide/Inject、KeepAlive、Teleport、Suspense 等）。