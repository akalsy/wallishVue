# Vue 2 响应式原理详解

> 基于 Vue 2.7.x（源码位于 `src/core/observer`）。本文从「数据结构 → 数据劫持 → 依赖收集 → 派发更新 → 各模块实现 → 局限与 Vue 3 对比」逐层拆解，既讲原理也给出可运行的简化实现，适合面试深挖与源码阅读。

---

## 目录

- [1. 一句话概括](#1-一句话概括)
- [2. 总体架构与执行流程](#2-总体架构与执行流程)
- [3. 核心数据结构：Observer / Dep / Watcher 三角关系](#3-核心数据结构observer--dep--watcher-三角关系)
- [4. Observer：数据劫持的起点](#4-observer数据劫持的起点)
- [5. defineReactive：getter / setter 的核心](#5-definereactivegetter--setter-的核心)
- [6. Dep：依赖收集的容器](#6-dep依赖收集的容器)
- [7. Watcher：订阅者](#7-watcher订阅者)
- [8. 初始化流程：new Vue 到 observe](#8-初始化流程new-vue-到-observe)
- [9. 挂载流程：\$mount 与渲染 Watcher](#9-挂载流程mount-与渲染-watcher)
- [10. 异步更新队列与 nextTick](#10-异步更新队列与-nexttick)
- [11. 数组的响应式处理](#11-数组的响应式处理)
- [12. \$set / \$delete](#12-set--delete)
- [13. computed 与 watch 的实现](#13-computed-与-watch-的实现)
- [14. 存在的问题与局限](#14-存在的问题与局限)
- [15. Vue 2 与 Vue 3 响应式对比](#15-vue-2-与-vue-3-响应式对比)
- [16. 源码文件对照表](#16-源码文件对照表)
- [17. 完整手写简化版](#17-完整手写简化版)
- [18. 面试速答清单](#18-面试速答清单)

---

## 1. 一句话概括

Vue 2 的响应式系统本质同样是 **「数据劫持 + 依赖收集 + 派发更新」**，但实现手段是 **`Object.defineProperty`** 而非 Proxy：

- 用 **`Object.defineProperty`** 把对象的每个属性改写成 **getter / setter**，完成 **数据劫持**；
- **读（getter）** 时做 **依赖收集**：把「当前正在求值的 Watcher」记录到该属性的 `Dep` 里；
- **写（setter）** 时做 **派发更新**：`Dep` 通知它收集到的所有 `Watcher` 执行 `update`，进而触发重新渲染。

整个系统由三驾马车支撑：**`Observer`（劫持）+ `Dep`（依赖容器）+ `Watcher`（订阅者）**，再配合 **异步更新队列 + nextTick** 做批量更新。

```
读取属性 ──► defineProperty getter ──► dep.depend() ──► Watcher 订阅该 dep
                                                             │
修改属性 ──► defineProperty setter ──► dep.notify() ──► 遍历 subs 执行 watcher.update()
                                                             │
                                                    queueWatcher 入队 ──► nextTick 批量刷新
                                                             │
                                                    重新执行渲染 Watcher 的 getter（重新 render + patch）
```

---

## 2. 总体架构与执行流程

### 2.1 模块构成

Vue 2 响应式相关的核心文件：

| 模块 | 文件（源码） | 职责 |
|------|-------------|------|
| `Observer` | `observer/index.js` | 递归劫持对象/数组，建立响应式 |
| `defineReactive` | `observer/index.js` | 用 `defineProperty` 定义 getter/setter |
| `Dep` | `observer/dep.js` | 依赖容器，维护 `subs` 数组并通知 |
| `Watcher` | `observer/watcher.js` | 订阅者（渲染、computed、watch 共用） |
| `scheduler` | `observer/scheduler.js` | `queueWatcher` / `flushSchedulerQueue` 异步批处理 |
| `nextTick` | `util/next-tick.js` | 基于微任务的回调队列 |
| 数组增强 | `observer/array.js` | 重写 7 个变异方法拦截数组变更 |
| `$set / $delete` | `observer/index.js` | 弥补 `defineProperty` 无法检测增删的缺陷 |

### 2.2 一次完整的更新链路

以组件渲染为例（结合 `core/instance`）：

```text
1. 组件首次渲染
   └─ new Vue() → initState → initData → observe(data)
       └─ new Observer(data) → walk(data) → defineReactive 每个属性
   └─ $mount() → mountComponent() → new Watcher(vm, updateComponent, true)
       └─ watcher.get() → pushTarget(this) → 执行 updateComponent → vm._render()
           └─ render 中读取 data，触发 getter → dep.depend() → watcher.addDep(dep)
               └─ 渲染 Watcher 被记录进每个访问过的属性的 Dep.subs
       └─ popTarget()

2. 数据变更（响应式数据被修改）
   └─ 触发 setter
       └─ dep.notify()
           └─ 遍历 subs，逐个 watcher.update()
               └─ queueWatcher(watcher) 入队（同一 watcher 去重）
                   └─ nextTick(flushSchedulerQueue)：微任务中按 id 排序批量执行
                       └─ watcher.run() → watcher.get() → 重新 render → patch 更新 DOM
```

> 要点：响应式系统本身只负责「收集依赖 + 通知更新」，**真正的 DOM diff 与 patch 是 runtime 在渲染 Watcher 的 getter 回调里完成的**。

---

## 3. 核心数据结构：Observer / Dep / Watcher 三角关系

这是理解整座大厦的地基。三者的关系可以概括为：

```text
            持有                        持有
  Observer ──────► Dep（每个属性一个）◄────── Watcher
     │  ▲            │  subs: Watcher[]        │ ▲
     │  │            │                         │ │
  __ob__            │ notify()                │ │ addDep
     │  │            ▼                         │ │
  defineReactive ──► getter: dep.depend() ───► 记录自己
                    setter: dep.notify() ───► 被通知 update()
```

- **Observer**：一个对象/数组对应一个 Observer 实例，挂在 `__ob__` 上（可用来判断是否已响应式、以及作为 `$set`/数组的依赖容器 `ob.dep`）。
- **Dep**：**每个响应式属性**（而非每个对象）都拥有一个 Dep，内部维护 `subs: Watcher[]`。
- **Watcher**：一个订阅者。依赖收集时，Watcher 会把自己加进它访问过的属性的 Dep 里；同时 Dep 也会被记录到 Watcher 的 `deps` 里，形成**双向存储**，便于后续清理。

### 为什么 Dep 和 Watcher 双向存储？

- `Dep.subs` 存 Watcher：属性变化时能快速找到所有订阅者去通知。
- `Watcher.deps` 存 Dep：Watcher 重新求值时要先**清空旧依赖**再重新收集，避免「分支切换」后仍保留无效依赖（如 `v-if` 切换后旧分支的依赖不清理会导致多余更新）。

```js
// Watcher 每次 get 前保存旧依赖，求值后对比清理
get () {
  pushTarget(this)
  let value
  try {
    value = this.getter.call(this.vm, this.vm) // 重新收集依赖
  } finally {
    popTarget()
    this.cleanupDeps() // 比对新旧 deps，移除已不再依赖的 dep
  }
  return value
}
```

---

## 4. Observer：数据劫持的起点

`Observer` 负责把一个普通对象/数组变成响应式。核心逻辑（简化自源码）：

```js
export class Observer {
  constructor (value) {
    this.value = value
    this.dep = new Dep()   // 关键：对象自身也有一个 dep，用于 $set/$delete 和数组
    this.vmCount = 0
    def(value, '__ob__', this) // 在对象上挂 __ob__，指向自身

    if (Array.isArray(value)) {
      // 数组：增强原型方法 + 递归劫持每个元素
      if (hasProto) {
        protoAugment(value, arrayMethods) // value.__proto__ = arrayMethods
      } else {
        copyAugment(value, arrayMethods, arrayKeys)
      }
      this.observeArray(value)
    } else {
      // 对象：遍历每个 key 调 defineReactive
      this.walk(value)
    }
  }

  walk (obj) {
    const keys = Object.keys(obj)
    for (let i = 0; i < keys.length; i++) {
      defineReactive(obj, keys[i])
    }
  }

  observeArray (items) {
    for (let i = 0; i < items.length; i++) {
      observe(items[i])
    }
  }
}
```

配套的 `observe` 工厂函数：**给值创建（或复用）Observer，是递归劫持的入口**。

```js
export function observe (value, asRootData) {
  if (!isObject(value) || value instanceof VNode) {
    return
  }
  let ob
  if (hasOwn(value, '__ob__') && value.__ob__ instanceof Observer) {
    ob = value.__ob__              // 已劫持过，直接复用，避免重复
  } else if (
    shouldObserve &&
    !isServerRendering() &&
    (Array.isArray(value) || isPlainObject(value)) &&
    Object.isExtensible(value) &&  // 不可扩展对象（如冻结）跳过
    !value._isVue
  ) {
    ob = new Observer(value)
  }
  if (asRootData && ob) {
    ob.vmCount++
  }
  return ob
}
```

**要点**

- `def(value, '__ob__', this)`：给对象挂一个**不可枚举**的 `__ob__`，既标记「已被响应式化」，又能在 `$set`、数组 notify 时拿到 `ob.dep`。
- 对象走 `walk`（逐属性 `defineReactive`），数组走 `observeArray` + 原型增强（见[第 11 节](#11-数组的响应式处理)）。
- 劫持是**深度递归**的：`defineReactive` 内部会对属性值再 `observe` 一次，所以嵌套对象也会被劫持——这也是初始化性能开销的来源。

---

## 5. defineReactive：getter / setter 的核心

`defineReactive` 是整个响应式的心脏：用 `Object.defineProperty` 把属性改写成 getter/setter，并在内部闭包维护一个 `dep`。

```js
export function defineReactive (obj, key, val, customSetter, shallow) {
  const dep = new Dep()               // 每个属性独立一个 dep

  const property = Object.getOwnPropertyDescriptor(obj, key)
  if (property && property.configurable === false) return

  // 若原本就有 getter/setter，先缓存起来
  const getter = property && property.get
  const setter = property && property.set
  if ((!getter || setter) && arguments.length === 2) {
    val = obj[key]
  }

  // 递归：对属性值本身再观察（形成深层响应式）
  let childOb = !shallow && observe(val)

  Object.defineProperty(obj, key, {
    enumerable: true,
    configurable: true,
    get: function reactiveGetter () {
      const value = getter ? getter.call(obj) : val
      if (Dep.target) {               // 有 Watcher 在求值，才收集依赖
        dep.depend()                  // 1. 属性自身的 dep 收集当前 watcher
        if (childOb) {
          childOb.dep.depend()        // 2. 值是对象/数组，让它的 __ob__.dep 也收集（供 $set/数组用）
          if (Array.isArray(value)) {
            dependArray(value)        // 3. 数组元素逐个 depend（深层数组读取也追踪）
          }
        }
      }
      return value
    },
    set: function reactiveSetter (newVal) {
      const value = getter ? getter.call(obj) : val
      // 值没变则直接返回（也算 NaN 的特判）
      if (newVal === value || (newVal !== newVal && value !== value)) {
        return
      }
      if (process.env.NODE_ENV !== 'production' && customSetter) {
        customSetter()
      }
      if (getter && !setter) return
      if (setter) {
        setter.call(obj, newVal)
      } else {
        val = newVal
      }
      childOb = !shallow && observe(newVal) // 新值也要劫持
      dep.notify()                          // 4. 通知所有订阅者更新
    }
  })
}
```

**逐行要点**

1. **`Dep.target` 判断**：只有当前存在正在求值的 Watcher 时才收集，避免无关读取（如控制台里手动读）产生依赖。
2. **`dep.depend()`**：把 `Dep.target`（当前 Watcher）加进本属性的 `dep.subs`。
3. **`childOb.dep.depend()`**：让**对象/数组自身**的 `__ob__.dep` 也收集当前 Watcher。这一句是 `$set`（对象新增属性）和数组变异方法能触发更新的关键。
4. **`dependArray`**：递归让数组每个元素（若为对象）的 dep 也收集当前 watcher，保证深层数组读取被追踪。
5. **setter 的值比对**：`newVal === value` 直接跳过（含 `NaN` 特判），避免相同值触发无谓更新；新值需重新 `observe`。

> 对比 Vue 3：Vue 3 的 `track/trigger` 相当于把这里的 get/set 逻辑抽离成统一函数，而 `defineReactive` 是**一次性递归遍历所有属性**，属性必须**预先存在**才能被劫持——这正是「新增/删除属性无法检测」的根源。

---

## 6. Dep：依赖收集的容器

`Dep` 是观察者模式的「主题（Subject）」，保存所有订阅它的 Watcher，并在数据变化时通知它们。

```js
let uid = 0

export default class Dep {
  constructor () {
    this.id = uid++      // 唯一 id，用于 Watcher 去重和排序
    this.subs = []       // 订阅者数组（Watcher 列表）
  }

  addSub (sub) {
    this.subs.push(sub)
  }

  removeSub (sub) {
    remove(this.subs, sub)
  }

  // 让当前 Watcher 订阅本 dep（双向记录）
  depend () {
    if (Dep.target) {
      Dep.target.addDep(this)
    }
  }

  // 通知所有订阅者
  notify () {
    // 拷贝一份再遍历，防止遍历中被修改
    const subs = this.subs.slice()
    if (process.env.NODE_ENV !== 'production' && !config.async) {
      // 非异步模式下按 id 排序，保证 watcher 执行顺序稳定
      subs.sort((a, b) => a.id - b.id)
    }
    for (let i = 0, l = subs.length; i < l; i++) {
      subs[i].update()
    }
  }
}

// 全局唯一「当前正在求值的 Watcher」
Dep.target = null
const targetStack = []

export function pushTarget (target) {
  targetStack.push(target)
  Dep.target = target
}

export function popTarget () {
  targetStack.pop()
  Dep.target = targetStack[targetStack.length - 1]
}
```

**为什么用 `Dep.target` 全局变量？**

Vue 2 没有像 Vue 3 那样的 `effect` 主动注入机制，而是用**「栈 + 全局当前 Watcher」**实现依赖自动关联：

- `pushTarget(watcher)`：求值前把当前 watcher 压栈并赋给 `Dep.target`；
- 求值过程中每读一个响应式属性，getter 里的 `dep.depend()` 就把 `Dep.target` 收进 `subs`；
- `popTarget()`：求值结束后弹栈，恢复上一层的 `Dep.target`（support 嵌套 Watcher，比如渲染 watcher 里访问 computed）。

---

## 7. Watcher：订阅者

`Watcher` 是「观察者」，把**一段求值逻辑**（渲染函数 / computed getter / watch 表达式）包装起来，在依赖变化时重新执行。

```js
export default class Watcher {
  constructor (vm, expOrFn, cb, options, isRenderWatcher) {
    this.vm = vm
    if (isRenderWatcher) {
      vm._watcher = this
    }
    vm._watchers.push(this)

    if (options) {
      this.deep = !!options.deep
      this.user = !!options.user
      this.lazy = !!options.lazy          // computed 用
      this.sync = !!options.sync
      this.before = options.before
    } else {
      this.deep = this.user = this.lazy = this.sync = false
    }

    this.cb = cb
    this.id = ++uid
    this.active = true
    this.dirty = this.lazy                // computed 的脏标记
    this.deps = []                        // 旧依赖
    this.newDeps = []                     // 新依赖（本次求值收集）
    this.depIds = new Set()
    this.newDepIds = new Set()
    this.expression = expOrFn.toString()

    // getter 决定"求值逻辑"
    if (typeof expOrFn === 'function') {
      this.getter = expOrFn
    } else {
      this.getter = parsePath(expOrFn)    // 'a.b.c' 路径解析
      if (!this.getter) {
        this.getter = noop
      }
    }

    // lazy（computed）先不求值，等到被访问时再求
    this.value = this.lazy ? undefined : this.get()
  }

  // 核心：求值 + 重新收集依赖
  get () {
    pushTarget(this)                      // 把自己设为 Dep.target
    let value
    const vm = this.vm
    try {
      value = this.getter.call(vm, vm)    // 执行渲染函数 / computed getter / watch 取值
    } catch (e) {
      // ... 错误处理
      throw e
    } finally {
      if (this.deep) {
        traverse(value)                   // deep watch：递归读取触发所有子属性的依赖收集
      }
      popTarget()
      this.cleanupDeps()                  // 清理不再需要的旧依赖
    }
    return value
  }

  addDep (dep) {
    const id = dep.id
    if (!this.newDepIds.has(id)) {
      this.newDepIds.add(id)
      this.newDeps.push(dep)
      if (!this.depIds.has(id)) {
        dep.addSub(this)                  // 只有当 watcher 之前没订阅过该 dep 才加入
      }
    }
  }

  cleanupDeps () {
    let i = this.deps.length
    while (i--) {
      const dep = this.deps[i]
      if (!this.newDepIds.has(dep.id)) {
        dep.removeSub(this)               // 移除已失效的依赖（分支切换场景）
      }
    }
    // 交换新旧依赖
    let tmp = this.depIds
    this.depIds = this.newDepIds
    this.newDepIds = tmp
    this.newDepIds.clear()
    tmp = this.deps
    this.deps = this.newDeps
    this.newDeps = tmp
    this.newDeps.length = 0
  }

  // 被 Dep.notify 调用
  update () {
    if (this.lazy) {
      this.dirty = true                   // computed 只标脏，不立即算
    } else if (this.sync) {
      this.run()                          // 同步 watcher 立即执行
    } else {
      queueWatcher(this)                  // 默认：进入异步队列
    }
  }

  run () {
    if (this.active) {
      const value = this.get()            // 重新求值
      if (value !== this.value || isObject(value) || this.deep) {
        const oldValue = this.value
        this.value = value
        if (this.user) {
          // ... user watcher 的错误处理
          this.cb.call(this.vm, value, oldValue)
        } else {
          this.cb.call(this.vm, value, oldValue)
        }
      }
    }
  }

  evaluate () {
    this.value = this.get()
    this.dirty = false                    // computed：求值后清除脏标记
  }

  depend () {
    let i = this.deps.length
    while (i--) {
      this.deps[i].depend()               // computed 把自己依赖的 dep 全部转交给渲染 watcher
    }
  }
}
```

**三种 Watcher 的对比**

| 类型 | 创建位置 | getter | 特点 |
|------|----------|--------|------|
| 渲染 Watcher | `mountComponent` | `updateComponent`（render + patch） | `isRenderWatcher = true`，依赖变化 → 重新渲染 |
| computed Watcher | `initComputed` | 用户 getter | `lazy = true`，只有被访问且 `dirty` 才重新计算 |
| user Watcher（watch） | `initWatch` | `parsePath` 取值 | `user = true`，变化时执行用户回调 |

---

## 8. 初始化流程：new Vue 到 observe

```js
// 1. new Vue() → _init → initState
function initState (vm) {
  // ...
  if (opts.props) initProps(vm, opts.props)
  if (opts.methods) initMethods(vm, opts.methods)
  if (opts.data) {
    initData(vm)
  }
  if (opts.computed) initComputed(vm, opts.computed)
  if (opts.watch && opts.watch !== nativeWatch) {
    initWatch(vm, opts.watch)
  }
}

// 2. initData：代理 data 到 vm 上，并对 data 做 observe
function initData (vm) {
  let data = vm.$options.data
  data = vm._data = typeof data === 'function' ? getData(data, vm) : data || {}

  const keys = Object.keys(data)
  let i = keys.length
  while (i--) {
    const key = keys[i]
    if (!isReserved(key)) {
      proxy(vm, `_data`, key)   // this.msg → this._data.msg
    }
  }

  // 3. 真正建立响应式的入口
  observe(data, true /* asRootData */)
}
```

**为什么 `data` 在组件里必须写成函数？**

- `data` 若是对象，多个组件实例会**共享同一份对象引用**，一个组件改数据会污染其他实例；
- 写成函数返回新对象，保证每个实例的 `data` 都是**独立副本**，各自 `observe` 互不影响。

`proxy(vm, '_data', key)` 的作用是让 `this.xxx` 等价于 `this._data.xxx`，只是一个便捷的 getter/setter（`Object.defineProperty(vm, key, { get: () => vm._data[key] })`），它**本身不是响应式的核心**，真正响应式来自 `_data` 上的 `defineReactive`。

---

## 9. 挂载流程：$mount 与渲染 Watcher

```js
// src/core/instance/lifecycle.js
export function mountComponent (vm, el, hydrating) {
  vm.$el = el
  if (!vm.$options.render) {
    vm.$options.render = createEmptyVNode
  }
  callHook(vm, 'beforeMount')

  let updateComponent = () => {
    // 先 render 生成 vnode，再 _update 做 patch
    vm._update(vm._render(), hydrating)
  }

  // 渲染 Watcher：它的 getter 就是 updateComponent
  new Watcher(vm, updateComponent, noop, {
    before () {
      if (vm._isMounted && !vm._isDestroyed) {
        callHook(vm, 'beforeUpdate')
      }
    }
  }, true /* isRenderWatcher */)

  hydrating = false
  if (vm.$vnode == null) {
    vm._isMounted = true
    callHook(vm, 'mounted')
  }
  return vm
}
```

首次渲染时，`new Watcher` 会对 `updateComponent` **立即求值一次**（因为非 lazy）：

1. `pushTarget(renderWatcher)`；
2. 执行 `vm._render()`：render 函数里读取 `this.msg` 等，触发每个属性的 getter；
3. getter 里 `dep.depend()` → `renderWatcher.addDep(dep)`，**渲染 Watcher 被收集到所有被访问属性的 Dep 中**；
4. `popTarget()`。

此后任何被访问数据变化，都会通过对应 Dep 找到渲染 Watcher 并触发重新渲染。

---

## 10. 异步更新队列与 nextTick

Vue 2 默认**异步批量更新**：同一轮事件循环里多次修改数据，只触发一次渲染。

```js
// src/core/observer/scheduler.js
const queue = []
const has = {}
let waiting = false
let flushing = false
let index = 0

export function queueWatcher (watcher) {
  const id = watcher.id
  if (has[id] == null) {          // 去重：同一 watcher 只入队一次
    has[id] = true
    if (!flushing) {
      queue.push(watcher)         // 按入队顺序
    } else {
      // 正在刷新时新入队，按 id 插入到合适位置
      let i = queue.length - 1
      while (i > index && queue[i].id > watcher.id) {
        i--
      }
      queue.splice(i + 1, 0, watcher)
    }
    if (!waiting) {
      waiting = true
      nextTick(flushSchedulerQueue) // 一次性在下个微任务刷新
    }
  }
}

function flushSchedulerQueue () {
  flushing = true
  let watcher, id
  // 按 watcher.id 升序排序：
  // 1) 父组件 watcher 先于子组件创建，id 更小 → 保证父先于子更新
  // 2) 用户 watcher（watch）先于渲染 watcher
  queue.sort((a, b) => a.id - b.id)

  for (index = 0; index < queue.length; index++) {
    watcher = queue[index]
    id = watcher.id
    has[id] = null               // 清空标记，允许后续再次入队
    watcher.run()                // 真正执行更新
  }

  // 重置
  const updatedQueue = queue.slice()
  waiting = flushing = false
  queue.length = 0
  // ... 调用 updated 钩子
}
```

```js
// src/core/util/next-tick.js（简化）
const callbacks = []
let pending = false

export function nextTick (cb, ctx) {
  let _resolve
  callbacks.push(() => {
    if (cb) {
      try { cb.call(ctx) } catch (e) { /* handle */ }
    } else if (_resolve) {
      _resolve(ctx)
    }
  })
  if (!pending) {
    pending = true
    timerFunc()   // 下次微任务（Promise.then → MutationObserver → setImmediate 降级）
  }
  if (!cb && typeof Promise !== 'undefined') {
    return new Promise(resolve => { _resolve = resolve })
  }
}
```

**关键结论**

- **同一 tick 内多次修改，只渲染一次**：`has[id]` 去重 + `nextTick` 批处理。
- **更新是微任务**：`this.msg = 'x'; console.log(this.$el.textContent)` 仍打印旧值，因为 DOM 还没更新；需要 `this.$nextTick(() => ...)`。
- **为什么 flushSchedulerQueue 要按 id 排序**：保证**父组件先于子组件**更新（父 id 更小），以及用户 watcher 先于渲染 watcher，避免更新顺序导致的重复/错误 patch。

---

## 11. 数组的响应式处理

`Object.defineProperty` **无法拦截数组索引赋值和 `length` 变更**（`arr[0] = x`、`arr.length = 0` 劫持不到），所以 Vue 2 对数组采用**「重写 7 个变异方法 + 深度观察元素」**的方案。

```js
// src/core/observer/array.js
const arrayProto = Array.prototype
export const arrayMethods = Object.create(arrayProto) // 以 Array.prototype 为原型复制一份

const methodsToPatch = [
  'push', 'pop', 'shift', 'unshift', 'splice', 'sort', 'reverse'
]

methodsToPatch.forEach(function (method) {
  const original = arrayProto[method]
  def(arrayMethods, method, function mutator (...args) {
    const result = original.apply(this, args)      // 先执行原生方法
    const ob = this.__ob__
    let inserted
    switch (method) {
      case 'push':
      case 'unshift':
        inserted = args
        break
      case 'splice':
        inserted = args.slice(2)                   // splice 的第三个参数起是新增元素
        break
    }
    if (inserted) ob.observeArray(inserted)        // 新增元素也要响应式化
    ob.dep.notify()                                // 通知依赖该数组的 watcher
    return result
  })
})
```

然后在 `Observer` 里把数组实例的原型替换为 `arrayMethods`：

```js
if (Array.isArray(value)) {
  if (hasProto) {
    protoAugment(value, arrayMethods)   // value.__proto__ = arrayMethods
  } else {
    copyAugment(value, arrayMethods, arrayKeys) // 不支持 __proto__ 时逐个挂到实例上
  }
  this.observeArray(value)              // 递归观察每个元素
}
```

**要点**

- 只有通过**这 7 个变异方法**修改数组才能触发更新；`arr[index] = x` 或 `arr.length = n` **不会**触发。
- 数组的 `dep` 是 `ob.dep`（即数组 `__ob__.dep`），在 `defineReactive` 的 getter 里通过 `childOb.dep.depend()` 被收集。
- `observeArray` 会对每个元素再 `observe`，所以 `[obj1, obj2]` 里的对象也是响应式的；但**直接替换某个索引元素**依然检测不到。
- 想修改索引或长度，用 `$set` / `splice`：
  ```js
  // 错误：不触发
  this.items[0] = newVal
  // 正确
  this.$set(this.items, 0, newVal)
  // 或
  this.items.splice(0, 1, newVal)
  ```

---

## 12. $set / $delete

由于 `defineReactive` 只劫持**初始化时已存在的属性**，后续**新增/删除属性**都无法被检测。Vue 提供 `Vue.set / vm.$set`、`Vue.delete / vm.$delete` 兜底。

```js
// src/core/observer/index.js
export function set (target, key, val) {
  if (process.env.NODE_ENV !== 'production' &&
      (isUndef(target) || isPrimitive(target))) {
    warn(`Cannot set reactive property on undefined, null, or primitive value: ${target}`)
  }

  // 1. 数组：借助被重写的 splice 触发更新
  if (Array.isArray(target) && isValidArrayIndex(key)) {
    target.length = Math.max(target.length, key)
    target.splice(key, 1, val)
    return val
  }

  // 2. key 已存在（且非原型属性）：直接赋值即可，setter 会处理
  if (key in target && !(key in Object.prototype)) {
    target[key] = val
    return val
  }

  const ob = target.__ob__
  if (target._isVue || (ob && ob.vmCount)) {
    process.env.NODE_ENV !== 'production' && warn(
      'Avoid adding reactive properties to a Vue instance or its root $data at runtime...'
    )
    return val
  }

  // 3. 非响应式对象：直接赋值
  if (!ob) {
    target[key] = val
    return val
  }

  // 4. 响应式对象新增属性：手动 defineReactive + 手动 notify
  defineReactive(ob.value, key, val)
  ob.dep.notify()
  return val
}

export function del (target, key) {
  if (Array.isArray(target) && isValidArrayIndex(key)) {
    target.splice(key, 1)
    return
  }
  const ob = target.__ob__
  if (target._isVue || (ob && ob.vmCount)) {
    process.env.NODE_ENV !== 'production' && warn(
      'Avoid deleting properties on a Vue instance or its root $data...'
    )
    return
  }
  if (!hasOwn(target, key)) {
    return
  }
  delete target[key]
  if (!ob) {
    return
  }
  ob.dep.notify() // 手动通知，因为删除操作无法被劫持
}
```

**为什么 `$set` 能生效？**

- 新增属性时，`defineReactive(ob.value, key, val)` 给新属性补上 getter/setter，**并把新属性对应的 dep 与对象的 `ob.dep` 关联**；
- 之所以对象本身要有 `ob.dep`，就是为了在 `$set` 后能 `ob.dep.notify()` 通知到那些「依赖整个对象」的渲染 watcher（比如读过该对象任意属性的 watcher）。
- 删除同理：`delete` 完后手动 `ob.dep.notify()`。

---

## 13. computed 与 watch 的实现

### 13.1 computed：带缓存的 lazy Watcher

```js
// initComputed
function initComputed (vm, computed) {
  const watchers = vm._computedWatchers = Object.create(null)
  for (const key in computed) {
    const userDef = computed[key]
    const getter = typeof userDef === 'function' ? userDef : userDef.get
    // 每个 computed 对应一个 lazy watcher（此时不求值）
    watchers[key] = new Watcher(vm, getter || noop, noop, { lazy: true })
    if (!(key in vm)) {
      defineComputed(vm, key, userDef)
    }
  }
}

// defineComputed：把 computed 定义到 vm 上
function defineComputed (target, key, userDef) {
  sharedPropertyDefinition.get = createComputedGetter(key)
  sharedPropertyDefinition.set = noop
  Object.defineProperty(target, key, sharedPropertyDefinition)
}

function createComputedGetter (key) {
  return function computedGetter () {
    const watcher = this._computedWatchers && this._computedWatchers[key]
    if (watcher) {
      if (watcher.dirty) {      // 只有"脏"了才重新计算（缓存的核心）
        watcher.evaluate()      // get() 求值并把 dirty 置 false
      }
      if (Dep.target) {
        watcher.depend()        // 让当前渲染 watcher 也订阅 computed 内部的依赖
      }
      return watcher.value
    }
  }
}
```

**computed 的缓存原理**

- computed 的 watcher 是 `lazy` 的，且有个 `dirty` 标记；
- 首次访问：`dirty = true` → 调用 `evaluate()`（即 `get()`）计算并缓存 `value`，`dirty = false`；
- 再次访问：`dirty = false`，**直接返回缓存的 `value`**，不重新计算；
- 依赖变化时：`update()` 里因为 `lazy` 只把 `dirty = true`，下次访问才重算。

### 13.2 watch：user Watcher

```js
function initWatch (vm, watch) {
  for (const key in watch) {
    const handler = watch[key]
    if (Array.isArray(handler)) {
      for (let i = 0; i < handler.length; i++) {
        createWatcher(vm, key, handler[i])
      }
    } else {
      createWatcher(vm, key, handler)
    }
  }
}

function createWatcher (vm, expOrFn, handler, options) {
  if (isPlainObject(handler)) {
    options = handler
    handler = handler.handler
  }
  if (typeof handler === 'string') {
    handler = vm[handler]
  }
  return vm.$watch(expOrFn, handler, options)
}

// $watch → new Watcher(vm, expOrFn, cb, { user: true, deep, immediate })
```

**computed 和 watch 的区别**

| 维度 | computed | watch |
|------|----------|-------|
| 是否有缓存 | ✅ 有（dirty 标记） | ❌ 无 |
| 适用场景 | 由响应式数据**派生**的值 | 数据变化时执行**副作用**（异步、开销大） |
| 返回值 | 必须 `return` | 无 |
| 执行时机 | 访问时惰性求值 | 依赖变化后回调 |
| 能否异步 | 不适合（要同步返回值） | 适合 |
| 底层 Watcher | `lazy: true` | `user: true` |

---

## 14. 存在的问题与局限

这些都是 `Object.defineProperty` 方案带来的固有问题，也是 Vue 3 改用 Proxy 的直接动机。

### 14.1 无法检测对象属性的新增/删除

```js
const vm = new Vue({ data: { obj: { a: 1 } } })

vm.obj.b = 2        // ❌ 视图不更新（b 初始化时不存在，没被劫持）
delete vm.obj.a     // ❌ 视图不更新

vm.$set(vm.obj, 'b', 2)  // ✅
vm.$delete(vm.obj, 'a')  // ✅
```

### 14.2 无法检测数组索引赋值与 length 修改

```js
vm.items[0] = 'new'      // ❌ 不触发
vm.items.length = 0      // ❌ 不触发
vm.$set(vm.items, 0, 'new')  // ✅
vm.items.splice(0)       // ✅（走重写的变异方法）
```

### 14.3 初始化时递归遍历，性能开销大

- `observe` → `walk` → `defineReactive` 会**深度递归**给每个属性定义 getter/setter，数据层级越深、属性越多，初始化越慢。
- 大对象/大数组在初始化时会做全量劫持，占用较多内存。
- 这也是为什么大数据且不需要响应式（如纯展示的长列表）建议用 `Object.freeze()` **冻结跳过劫持**：

```js
export default {
  data () {
    return {
      // 冻结后 observe 会因 Object.isExtensible === false 而跳过
      bigList: Object.freeze(hugeArray)
    }
  }
}
```

### 14.4 每个属性都要新建一个 Dep

- 一个属性一个 `Dep` 实例，属性极多时内存占用明显（Vue 3 用全局 `targetMap` + 按需建立，更省）。

### 14.5 只能劫持普通对象/数组

- 无法劫持 `Map`、`Set`、`WeakMap`、`WeakSet` 等集合类型；Vue 2 需借助 `Vue.observable` 或第三方。
- 无法监听对象属性的 `delete`、`in`（`has`）等操作。

---

## 15. Vue 2 与 Vue 3 响应式对比

| 维度 | Vue 2 | Vue 3 |
|------|-------|-------|
| 劫持手段 | `Object.defineProperty` | `Proxy` |
| 劫持粒度 | **属性级**（每个属性改 getter/setter） | **对象级**（代理整个对象） |
| 新增/删除属性 | ❌ 检测不到，需 `$set/$delete` | ✅ 天然支持（`set`/`deleteProperty` trap） |
| 数组索引/length | ❌ 需重写变异方法 | ✅ 天然支持 |
| 集合类型 Map/Set | ❌ 不支持 | ✅ 支持（`collectionHandlers`） |
| 初始化性能 | 递归全量劫持，较慢 | **惰性代理**，访问到才劫持，更快 |
| 内存 | 每属性一个 Dep，较重 | 全局 `targetMap` + 按需，更省 |
| 兼容性 | 支持 IE9+ | 不支持 IE（Proxy 无法 polyfill） |
| 依赖数据结构 | `Dep.subs: Watcher[]` | `targetMap: WeakMap<target, Map<key, Set<effect>>>` |
| 依赖收集函数 | `dep.depend()` / `dep.notify()` | `track()` / `trigger()` |
| 副作用载体 | `Watcher` 类 | `ReactiveEffect` 类 |
| 异步批量更新 | `nextTick` + `queueWatcher` | `scheduler` + `queueJob`（微任务） |

**一句话**：Vue 2 是「**递归 + 属性级 defineProperty + 数组方法重写**」的妥协方案；Vue 3 是「**惰性 + 对象级 Proxy**」的彻底方案，从根本上解决了增删属性、数组索引、集合类型等检测盲区。

---

## 16. 源码文件对照表

| 功能 | Vue 2 源码路径 |
|------|---------------|
| Observer / defineReactive / observe / $set / $delete | `src/core/observer/index.js` |
| Dep（依赖容器） | `src/core/observer/dep.js` |
| Watcher（订阅者） | `src/core/observer/watcher.js` |
| 异步调度（queueWatcher / flushSchedulerQueue） | `src/core/observer/scheduler.js` |
| 数组变异方法重写 | `src/core/observer/array.js` |
| nextTick 实现 | `src/core/util/next-tick.js` |
| initState / initData / initComputed / initWatch | `src/core/instance/state.js` |
| mountComponent / 渲染 Watcher | `src/core/instance/lifecycle.js` |
| proxy（this.xxx → this._data.xxx） | `src/core/instance/state.js` |

---

## 17. 完整手写简化版

下面是一份**可运行**的 Vue 2 响应式核心简化实现（去掉分支判断与边界处理，保留主干），便于面试白板书写。

```js
// ---------- 全局状态 ----------
let uid = 0
const targetStack = []

// ---------- Dep：依赖容器 ----------
class Dep {
  constructor () {
    this.id = uid++
    this.subs = []
  }
  addSub (sub) { this.subs.push(sub) }
  removeSub (sub) {
    const i = this.subs.indexOf(sub)
    if (i > -1) this.subs.splice(i, 1)
  }
  depend () {
    if (Dep.target) Dep.target.addDep(this)
  }
  notify () {
    const subs = this.subs.slice()
    for (let i = 0; i < subs.length; i++) subs[i].update()
  }
}
Dep.target = null
function pushTarget (t) { targetStack.push(t); Dep.target = t }
function popTarget () { targetStack.pop(); Dep.target = targetStack[targetStack.length - 1] }

// ---------- Watcher：订阅者 ----------
class Watcher {
  constructor (vm, expOrFn, cb, options = {}) {
    this.vm = vm
    this.cb = cb
    this.id = ++uid
    this.deps = []
    this.newDeps = []
    this.depIds = new Set()
    this.newDepIds = new Set()
    this.deep = !!options.deep
    this.lazy = !!options.lazy
    this.dirty = this.lazy
    this.getter = typeof expOrFn === 'function' ? expOrFn : () => vm[expOrFn]
    this.value = this.lazy ? undefined : this.get()
  }
  get () {
    pushTarget(this)
    let value
    try {
      value = this.getter.call(this.vm, this.vm)
    } finally {
      popTarget()
      this.cleanupDeps()
    }
    return value
  }
  addDep (dep) {
    if (!this.newDepIds.has(dep.id)) {
      this.newDepIds.add(dep.id)
      this.newDeps.push(dep)
      if (!this.depIds.has(dep.id)) dep.addSub(this)
    }
  }
  cleanupDeps () {
    let i = this.deps.length
    while (i--) {
      const dep = this.deps[i]
      if (!this.newDepIds.has(dep.id)) dep.removeSub(this)
    }
    ;[this.depIds, this.newDepIds] = [this.newDepIds, this.depIds]
    this.newDepIds.clear()
    ;[this.deps, this.newDeps] = [this.newDeps, this.deps]
    this.newDeps.length = 0
  }
  update () {
    if (this.lazy) this.dirty = true
    else queueWatcher(this)
  }
  run () {
    const value = this.get()
    if (value !== this.value) {
      const old = this.value
      this.value = value
      this.cb && this.cb.call(this.vm, value, old)
    }
  }
  evaluate () { this.value = this.get(); this.dirty = false }
  depend () { let i = this.deps.length; while (i--) this.deps[i].depend() }
}

// ---------- 异步队列 ----------
const queue = []
const has = {}
let waiting = false
function queueWatcher (watcher) {
  if (has[watcher.id]) return
  has[watcher.id] = true
  queue.push(watcher)
  if (!waiting) {
    waiting = true
    nextTick(flush)
  }
}
function flush () {
  queue.sort((a, b) => a.id - b.id)
  while (queue.length) {
    const w = queue.shift()
    has[w.id] = null
    w.run()
  }
  waiting = false
}
function nextTick (cb) {
  Promise.resolve().then(cb)
}

// ---------- defineReactive：getter/setter ----------
function defineReactive (obj, key, val) {
  const dep = new Dep()
  let childOb = observe(val)
  Object.defineProperty(obj, key, {
    enumerable: true,
    configurable: true,
    get () {
      if (Dep.target) {
        dep.depend()
        if (childOb) childOb.dep.depend()
      }
      return val
    },
    set (newVal) {
      if (newVal === val) return
      val = newVal
      childOb = observe(newVal)
      dep.notify()
    }
  })
}

// ---------- Observer：递归劫持 ----------
class Observer {
  constructor (value) {
    this.value = value
    this.dep = new Dep()
    Object.defineProperty(value, '__ob__', {
      value: this,
      enumerable: false,
      configurable: true,
      writable: true
    })
    if (Array.isArray(value)) {
      // 简化：替换实例原型为增强数组方法
      Object.setPrototypeOf(value, arrayMethods)
      value.forEach(item => observe(item))
    } else {
      Object.keys(value).forEach(key => defineReactive(value, key, value[key]))
    }
  }
}

function observe (value) {
  if (typeof value !== 'object' || value === null) return
  if (value.__ob__ instanceof Observer) return value.__ob__
  if (Array.isArray(value) || Object.prototype.toString.call(value) === '[object Object]') {
    return new Observer(value)
  }
}

// ---------- 数组变异方法增强 ----------
const arrayProto = Array.prototype
const arrayMethods = Object.create(arrayProto)
;['push', 'pop', 'shift', 'unshift', 'splice', 'sort', 'reverse'].forEach(method => {
  const original = arrayProto[method]
  Object.defineProperty(arrayMethods, method, {
    enumerable: false,
    writable: true,
    configurable: true,
    value: function mutator (...args) {
      const result = original.apply(this, args)
      const ob = this.__ob__
      let inserted
      if (method === 'push' || method === 'unshift') inserted = args
      else if (method === 'splice') inserted = args.slice(2)
      if (inserted) inserted.forEach(item => observe(item))
      ob.dep.notify()
      return result
    }
  })
})

// ---------- 使用示例 ----------
const data = { msg: 'hello', list: [1, 2, 3] }
observe(data) // 手动劫持

// 渲染 Watcher：读取 msg，建立依赖
new Watcher({ data }, function render () {
  // 模拟渲染：读取依赖
  console.log('渲染:', this.data.msg, '| list:', this.data.list.join(','))
}, null)

data.msg = 'world'        // 触发重新渲染（异步）
data.list.push(4)         // 数组变异方法触发重新渲染
```

> 说明：真实源码里的 `Observer` 不是直接 `Object.setPrototypeOf` 覆盖原型，而是让 `arrayMethods` 继承 `Array.prototype` 后把数组原型指向它；这里为了简洁做了等价简化。`Watcher` 的 `vm` 传参也做了简化，核心机制（Dep 收集 / Watcher 订阅 / 异步队列 / 数组增强）与 Vue 2 完全一致。

---

## 18. 面试速答清单

**Q1：Vue 2 响应式的核心是什么？**
A：`Object.defineProperty` 数据劫持 + 依赖收集 + 发布订阅。初始化时用 `Observer` 递归把每个属性改写成 getter/setter；getter 里 `dep.depend()` 收集当前 Watcher，setter 里 `dep.notify()` 通知 Watcher 更新；配合异步队列批量渲染。

**Q2：依赖收集的流程？**
A：`new Watcher` 时 `pushTarget` 把自己设为 `Dep.target` → 执行 render/求值 → 读取响应式属性触发 getter → `dep.depend()` → `Dep.target.addDep(dep)` 把自己加进 `dep.subs`，同时 `dep` 也记录到 Watcher 的 `deps` → `popTarget`。

**Q3：为什么每个属性都需要一个 Dep？**
A：为了实现**精确到属性的依赖追踪**，改哪个属性只通知依赖了该属性的 Watcher，避免牵一发动全身。

**Q4：为什么 Vue 2 检测不到数组索引赋值和对象新增/删除属性？怎么解决？**
A：`Object.defineProperty` 只能劫持**已存在的属性**，对新增/删除无法拦截；数组索引和 length 也不是普通属性赋值能被拦截。解决：对象用 `Vue.set/$set`、`Vue.delete/$delete`；数组用重写的 7 个变异方法或 `$set`/`splice`。

**Q5：Vue 2 数组响应式的原理？**
A：以 `Array.prototype` 为原型创建 `arrayMethods`，重写 `push/pop/shift/unshift/splice/sort/reverse` 7 个方法；调用时先执行原生方法，再对新插入元素 `observe`，最后 `ob.dep.notify()`。数组的 dep 挂在 `arr.__ob__.dep`。

**Q6：什么是异步更新队列？为什么需要 nextTick？**
A：同一 tick 内多次改数据，通过 `queueWatcher` 去重入队，在 `nextTick`（微任务）里一次性 `flushSchedulerQueue`，按 watcher id 排序批量执行，只渲染一次。因为 DOM 更新是异步的，改完数据立即读 DOM 拿到的是旧值，需 `$nextTick` 等 DOM 更新完再操作。

**Q7：computed 的缓存是怎么实现的？**
A：每个 computed 对应一个 `lazy` Watcher，带 `dirty` 标记。首次访问 `dirty=true` 触发 `evaluate()` 计算并缓存，置 `dirty=false`；再次访问直接用缓存值；依赖变化时 `update()` 只把 `dirty=true`，下次访问才重算。

**Q8：computed 和 watch 的区别？**
A：computed 有缓存、用于派生值、必须同步返回；watch 无缓存、用于响应数据变化的副作用（异步/开销大操作），可 `deep`、`immediate`。

**Q9：Vue 2 响应式有哪些缺陷？**
A：①新增/删除对象属性检测不到；②数组索引赋值和 length 修改检测不到；③初始化递归劫持，深层大对象性能差；④每属性一个 Dep，内存占用高；⑤不支持 Map/Set 等集合；⑥不支持 IE9 以下之外的 Proxy 场景（其实 Vue 2 支持 IE9+，Vue 3 才放弃 IE）。

**Q10：Vue 2 与 Vue 3 响应式的本质区别？**
A：Vue 2 用 `Object.defineProperty` 做**属性级**劫持，需递归遍历，有检测盲区；Vue 3 用 `Proxy` 做**对象级**代理，惰性、能拦截增删/数组/集合操作，无需 `$set`，性能更好、能力更全。

---

> 配套阅读：`vue3-reactivity.md`（Vue 3 基于 Proxy 的响应式原理），两篇对照复习可覆盖「响应式原理」类面试题的全部深挖点。
