# Vue 3 响应式原理详解

> 基于 Vue 3.5.x（源码位于 `packages/reactivity`）。本文从「数据结构 → 依赖收集 → 触发更新 → 各 API 实现」逐层拆解，既讲原理也给出可运行的简化实现，适合面试深挖与源码阅读。

---

## 目录

- [1. 一句话概括](#1-一句话概括)
- [2. 总体架构与执行流程](#2-总体架构与执行流程)
- [3. 核心数据结构](#3-核心数据结构)
- [4. effect：副作用与 ReactiveEffect](#4-effect副作用与-reactiveeffect)
- [5. reactive：基于 Proxy 的代理](#5-reactive基于-proxy-的代理)
- [6. track / trigger：依赖收集与触发](#6-track--trigger依赖收集与触发)
- [7. 依赖清理与分支切换](#7-依赖清理与分支切换)
- [8. 调度器 scheduler：异步批处理](#8-调度器-scheduler异步批处理)
- [9. ref 的实现](#9-ref-的实现)
- [10. computed 的实现](#10-computed-的实现)
- [11. watch / watchEffect 的实现](#11-watch--watcheffect-的实现)
- [12. readonly 与浅响应](#12-readonly-与浅响应)
- [13. 数组与集合类型的处理](#13-数组与集合类型的处理)
- [14. 常见「响应式丢失」场景](#14-常见响应式丢失场景)
- [15. Vue 2 与 Vue 3 响应式对比](#15-vue-2-与-vue-3-响应式对比)
- [16. 源码文件对照表](#16-源码文件对照表)
- [17. 完整手写简化版](#17-完整手写简化版)
- [18. 面试速答清单](#18-面试速答清单)

---

## 1. 一句话概括

Vue 3 的响应式系统本质是 **「数据劫持 + 派发更新」**：

- 用 **`Proxy`** 拦截对象的读 / 写操作；
- **读（get）** 时做 **依赖收集（track）**：记录"哪个副作用函数用到了这个属性"；
- **写（set）** 时做 **派发更新（trigger）**：找到依赖该属性的所有副作用函数并重新执行。

整个系统由三个核心概念支撑：**`Proxy`（劫持）+ `effect`（副作用）+ 响应式依赖图（记录关系）**。

```
读取属性 ──► get 拦截 ──► track ──► 把当前 effect 存入该属性的 dep
                                          │
修改属性 ──► set 拦截 ──► trigger ──► 取出该属性的所有 effect 并执行
                                          │
                                    effect 重新执行（如重新渲染组件）
```

---

## 2. 总体架构与执行流程

### 2.1 模块构成

`@vue/reactivity` 包的核心模块：

| 模块 | 文件（源码） | 职责 |
|------|-------------|------|
| `reactive` | `reactive.ts` | 创建/缓存 Proxy 代理 |
| `effect` | `effect.ts` | 定义 `ReactiveEffect`、`track`、`trigger` |
| `ref` | `ref.ts` | 基本类型响应式封装 |
| `computed` | `computed.ts` | 计算属性（内部就是一个带缓存的 effect） |
| `watch` | `watch.ts` | `watch` / `watchEffect` |
| `dep` | `dep.ts` | `Dep` 类（依赖集合） |
| `baseHandlers` | `baseHandlers.ts` | 对象/数组的 Proxy handler |
| `collectionHandlers` | `collectionHandlers.ts` | Map/Set/WeakMap/WeakSet 的 handler |
| `operations` | `operations.ts` | `TrackOpTypes` / `TriggerOpTypes` 枚举 |

### 2.2 一次完整的更新链路

以组件渲染为例（结合 `@vue/runtime-core`）：

```text
1. 组件首次渲染
   └─ 执行 render 函数（被包装成 renderEffect）
       └─ 读取响应式数据，触发 Proxy 的 get
           └─ track(target, key)：收集「当前的渲染 effect」

2. 数据变更（响应式数据被修改）
   └─ 触发 Proxy 的 set
       └─ trigger(target, key)
           └─ 取出 dep 中收集的渲染 effect，调用其 scheduler
               └─ 组件更新任务进入异步队列（queueJob）
                   └─ 微任务（Promise.then）中批量刷新队列
                       └─ 重新执行 render，生成新 VNode，patch 到 DOM
```

> 注意：响应式系统本身只管「依赖收集 + 通知」，**"重新渲染组件"是 runtime-core 在 effect 的调度器里做的事**。`@vue/reactivity` 是独立可用的（可脱离 Vue 单独 import）。

---

## 3. 核心数据结构

这是理解整座大厦的地基，务必记牢。

### 3.1 依赖图：WeakMap → Map → Set

```text
targetMap: WeakMap<target, depsMap>
   │
   ├─ target1（原始对象） ──► depsMap: Map<key, dep>
   │                             ├─ 'name' ──► dep: Set<ReactiveEffect>  { effectA, effectB }
   │                             └─ 'age'  ──► dep: Set<ReactiveEffect>  { effectA }
   │
   └─ target2（第一个对象被回收时，整条依赖自动 GC）
```

对应类型：

```ts
type Effect = ReactiveEffect
type Dep = Set<ReactiveEffect>
type KeyToDepMap = Map<any, Dep>
const targetMap = new WeakMap<object, KeyToDepMap>()
```

**为什么用这些容器？**

- `WeakMap`：key 是原始对象，**不阻止垃圾回收**。对象没被引用时可被回收，依赖图随之释放，避免内存泄漏。
- `Map`：一个对象有多个属性，用 key 分组。
- `Set`：一个属性可能被多个 effect 依赖，用 Set 去重，且天然支持增删。

### 3.2 全局状态

```ts
let activeEffect: ReactiveEffect | undefined   // 当前正在执行的 effect
const effectStack: ReactiveEffect[] = []       // effect 栈，处理嵌套 effect

let shouldTrack = true                          // 是否允许收集（有些 effect 不应收集）
```

- `activeEffect`：**任何时刻只可能有一个正在执行的 effect**。`track` 时把它塞进 dep。
- `effectStack`：嵌套 effect 时，内层执行完要恢复外层为 activeEffect，故用栈。

### 3.3 Dep 类（Vue 3.4+）

早期版本用裸 `Set`，Vue 3.4 起封装成 `Dep` 类，增加了 `computed` 相关的双版本标记（`_sc` / `_nc`）等优化。简化理解为「一个带去重能力的副作用集合」即可。

---

## 4. effect：副作用与 ReactiveEffect

### 4.1 effect 是什么

`effect` 就是「一个会自动追踪依赖的函数」。它执行时读取了哪些响应式属性，就会被这些属性记住；属性变化时，它被重新执行。

渲染组件正是通过 `effect` 实现的：`render` 函数被包进 effect 里，读取数据 → 收集渲染依赖；数据变 → 重新 render。

### 4.2 ReactiveEffect 类（简化）

```ts
class ReactiveEffect {
  active = true
  deps: Dep[] = []        // 反向记录：这个 effect 被哪些 dep 收集了（用于清理）
  scheduler?: (job: any) => void  // 调度器

  constructor(public fn: () => any) {}

  run() {
    if (!this.active) return this.fn()  // 已停用的 effect 直接执行，不收集

    // 用栈保存/恢复 activeEffect，正确处理嵌套 effect
    effectStack.push(this)
    activeEffect = this
    shouldTrack = true
    try {
      return this.fn()   // 执行时读取响应式属性 → 触发 get → track
    } finally {
      effectStack.pop()
      activeEffect = effectStack[effectStack.length - 1]
    }
  }

  stop() {
    if (this.active) {
      cleanupEffect(this)  // 从所有 dep 中移除自己
      this.active = false
    }
  }
}
```

`deps` 数组与 `targetMap` 是**双向映射**：
- `targetMap` 记录 `属性 → effect`（触发时用）；
- `effect.deps` 记录 `effect → 属性`（清理 / 重构依赖时用）。

### 4.3 最简 effect

```js
function effect(fn) {
  const _effect = new ReactiveEffect(fn)
  _effect.run()
  const runner = _effect.run.bind(_effect)
  runner.effect = _effect
  return runner
}
```

> `runner` 允许手动触发 effect，`watch` 的返回值就是这种 runner 的变体。

---

## 5. reactive：基于 Proxy 的代理

### 5.1 createReactiveObject 主流程

```ts
function reactive(target) {
  // 1. 已是代理或只读代理，直接返回
  if (isReadonly(target)) return target
  // 2. 命中缓存（targetMap 与响应式系统无关的另一个 WeakMap：reactiveMap）
  const existingProxy = proxyMap.get(target)
  if (existingProxy) return existingProxy
  // 3. 仅代理 Object / Array / Map / Set 等可代理类型
  const targetType = getTargetType(target)
  if (targetType === TargetType.INVALID) return target
  // 4. 创建 Proxy 并缓存
  const proxy = new Proxy(
    target,
    targetType === TargetType.COLLECTION ? collectionHandlers : baseHandlers
  )
  proxyMap.set(target, proxy)
  return proxy
}
```

要点：

- **同一原始对象只创建一次代理**（`proxyMap` 缓存），保证 `reactive(obj) === reactive(obj)`。
- 对**普通对象/数组**用 `baseHandlers`，对 **Map/Set 等集合**用 `collectionHandlers`（因为集合操作语义不同）。
- 已经代理过的对象再次 `reactive` 会直接返回，避免代理套代理。

### 5.2 baseHandlers：get / set

`baseHandlers` 是一个含 `get` / `set` / `deleteProperty` / `has` / `ownKeys` 的对象。

**get 拦截器**（负责收集依赖 + 递归代理嵌套对象）：

```ts
const get = createGetter()
function createGetter(isReadonly = false, shallow = false) {
  return function get(target, key, receiver) {
    // 特殊标记位，用于 isReactive / isRef 判断
    if (key === ReactiveFlags.IS_REACTIVE) return !isReadonly
    if (key === ReactiveFlags.RAW) return target

    const res = Reflect.get(target, key, receiver)  // 取值本体
    if (isSymbol(key)) return res                      // 不追踪 Symbol 内置（如 Symbol.iterator）

    if (!isReadonly) {
      track(target, TrackOpTypes.GET, key)             // ★ 依赖收集
    }

    if (shallow) return res                            // 浅响应：不递归

    // ★ 惰性深层代理：只有读取到嵌套对象时才递归 reactive
    if (isObject(res)) {
      return isReadonly ? readonly(res) : reactive(res)
    }
    return res
  }
}
```

**关键设计：惰性代理（lazy proxy）**
- 只代理「被访问到」的嵌套对象，而非初始化时递归遍历全部属性。
- 相比 Vue 2 的递归 `defineProperty`，**首屏代理开销大幅降低**，深层对象「用到了才代理」。

**set 拦截器**（负责派发更新）：

```ts
function createSetter(shallow = false) {
  return function set(target, key, value, receiver) {
    let oldValue = target[key]

    // 数组/对象的一些特殊判断（如 length 变化）
    const hadKey = Array.isArray(target) && isIntegerKey(key)
      ? Number(key) < target.length
      : hasOwn(target, key)

    const result = Reflect.set(target, key, value, receiver)
    // 数据源是原始对象本身时才触发，避免原型链导致的重复触发
    if (target === toRaw(receiver)) {
      if (!hadKey) {
        trigger(target, TriggerOpTypes.ADD, key, value)     // 新增属性
      } else if (hasChanged(value, oldValue)) {
        trigger(target, TriggerOpTypes.SET, key, value, oldValue)  // 修改属性
      }
    }
    return result
  }
}
```

要点：
- **新增 vs 修改**区分 `ADD` / `SET`，通知更精细（新增时依赖 `ownKeys` 的 effect 也要触发）。
- `hasChanged` 用 `Object.is` 比较（处理 `NaN`、`+0/-0`），**值没变不触发**，避免无意义更新。
- `target === toRaw(receiver)` 防止原型链上 set 多次触发。

### 5.3 为什么用 Proxy 而不是 defineProperty

- Proxy 能拦截 **13 种**操作（get/set/has/deleteProperty/ownKeys/getOwnPropertyDescriptor/defineProperty...），`defineProperty` 只能拦截 get/set。
- 能**监听属性新增、删除**，能监听 **数组索引/长度变化**，原生支持 **Map/Set**。
- 无需 `Vue.set / Vue.delete` 这类补丁 API。
- 代价：不支持 IE11（无法 polyfill），需真 Proxy 环境。

---

## 6. track / trigger：依赖收集与触发

### 6.1 track（读取时收集）

```ts
function track(target, type, key) {
  if (!isTracking()) return   // 没有 activeEffect 或 shouldTrack=false，不收集

  let depsMap = targetMap.get(target)
  if (!depsMap) {
    targetMap.set(target, (depsMap = new Map()))
  }
  let dep = depsMap.get(key)
  if (!dep) {
    depsMap.set(key, (dep = createDep(() => depsMap!.delete(key))))
  }
  trackEffects(dep)
}

function trackEffects(dep) {
  if (dep.has(activeEffect)) return   // 已收集，去重
  dep.add(activeEffect)
  activeEffect!.deps.push(dep)        // 反向记录，供 cleanup 使用
}
```

流程：**当前 target → 找到 depsMap → 找到 key 对应的 dep → 把 activeEffect 加进去**，同时把 dep 反向记到 `effect.deps`。

### 6.2 trigger（修改时触发）

```ts
function trigger(target, type, key, newValue, oldValue) {
  const depsMap = targetMap.get(target)
  if (!depsMap) return   // 从未被收集过，直接返回

  let deps: (Dep | undefined)[] = []

  if (type === TriggerOpTypes.CLEAR) {
    deps = [...depsMap.values()]            // 集合 clear：触发所有
  } else {
    if (key === 'length' && Array.isArray(target)) {
      // 数组 length 变化：所有索引大于等于新长度的、以及 length 自身依赖都要触发
      depsMap.forEach((dep, k) => {
        if (k === 'length' || (!isSymbol(k) && Number(k) >= newValue)) deps.push(dep)
      })
    } else {
      if (key !== undefined) deps.push(depsMap.get(key))
      // 新增属性：遍历类 effect（ownKeys）也要触发
      if (type === TriggerOpTypes.ADD &&
          (!Array.isArray(target) || !isIntegerKey(key))) {
        deps.push(depsMap.get(ITERATE_KEY))
      }
    }
  }

  // 统一触发
  if (deps.length === 1) {
    if (deps[0]) triggerEffects(deps[0])
  } else {
    const effects: ReactiveEffect[] = []
    for (const dep of deps) if (dep) effects.push(...dep)
    triggerEffects(createDep(effects))   // 多 dep 去重后触发
  }
}

function triggerEffects(dep) {
  const effects = [...dep]  // ★ 拷贝，防止执行中修改 dep
  // 先触发普通 effect，再触发 computed（computed 内部有依赖，后触发避免重复计算）
  for (const effect of effects) triggerEffect(effect)

  function triggerEffect(effect) {
    if (effect !== activeEffect || effect.allowRecurse) {
      if (effect.scheduler) {
        effect.scheduler()   // ★ 有调度器就走调度器（渲染 effect 的调度器是 queueJob）
      } else {
        effect.run()         // 没调度器直接同步执行
      }
    }
  }
}
```

要点：

- **为什么拷贝 `[...dep]`**：触发时 effect 内部可能修改集合（触发收集/清理），直接遍历原 Set 会漏跑或死循环。
- **`effect !== activeEffect`**：防止 effect 触发自身导致无限递归（除非 `allowRecurse`）。
- **新增属性要通知 `ITERATE_KEY`**：因为 `Object.keys` 遍历类逻辑依赖整个对象的 key 集合，新增属性后需重跑。
- **数组 `length` 特殊处理**：截断数组时，被删除索引对应的 effect 也要触发。

---

## 7. 依赖清理与分支切换

### 7.1 问题：依赖残留

```js
const state = reactive({ ok: true, text: 'hello' })
effect(() => {
  // 当 ok 为 true 时，只读取 text；当 ok 为 false 时，只读取 other
  console.log(state.ok ? state.text : 'no')
})
```

第一次执行读取了 `ok`、`text`，`dep` 里有两个依赖。若之后 `ok` 改成 `false`，effect 重跑只读取 `ok`，但 **`text` 的 dep 里仍残留这个 effect**——以后修改 `text` 会触发一次「不该触发」的更新（虽然结果没变，但白跑一次）。

### 7.2 解决：每次执行前清理旧依赖

```ts
function cleanupEffect(effect) {
  const { deps } = effect
  for (let i = 0; i < deps.length; i++) {
    deps[i].delete(effect)   // 从每个 dep 中移除自己
  }
  deps.length = 0            // 清空反向记录
}
```

在 `ReactiveEffect.run()` 中，执行 `fn` **之前**先 `cleanupEffect(this)`：

```ts
run() {
  cleanupEffect(this)   // ★ 先清理旧依赖
  effectStack.push(this)
  activeEffect = this
  try { return this.fn() }   // 重新收集本次真正用到的依赖
  finally { /* pop 恢复 */ }
}
```

这样每次执行都「重建依赖」，分支切换后不会残留无用依赖。

> `stop()` 也调用 `cleanupEffect`，彻底停用 effect。

### 7.3 嵌套 effect 与 effect 栈

```js
effect(() => {
  effect(() => { /* 内层 */ })
  // 内层执行完后，activeEffect 必须恢复为外层，否则后续读取会被错误收集到内层
})
```

用 `effectStack`：进入时 push，`finally` 里 pop，然后把 `activeEffect` 设为栈顶。保证「谁在跑，activeEffect 就是谁」。

---

## 8. 调度器 scheduler：异步批处理

### 8.1 为什么需要调度器

若每次 set 都同步重渲染，一个函数里改 10 个值就会渲染 10 次，性能极差。Vue 用**调度器 + 微任务队列**把更新合并。

### 8.2 组件更新调度

`runtime-core` 的渲染 effect 带一个 `scheduler`，它调用 `queueJob(job)`：

```ts
// 简化版（runtime-core/scheduler.ts）
const queue = []
let isFlushPending = false

function queueJob(job) {
  if (!queue.includes(job)) queue.push(job)   // 去重：同一组件多次 set 只入队一次
  queueFlush()
}

function queueFlush() {
  if (isFlushPending) return
  isFlushPending = true
  Promise.resolve().then(flushJobs)           // ★ 微任务中刷新
}

function flushJobs() {
  isFlushPending = false
  queue.sort((a, b) => a.id - b.id)           // 按组件 uid 排序，父先于子
  for (const job of queue) job()
  queue.length = 0
}
```

特性：

- **去重**：同一组件的更新任务在一个 tick 内只入队一次。
- **异步批处理**：同步代码里改多次，只渲染一次（微任务结束前合并）。
- **排序**：按组件 `uid` 升序，保证父组件先更新、子组件后更新（避免子先更新又因父更新再更新一次）。
- 这就是 `nextTick` 的原理：`nextTick(cb)` 本质是把回调推入同一个微任务队列之后执行。

### 8.3 effect 的两种执行方式

| 场景 | scheduler 行为 |
|------|---------------|
| 组件渲染 effect | 进入 `queueJob` 异步队列 |
| `watch` effect | 默认异步（`flush: 'pre'`），可配 `flush: 'sync' / 'post'` |
| `computed` effect | 有自己的 scheduler：只标记 `dirty = true`，不立即重算 |
| 普通 `effect()`（无 scheduler） | 同步 `effect.run()` |

---

## 9. ref 的实现

### 9.1 ref 解决什么问题

`ref` 让**基本类型**也能响应式。本质是把值包进一个 `{ value }` 对象，再对该对象做响应式处理。

### 9.2 RefImpl（简化）

```ts
class RefImpl {
  private _value: any
  private dep?: Dep
  private _rawValue: any
  public readonly __v_isRef = true

  constructor(value) {
    this._rawValue = toRaw(value)
    // 对象类型交给 reactive 深层处理；基本类型原样保存
    this._value = isObject(value) ? reactive(value) : value
  }

  get value() {
    trackRefValue(this)   // 收集依赖（对 this.dep 做 track）
    return this._value
  }

  set value(newVal) {
    const useDirectValue = this.__v_isShallow || isShallow(newVal) || isReadonly(newVal)
    newVal = useDirectValue ? newVal : toRaw(newVal)
    if (hasChanged(newVal, this._rawValue)) {
      this._rawValue = newVal
      this._value = useDirectValue ? newVal : toReactive(newVal)
      triggerRefValue(this, TriggerOpTypes.SET)  // 触发 this.dep
    }
  }
}

function trackRefValue(ref) {
  if (isTracking()) {
    trackEffects(ref.dep || (ref.dep = createDep()))
  }
}
```

关键点：

- ref 的依赖存在**自己内部的 `dep`** 上（不是 targetMap），因为 ref 不是普通对象。
- `ref(obj)` 内部 `value` 会用 `reactive` 包装，所以 `ref(obj).value === reactive(obj)`。
- 修改 `.value` 走 `hasChanged` 判断，值没变不触发。

### 9.3 模板中自动解包（unref）

- 模板里 `{{ count }}` 会自动解包 `.value`（编译期处理）。
- `reactive` 对象中的 ref 属性访问时自动解包（`get` 拦截器里 `if (isRef(res)) return res.value`）。
- 数组、Map 中的 ref **不会**自动解包，需要手动 `.value`。

### 9.4 相关工具

```ts
function unref(ref) { return isRef(ref) ? ref.value : ref }
function toValue(ref) { return isFunction(ref) ? ref() : unref(ref) }

function toRefs(obj) {
  const ret = {}
  for (const key in obj) {
    ret[key] = toRef(obj, key)   // 每项转成 { value } 的 ref，解构后仍响应
  }
  return ret
}

function toRef(obj, key) {
  // reactive 对象 → 用 getter/setter 关联；普通对象 → 存为 ref
  return isReactive(obj)
    ? { get value() { return obj[key] }, set value(v) { obj[key] = v }, __v_isRef: true }
    : new ObjectRefImpl(obj, key)
}
```

> **为什么 `reactive` 解构会丢失响应性**：解构是「取值」到普通变量，失去了 Proxy 的 getter 通道；用 `toRefs` 保持对原对象的引用即可。

---

## 10. computed 的实现

### 10.1 computed 的缓存原理

`computed` 本质是**一个带 scheduler 的懒执行 effect + 一个 dep**。核心：依赖不变时直接返回缓存，依赖变化时把 `dirty` 置为 `true`，下次读取才重算。

### 10.2 ComputedRefImpl（简化）

```ts
class ComputedRefImpl {
  private _value: any
  private dep?: Dep          // 供外部 effect 收集
  public _dirty = true       // ★ 脏标记
  public readonly effect: ReactiveEffect
  public readonly __v_isRef = true

  constructor(getter) {
    // 把 getter 包成 effect，并给它一个 scheduler
    this.effect = new ReactiveEffect(getter, () => {
      if (!this._dirty) {
        this._dirty = true
        triggerRefValue(this)   // 标记脏 + 通知外部依赖方
      }
    })
    this.effect.computed = this
  }

  get value() {
    trackRefValue(this)         // 外部 effect 依赖该 computed
    if (this._dirty) {          // 只有脏了才重新计算
      this._dirty = false
      this._value = this.effect.run()
    }
    return this._value
  }
}
```

### 10.3 执行流程

```text
首次读取 computed.value
  └─ dirty=true → 执行 getter（作为 effect.run）→ 收集 getter 里用到的响应式依赖
      → 缓存结果，dirty=false

再次读取（依赖未变）
  └─ dirty=false → 直接返回缓存值，不执行 getter   ← 缓存生效

依赖变化
  └─ 触发 getter effect 的 scheduler → dirty=true，并 trigger computed 自身的 dep
      → 通知依赖 computed 的外部 effect（如渲染）

下次读取
  └─ dirty=true → 重新执行 getter，更新缓存
```

要点：

- **懒执行**：不在创建时计算，第一次访问 `.value` 才跑。
- **缓存**：依赖不变时零计算；依赖变时只标记脏，下次访问才算。
- `computed` 自身也是一个 ref（有 `.value`、`__v_isRef`）。
- computed 的 effect 同时被「依赖它的 effect」track（链式依赖）。

---

## 11. watch / watchEffect 的实现

### 11.1 watchEffect

`watchEffect` 立即执行一次，自动收集回调中读取的响应式依赖，依赖变化时重新执行。

```ts
function watchEffect(fn, options) {
  const effect = new ReactiveEffect(fn, () => {
    // 默认异步：flush === 'post' 则 queuePostFlushCb，否则 queueJob
    if (options?.flush === 'sync') effect.run()
    else if (options?.flush === 'post') queuePostFlushCb(effect.run.bind(effect))
    else queueJob(effect.run.bind(effect))
  })
  effect.run()   // 立即执行一次，收集依赖
  return () => effect.stop()
}
```

### 11.2 watch

`watch` 是「指定依赖源 + 新旧值回调」，比 watchEffect 更精确：

```ts
function watch(source, cb, { immediate, deep, flush } = {}) {
  let getter
  if (isRef(source)) {
    getter = () => source.value                // ref 源
  } else if (isReactive(source)) {
    getter = () => source                       // reactive 源（触发依赖收集）
    deep = true                                  // reactive 默认深监听
  } else if (isArray(source)) {
    getter = () => source.map(s => traverse(s)) // 多源
  } else {
    getter = () => source()                      // getter 函数源
  }
  if (deep) {
    const baseGetter = getter
    getter = () => traverse(baseGetter())        // traverse 递归读取，完成深层收集
  }

  let oldValue
  const job = () => {
    const newValue = effect.run()
    cb(newValue, oldValue, onCleanup)
    oldValue = newValue
  }
  const effect = new ReactiveEffect(getter, job)  // scheduler 里跑 job
  if (immediate) job()
  else oldValue = effect.run()                    // 先跑一次拿到初始旧值

  return () => effect.stop()
}
```

要点：

- **依赖收集源头不同**：`watch` 只收集 getter 里访问的数据；`watchEffect` 收集回调函数体内访问的数据。
- **deep**：`traverse` 递归读取对象所有属性，把深层属性也收集进依赖。
- **flush 时机**：`pre`（渲染前，默认）/ `post`（渲染后）/ `sync`（同步）。
- **onCleanup**：回调第三个参数，可在下次执行前清理副作用（如取消过期请求）。

---

## 12. readonly 与浅响应

### 12.1 readonly

`readonly` 创建一个**只读代理**：读取会 `track`（可被依赖），但写入会被拦截并警告，且**不会** `trigger`。

```ts
function createGetter(isReadonly = false, shallow = false) { /* 见 5.2 */ }

function createSetter(shallow = false) {
  return function set() {
    console.warn('Set operation on key ... failed: target is readonly.')
    return true
  }
}
function createDeleteProperty() {
  return function deleteProperty() {
    console.warn('Delete operation ... target is readonly.')
    return true
  }
}
```

特性：

- 深层也只读（`isReadonly` 时 get 返回 `readonly(res)`）。
- `readonly` 代理**不收集依赖给自身**（只读数据的变更由原始对象驱动）。
- `isReadonly(proxy)` 为 `true`，通过内部标记 `ReactiveFlags.IS_READONLY` 判断。

### 12.2 shallowReactive / shallowRef / shallowReadonly

| API | 行为 |
|-----|------|
| `shallowReactive(obj)` | **只代理第一层**属性，嵌套对象保持原样（不递归 reactive） |
| `shallowRef(val)` | **只追踪 `.value` 的替换**，`.value` 内部对象深层变化不触发 |
| `shallowReadonly(obj)` | 只读代理，且只第一层 |

```ts
// shallow：get 拦截器里 if (shallow) return res —— 不递归代理
// shallowRef：get value 不 track 内部，只 track ref 本身；且设置 __v_isShallow
```

用途：大对象 / 第三方实例（如地图、图表）不需要深层响应，用浅响应避免性能浪费。

### 12.3 triggerRef

```ts
function triggerRef(ref) {
  triggerRefValue(ref, TriggerOpTypes.SET)
}
```

对 `shallowRef` 的深层修改后，手动 `triggerRef` 强制触发一次更新。

---

## 13. 数组与集合类型的处理

### 13.1 数组

数组也是对象，但索引访问和 `length` 有特殊性：

- **索引访问** `arr[0]`：走 `baseHandlers.get`，正常 track。Vue 3 能监听索引赋值（`arr[0] = x`），Vue 2 不行。
- **length**：`arr.length = n` 走 set 拦截器；trigger 时特殊处理——把索引 `>= n` 的 dep 一并触发。
- **变更方法** `push/pop/shift/unshift/splice`：本质是索引 + length 操作，Proxy 能全部拦截，无需 Vue 2 的数组方法改写。

```ts
// trigger 中对 length 变化：
if (key === 'length' && Array.isArray(target)) {
  depsMap.forEach((dep, k) => {
    if (k === 'length' || (!isSymbol(k) && Number(k) >= newValue)) {
      deps.push(dep)
    }
  })
}
```

> 注意：数组 length 变大（如 `arr.length = 10`）通常不需要触发（新位置是 empty），Vue 只关心「截断」场景。

### 13.2 Map / Set / WeakMap / WeakSet

集合用 `collectionHandlers`，因为 `map.get` 等方法被 Proxy 拦截后 `this` 指向 Proxy，需特殊处理。核心是**包装原生方法**：

```ts
// collectionHandlers 里创建 mutableInstrumentations：get/set/add/delete/has/forEach...
function createInstrumentationGetter(isReadonly, shallow) {
  const instrumentations = shallow ? shallowInstrumentations : mutableInstrumentations
  return (target, key, receiver) => {
    if (key === ReactiveFlags.RAW) return target
    return Reflect.get(
      hasOwn(instrumentations, key) && key in target
        ? instrumentations
        : target,
      key,
      receiver
    )
  }
}

const mutableInstrumentations = {
  get(key) {
    const target = toRaw(this)
    track(target, TrackOpTypes.GET, key)      // 以 key 为依赖
    const res = target.get(key)
    return isObject(res) ? reactive(res) : res
  },
  set(key, value) {
    const target = toRaw(this)
    const hadKey = target.has(key)
    const oldValue = target.get(key)
    target.set(key, value)
    if (!hadKey) trigger(target, TriggerOpTypes.ADD, key, value)
    else if (hasChanged(value, oldValue)) trigger(target, TriggerOpTypes.SET, key, value)
  },
  add(value) {
    const target = toRaw(this)
    if (!target.has(value)) {
      target.add(value)
      trigger(target, TriggerOpTypes.ADD, value)  // Set 以 value 自身为 key
    }
    return this
  },
  // delete / clear / has / forEach ...
}
```

要点：

- **Map 用 key 作为依赖标识**，Set 用 value 自身作为依赖标识。
- 集合的 `forEach` 会收集 `ITERATE_KEY` 依赖（遍历依赖）。
- 取值时若为对象，同样惰性 `reactive` 包装。

---

## 14. 常见「响应式丢失」场景

面试高频「坑点」，理解后可反推原理。

### 14.1 解构 reactive 对象

```js
const state = reactive({ count: 0 })
const { count } = state   // ❌ 丢失响应性：count 是普通数字快照
```

解决：`const { count } = toRefs(state)`，用 `count.value` 访问。

### 14.2 替换整个 reactive 引用

```js
let state = reactive({ a: 1 })
state = reactive({ a: 2 })   // ✅ 换新对象仍响应，但旧引用上的依赖失效
// 更常见：在模板/函数里 let 变量被重新赋值，原 proxy 引用被丢弃
```

### 14.3 给 reactive 赋值基本类型

```js
let obj = reactive({})
obj = { a: 1 }   // ❌ 直接覆盖成普通对象，丢失响应
```

### 14.4 嵌套对象非响应入口

```js
const raw = { nested: { x: 1 } }
const state = reactive(raw)
raw.nested.x = 2          // ❌ 直接改原始对象，Proxy 感知不到
state.nested.x = 2        // ✅ 必须通过代理访问
```

### 14.5 ref 在数组 / 集合中不解包

```js
const arr = reactive([ref(0)])
arr[0]           // RefImpl 对象，不是 0，需要 arr[0].value
```

### 14.6 整体替换 reactive 里保存的数组

```js
const state = reactive({ list: [1, 2] })
state.list = [3, 4]   // ✅ set 拦截到替换，会触发
// 但若外部持有旧数组引用继续 push，旧数组不是代理 → 不触发
```

---

## 15. Vue 2 与 Vue 3 响应式对比

| 维度 | Vue 2 | Vue 3 |
|------|-------|-------|
| 核心 API | `Object.defineProperty` | `Proxy` |
| 拦截能力 | 只能拦截 get/set | 可拦截 13 种操作（get/set/has/deleteProperty/ownKeys/defineProperty…） |
| 新增/删除属性 | ❌ 需 `Vue.set` / `Vue.delete` | ✅ 原生支持 |
| 数组索引/长度 | ❌ 需重写数组 7 个方法 | ✅ 原生支持 |
| Map / Set | ❌ 不支持 | ✅ 原生支持 |
| 深度监听 | 初始化时**递归**递归遍历所有属性（性能差） | **惰性**代理，访问到才递归（性能好） |
| 内存 | 每个属性都建 Dep，初始化开销大 | 依赖按需建立 |
| IE 兼容 | ✅ 支持 | ❌ 不支持（Proxy 无法 polyfill） |
| 依赖收集结构 | `Dep` + `Watcher`，每个属性一个 Dep | `targetMap`(WeakMap) + `ReactiveEffect`，共享 dep |

> Vue 2 的 `data` 在 `new Vue` 时被 `Observer` 递归遍历，给每个属性 `defineProperty` 并 `new Dep()`；Vue 3 改为访问时才通过 Proxy + 惰性 reactive 建依赖，这是两个版本的核心架构差异。

---

## 16. 源码文件对照表

| 文件路径 | 内容 |
|---------|------|
| `packages/reactivity/src/reactive.ts` | `reactive` / `readonly` / `shallowReactive` / `isReactive` / `toRaw` |
| `packages/reactivity/src/baseHandlers.ts` | 对象/数组的 `mutableHandlers` / `readonlyHandlers` / `shallowHandlers` |
| `packages/reactivity/src/collectionHandlers.ts` | Map/Set 等集合的 handler |
| `packages/reactivity/src/effect.ts` | `ReactiveEffect`、`track`、`trigger`、`effectStack` |
| `packages/reactivity/src/dep.ts` | `Dep` 类、`createDep` |
| `packages/reactivity/src/ref.ts` | `RefImpl`、`ref`、`toRef`、`toRefs`、`unref` |
| `packages/reactivity/src/computed.ts` | `ComputedRefImpl`、`computed` |
| `packages/reactivity/src/watch.ts` | `watch` / `watchEffect` |
| `packages/reactivity/src/operations.ts` | `TrackOpTypes` / `TriggerOpTypes` 枚举 |
| `packages/runtime-core/src/renderer.ts` | `setupRenderEffect`：用 `ReactiveEffect` 包装组件渲染 |
| `packages/runtime-core/src/scheduler.ts` | `queueJob`、`flushJobs`、`nextTick` |

---

## 17. 完整手写简化版

把前面所有概念串成一个可运行的最小实现，覆盖 `reactive` / `effect` / 依赖清理 / `ref` / `computed` / 调度。

```js
// ========== 全局状态 ==========
let activeEffect = null
const effectStack = []
let shouldTrack = true
const targetMap = new WeakMap()

class ReactiveEffect {
  constructor(fn, scheduler) {
    this.fn = fn
    this.scheduler = scheduler
    this.deps = []
    this.active = true
  }
  run() {
    if (!this.active) return this.fn()
    cleanupEffect(this)
    try {
      effectStack.push(this)
      activeEffect = this
      shouldTrack = true
      return this.fn()
    } finally {
      effectStack.pop()
      activeEffect = effectStack[effectStack.length - 1]
    }
  }
  stop() {
    if (this.active) {
      cleanupEffect(this)
      this.active = false
    }
  }
}

function cleanupEffect(effect) {
  for (const dep of effect.deps) dep.delete(effect)
  effect.deps.length = 0
}

// ========== track / trigger ==========
function track(target, key) {
  if (!activeEffect || !shouldTrack) return
  let depsMap = targetMap.get(target)
  if (!depsMap) targetMap.set(target, (depsMap = new Map()))
  let dep = depsMap.get(key)
  if (!dep) depsMap.set(key, (dep = new Set()))
  if (!dep.has(activeEffect)) {
    dep.add(activeEffect)
    activeEffect.deps.push(dep)
  }
}

function trigger(target, key) {
  const depsMap = targetMap.get(target)
  if (!depsMap) return
  const dep = depsMap.get(key)
  if (!dep) return
  const effects = new Set(dep)
  effects.forEach((effect) => {
    if (effect === activeEffect) return
    if (effect.scheduler) effect.scheduler()
    else effect.run()
  })
}

// ========== reactive ==========
function reactive(target) {
  return new Proxy(target, {
    get(obj, key, receiver) {
      if (key === '__v_isReactive') return true
      const res = Reflect.get(obj, key, receiver)
      if (typeof key === 'symbol') return res
      track(obj, key)
      return isObject(res) ? reactive(res) : res
    },
    set(obj, key, value, receiver) {
      const hadKey = Object.prototype.hasOwnProperty.call(obj, key)
      const oldValue = obj[key]
      const ok = Reflect.set(obj, key, value, receiver)
      if (!hadKey) trigger(obj, key)
      else if (oldValue !== value) trigger(obj, key)
      return ok
    },
    deleteProperty(obj, key) {
      const hadKey = Object.prototype.hasOwnProperty.call(obj, key)
      const ok = Reflect.deleteProperty(obj, key)
      if (hadKey) trigger(obj, key)
      return ok
    },
  })
}

function isObject(v) {
  return v !== null && typeof v === 'object'
}

// ========== effect ==========
function effect(fn, scheduler) {
  const _effect = new ReactiveEffect(fn, scheduler)
  _effect.run()
  const runner = _effect.run.bind(_effect)
  runner.effect = _effect
  return runner
}

// 异步调度器（模拟 queueJob）
const queue = new Set()
let pending = false
function queueJob(job) {
  queue.add(job)
  if (!pending) {
    pending = true
    Promise.resolve().then(() => {
      pending = false
      queue.forEach((j) => j())
      queue.clear()
    })
  }
}

// ========== ref ==========
class RefImpl {
  constructor(value) {
    this._rawValue = value
    this._value = isObject(value) ? reactive(value) : value
    this.dep = new Set()
    this.__v_isRef = true
  }
  get value() {
    if (activeEffect && shouldTrack) {
      this.dep.add(activeEffect)
      activeEffect.deps.push(this.dep)
    }
    return this._value
  }
  set value(newVal) {
    if (newVal !== this._rawValue) {
      this._rawValue = newVal
      this._value = isObject(newVal) ? reactive(newVal) : newVal
      ;[...this.dep].forEach((e) => e.scheduler ? e.scheduler() : e.run())
    }
  }
}
function ref(value) {
  return new RefImpl(value)
}

// ========== computed ==========
class ComputedRefImpl {
  constructor(getter) {
    this._dirty = true
    this._value = undefined
    this.dep = new Set()
    this.effect = new ReactiveEffect(getter, () => {
      this._dirty = true
      ;[...this.dep].forEach((e) => e.scheduler ? e.scheduler() : e.run())
    })
  }
  get value() {
    if (activeEffect && shouldTrack) {
      this.dep.add(activeEffect)
      activeEffect.deps.push(this.dep)
    }
    if (this._dirty) {
      this._value = this.effect.run()
      this._dirty = false
    }
    return this._value
  }
}
function computed(getter) {
  return new ComputedRefImpl(getter)
}
```

### 使用与验证

```js
const state = reactive({ count: 0 })
const double = computed(() => state.count * 2)

effect(() => {
  console.log('render:', state.count, 'double:', double.value)
})

state.count++   // 输出 render: 1 double: 2
state.count++   // 输出 render: 2 double: 4

const name = ref('vue')
effect(() => console.log('name:', name.value))
name.value = 'vue3'   // 输出 name: vue3
```

---

## 18. 面试速答清单

**Q1：Vue 3 响应式原理一句话？**
A：用 `Proxy` 代理对象，读取时通过 `track` 收集当前 `effect` 到依赖集合，修改时通过 `trigger` 找到并执行相关 `effect`，从而驱动更新。

**Q2：依赖收集的数据结构？**
A：`WeakMap<target, Map<key, Set<effect>>>`。`WeakMap` 保证对象回收时依赖自动释放，`Map` 按属性分组，`Set` 对 effect 去重。

**Q3：reactive 和 ref 区别？**
A：`ref` 包装 `{ value }`，适合任意类型，模板自动解包；`reactive` 基于 Proxy 直接代理对象，适合引用类型，解构会丢失响应。`ref(obj)` 内部 `value` 会用 `reactive` 包装。

**Q4：为什么用 Proxy 不用 defineProperty？**
A：Proxy 能拦截新增/删除属性、数组索引和长度、Map/Set，且惰性递归性能更好；defineProperty 只能拦截已有的 get/set，需要 `Vue.set` 等补丁，初始化时递归遍历开销大。

**Q5：computed 为什么能缓存？**
A：computed 是带 scheduler 的懒执行 effect + `dirty` 标记。依赖未变时 `dirty=false` 直接返回缓存；依赖变时 scheduler 置 `dirty=true` 并通知外部，下次读取才重算。

**Q6：watch 和 watchEffect 区别？**
A：watch 需显式指定依赖源、能拿到新旧值、默认懒执行；watchEffect 立即执行、自动收集回调内所有依赖、拿不到旧值。

**Q7：为什么组件更新是异步的？**
A：渲染 effect 的 scheduler 调用 `queueJob` 把更新推入微任务队列（`Promise.then`），同一 tick 内多次修改被合并去重，按 `uid` 排序后一次性刷新，`nextTick` 就是在这个队列后执行回调。

**Q8：响应式为什么会丢失？如何避免？**
A：解构 reactive、整体替换引用、直接改原始对象、ref 在数组/集合中未解包等。用 `toRefs`、始终通过代理访问、必要时 `shallowRef + triggerRef` 解决。

**Q9：effect 是怎么处理嵌套和分支切换的？**
A：用 `effectStack` 保存/恢复 `activeEffect` 处理嵌套；每次 `run` 前 `cleanupEffect` 清掉旧依赖再重新收集，避免分支切换后残留无效依赖。

**Q10：Vue 3.4+ 的响应式有哪些优化？**
A：`Dep` 类引入 computed 双版本标记（`_sc`/`_nc`）减少 computed 触发；`trackRefValue`/`triggerRefValue` 精细化；采用原位清理、避免不必要的 Set 拷贝等。

---

> 推荐配合本仓库 `day1.md`（响应式 API 概览）、`day5.md`（手写响应式实战）一起复习，形成「概览 → 原理 → 手写」的闭环。


