# JavaScript 与 TypeScript 面试题详解

> 面向中高级前端岗位，覆盖 JavaScript 核心机制、TypeScript 类型系统、手写代码及面试速答。每题给出「核心结论 → 原理解析 → 代码示例 → 易错点/追问」的完整回答，可配合本仓库 `vue3-reactivity.md` 一起复习。

---

## 目录

- [第一部分：JavaScript](#第一部分javascript)
  - [1. 基础数据类型与内存](#1-基础数据类型与内存)
  - [2. 作用域与闭包](#2-作用域与闭包)
  - [3. this 绑定](#3-this-绑定)
  - [4. 原型链与继承](#4-原型链与继承)
  - [5. 异步与事件循环](#5-异步与事件循环)
  - [6. 数组与对象](#6-数组与对象)
  - [7. 模块化](#7-模块化)
- [第二部分：TypeScript](#第二部分typescript)
  - [1. 基础类型与配置](#1-基础类型与配置)
  - [2. 接口、类型别名与类型守卫](#2-接口类型别名与类型守卫)
  - [3. 泛型与高级类型](#3-泛型与高级类型)
  - [4. 装饰器与工程化](#4-装饰器与工程化)
- [第三部分：手写代码题](#第三部分手写代码题)
- [第四部分：面试速答清单](#第四部分面试速答清单)

---

# 第一部分：JavaScript

## 1. 基础数据类型与内存

### Q1. JavaScript 有哪几种数据类型？

**核心结论**：按语言规范，JavaScript 共 **8 种数据类型**，分为 **7 种原始类型（Primitive）** 和 **1 种引用类型（Object）**。

**7 种原始类型**

| 类型 | 说明 |
|------|------|
| `Undefined` | 声明未赋值时的默认值，只有一个值 `undefined` |
| `Null` | 表示"空/无"，只有一个值 `null`，是程序员主动赋予 |
| `Boolean` | `true` / `false` |
| `Number` | 只有一种数字类型，整数和浮点统一为 64 位双精度浮点数（含 `NaN`、`Infinity`） |
| `String` | 字符串，不可变 |
| `Symbol` | ES6 新增，唯一且不可变的标识符 |
| `BigInt` | ES2020 新增，表示任意精度整数 |

**1 种引用类型**：`Object`，其下派生 `Array`、`Function`、`Date`、`RegExp`、`Map`、`Set`、`Error` 等。

**原理解析：栈与堆**

- 原始类型的值直接存放在**栈（Stack）**中，变量保存的就是值本身，赋值时是**值传递**（拷贝一份）。
- 引用类型的**对象实体存放在堆（Heap）**中，变量在栈中保存的是指向堆的**地址引用**，赋值时是**引用传递**（多个变量指向同一对象）。

```js
// 值传递
let a = 1;
let b = a;
b = 2;
console.log(a); // 1（a 不受影响）

// 引用传递
let obj1 = { n: 1 };
let obj2 = obj1;
obj2.n = 2;
console.log(obj1.n); // 2（指向同一堆对象）
```

**原始类型"不可变"的含义**：基本类型的值本身无法被改变，所谓"修改"其实是创建了一个新值重新赋给变量。

```js
let s = 'abc';
s[0] = 'x';
console.log(s); // "abc"（字符串不可变，静默失败）
```

**Symbol 深入**

```js
const a = Symbol('id');
const b = Symbol('id');
console.log(a === b);                     // false —— 每次创建都唯一
console.log(Symbol.for('id') === Symbol.for('id')); // true —— 全局注册表共享
console.log(typeof a);                    // "symbol"
```

**BigInt 深入**

```js
const big = 123456789012345678901234567890n; // 后缀 n
console.log(typeof big);  // "bigint"
console.log(big + 1n);    // 正确
// console.log(big + 1);  // TypeError：BigInt 不能与 Number 混合运算
```

**易错点 / 追问**

- `typeof` 实际能返回 8 种字符串：`"undefined"`、`"object"`、`"boolean"`、`"number"`、`"string"`、`"function"`、`"symbol"`、`"bigint"`。
- `typeof null === "object"` 是历史遗留 Bug（早期用低位标识判断类型，`null` 的机器码全 0 被误判为对象）。
- `Number` 只有一个数字类型，没有 int / float 之分；超过 `Number.MAX_SAFE_INTEGER`（2^53-1）的整数会丢精度，这正是 `BigInt` 的用武之地（雪花 ID、大额时间戳）。
- 面试常追问："为什么说 JavaScript 是弱类型、动态类型语言？" —— 弱类型指允许隐式类型转换，动态指类型在运行时确定、变量类型可变。

---

### Q2. null 与 undefined 的区别？

**核心结论**：二者都表示"无值"，但语义、来源、类型和行为不同。`undefined` 是"系统默认的缺失"，`null` 是"人为声明的空"。

| 维度 | `undefined` | `null` |
|------|-------------|--------|
| 含义 | 声明未赋值、函数无返回值、访问不存在的属性、调用无参函数 | 表示"空对象指针"，通常由开发者主动赋值，表示"这里应该有值但现在为空" |
| `typeof` | `"undefined"` | `"object"`（历史 Bug，null 并非对象） |
| 转数字 `Number()` | `NaN` | `0` |
| 转布尔 `Boolean()` | `false` | `false` |
| 默认值 | 变量/参数/返回值的默认值 | 无默认值，需手动赋值 |

**代码示例**

```js
let u;                 // undefined（声明未赋值）
function f() {}        // f() 返回 undefined
const o = {}; o.x;     // undefined（属性不存在）

let n = null;          // 人为赋空

console.log(Number(undefined)); // NaN
console.log(Number(null));      // 0

console.log(null == undefined);  // true（== 认为二者等价）
console.log(null === undefined); // false（类型不同）
```

**易错点 / 追问**

- `JSON.stringify({ a: undefined, b: null })` → `'{"b":null}'`，**undefined 属性会被直接丢弃**，null 保留。这一差异在接口传参时非常关键。
- 函数传参默认值 `function f(a = 1)` 只在实参为 `undefined` 时生效，传 `null` 不会触发默认值。
- 可选链 `obj?.a` 在 `obj` 为 `null` 或 `undefined` 时都会短路。
- 判断方式：`x === undefined`（注意 `undefined` 可能被改写，安全起见可用 `typeof x === 'undefined'`；或用 `x == null` 同时判断两者）。

---

### Q3. `==` 与 `===` 的区别？

**核心结论**：`===`（严格相等 Strit Equality）要求**类型和值都相同**；`==`（抽象相等 Abstract Equality）会先做**隐式类型转换**再比较。

**`==` 的转换规则（简化）**

1. 若类型相同，直接比较值（等价于 `===`）。
2. `null == undefined` → `true`，且 `null`/`undefined` 不与任何其他值相等。
3. `Number` 与 `String` 比较：字符串转数字。
4. `Boolean` 与其他类型比较：布尔先转数字（`true`→1，`false`→0）。
5. 对象与原始值比较：对象通过 `ToPrimitive`（先 `valueOf` 后 `toString`）转成原始值再比较。

**代码示例（经典易错题）**

```js
console.log(1 == '1');        // true（字符串转数字）
console.log(0 == false);      // true（false 转 1? 否：false→0）
console.log(0 == '');         // true（'' 转 0）
console.log(null == 0);       // false（null 只与 undefined 相等）
console.log(undefined == 0);  // false
console.log([] == false);     // true（[]→''→0，false→0）
console.log([] == ![]);       // true（![]→false→0，[]→0）
console.log({} == '[object Object]'); // true
console.log(NaN == NaN);      // false
console.log(Object.is(NaN, NaN)); // true
```

**`==` 与 `NaN`、`+0/-0`**

- `NaN` 与自身不相等，判断用 `Number.isNaN(x)` 或 `Object.is(x, NaN)`。
- `0 === -0` 为 `true`，但 `Object.is(0, -0)` 为 `false`。

**易错点 / 追问**

- 日常开发**始终用 `===`**，唯一推荐用 `==` 的场景是 `x == null`（同时判断 null 和 undefined）。
- 面试追问"`Object.is` 与 `===` 区别"：区别仅在于 `NaN` 和 `±0` 两处 —— `Object.is(NaN, NaN)` 为 `true`，`Object.is(0, -0)` 为 `false`。

---

### Q4. `typeof` 与 `instanceof` 的局限性？

**核心结论**：`typeof` 适合判断**原始类型**但对 `null`、数组、日期等无能为力；`instanceof` 适合判断**引用类型的构造函数**，但依赖原型链、跨 Realm（iframe）失效、不可用于原始类型。

**`typeof` 的局限**

```js
typeof null;        // "object"  （Bug）
typeof [];          // "object"  （无法区分数组）
typeof new Date();  // "object"
typeof /abc/;       // "object"
typeof function(){};// "function"（唯一能识别函数）
typeof NaN;         // "number"
```

**`instanceof` 的局限**

```js
[] instanceof Array;        // true
[] instanceof Object;       // true（原型链上也有 Object）
null instanceof Object;     // false

// 跨 Realm 失效：iframe 里的数组，其构造函数与主窗口不同
const iframeArr = iframeWindow.Array.prototype.slice.call(...);
iframeArr instanceof Array; // false

// 可被 Symbol.hasInstance 改写
class Evil { static [Symbol.hasInstance]() { return true; } }
1 instanceof Evil;          // true（任意值都"是"Evil 实例）
```

**更可靠的判断方案**

| 目标 | 推荐方式 |
|------|----------|
| 基本类型 | `typeof x === 'string'` |
| 是否为数组 | `Array.isArray(x)`（跨 Realm 安全） |
| 是否为 null | `x === null` |
| 精确内置类型 | `Object.prototype.toString.call(x)` → `[object Array]`、`[object Date]`、`[object RegExp]`、`[object Null]` 等 |
| 是否普通对象 | `Object.prototype.toString.call(x) === '[object Object]'` |
| 是否为 Promise | `x instanceof Promise`（同 Realm）或判断 `typeof x.then === 'function'` |

**易错点 / 追问**

- `typeof` 只对**函数**返回 `"function"`，这是它唯一能识别引用类型的特例（本质是 `[[Call]]` 内部方法）。
- `Object.prototype.toString` 利用对象的 `Symbol.toStringTag` 属性，是目前最通用的类型判断基石。

---

### Q5. 如何判断一个变量是数组？

**核心结论**：**首选 `Array.isArray()`**，这是 ECMAScript 官方提供、跨 Realm 安全的判断方式。

**四种常见方式**

```js
const arr = [1, 2, 3];

// 1. 最推荐：Array.isArray
Array.isArray(arr); // true

// 2. instanceof（跨 iframe 失效）
arr instanceof Array; // true

// 3. Object.prototype.toString（通用、可靠）
Object.prototype.toString.call(arr) === '[object Array]'; // true

// 4. 鸭子类型（不严谨，易误判）
typeof arr === 'object' && Array.isArray(arr.length) === false && typeof arr.length === 'number'; // 不推荐
```

**为什么推荐 `Array.isArray`**

- 它是 ES5 规范专门为此设计的方法，内部直接检查对象的内部标记 `[[Class]]` / `isArray`，不受原型链篡改和跨 Realm 影响。

**易错点 / 追问**

- `arr instanceof Array` 在 `iframe` 场景下会返回 `false`，因为 `iframe` 有独立的全局执行环境，其 `Array` 构造函数与主窗口不是同一个引用。
- `Array.isArray` 兼容性：ES5+，需 IE9+；极老环境可用 `Object.prototype.toString` 兜底。

---

### Q6. 深拷贝与浅拷贝？`JSON.parse(JSON.stringify())` 的缺陷？

**核心结论**

- **浅拷贝**：只复制第一层，嵌套对象仍**共享引用**（`Object.assign`、展开运算符 `{...obj}`、`arr.slice()`、`arr.concat()`）。
- **深拷贝**：递归复制所有嵌套层级，得到**完全独立**的副本。

**浅拷贝示例**

```js
const origin = { a: 1, nested: { b: 2 } };

const shallow1 = { ...origin };
const shallow2 = Object.assign({}, origin);

shallow1.nested.b = 999;
console.log(origin.nested.b); // 999 —— 嵌套对象被共享
```

**`JSON.parse(JSON.stringify())` 的 6 大缺陷**

```js
const obj = {
  fn: function () {},          // 1. 函数丢失
  u: undefined,                // 2. undefined 丢失
  sym: Symbol('s'),            // 3. Symbol 丢失
  date: new Date(),            // 4. Date 变字符串，失去方法
  reg: /abc/g,                 // 5. RegExp 变空对象 {}
  map: new Map([['k', 'v']]),  // 6. Map/Set 变空对象 {}
  nan: NaN,                    // 7. NaN/Infinity 变 null
  inf: Infinity,
};
obj.self = obj;                // 8. 循环引用会直接抛错

// JSON.parse(JSON.stringify(obj)); // 抛 TypeError: Converting circular structure
```

各点结果：`fn`/`u`/`sym` 属性消失，`date` → `"2026-..."` 字符串，`reg`/`map` → `{}`，`nan`/`inf` → `null`，循环引用抛错。

**正确的深拷贝方案**

| 方案 | 适用场景 | 说明 |
|------|----------|------|
| 手写递归 + `WeakMap` | 学习/面试，需处理循环引用 | 见第三部分手写题 |
| `structuredClone(obj)` | 现代浏览器、Node 17+ | 原生 API，支持 Date/Map/Set/循环引用，但不支持函数、原型 |
| `lodash.clonedeep` | 生产环境通用 | 成熟稳定，处理各种边界 |
| `immer` 的 `produce` | 不可变状态管理 | 按需拷贝（结构共享） |

```js
// structuredClone 示例
const copy = structuredClone(origin);
copy.nested.b = 888;
console.log(origin.nested.b); // 2（独立）
```

**易错点 / 追问**

- 展开运算符是浅拷贝：`{...obj}` 只拷第一层，`[...arr]` 同理。
- `Object.assign(target, ...sources)` 返回的是 `target`，且会触发 setter、只拷贝可枚举自有属性。
- 深拷贝不复制原型链上的属性；`class` 实例深拷贝后会丢失原型，变成普通对象。

## 2. 作用域与闭包

### Q7. 作用域链与变量提升？

**核心结论**：JavaScript 采用**词法作用域（静态作用域）**，函数的作用域在**定义时**就已确定（而非调用时）。查找变量时从当前作用域沿作用域链逐级向外查找，直到全局作用域。**变量提升**指 `var` 声明和 `function` 声明会被"提升"到作用域顶部，但只有声明被提升，赋值不会。

**作用域链**

```js
let global = 'g';
function outer() {
  let outerVar = 'o';
  function inner() {
    // 查找顺序：inner → outer → global
    console.log(global, outerVar);
  }
  return inner;
}
const fn = outer();
fn(); // "g" "o" —— 即使 outer 已执行完，inner 仍能访问其作用域（闭包 + 作用域链）
```

**变量提升**

```js
console.log(a); // undefined
var a = 1;

console.log(foo); // [Function: foo]（函数声明整体提升）
function foo() {}

// let/const 存在暂时性死区 TDZ
console.log(b); // ReferenceError: Cannot access 'b' before initialization
let b = 2;
```

**函数声明 vs 函数表达式提升差异**

```js
bar(); // 正常执行（函数声明整体提升）
function bar() {}

baz(); // TypeError: baz is not a function（表达式只提升变量，此时为 undefined）
var baz = function () {};
```

**易错点 / 追问**

- `var` 提升后初始化为 `undefined`；`let`/`const` 提升但**未初始化**，处于 TDZ，访问即报错。
- 提升是"编译阶段"的行为：在当前执行上下文创建时就完成了声明收集。
- 函数声明优先级高于 `var`；同名时函数声明会覆盖 `var`（但后续赋值又会覆盖函数）。
- 块级作用域 `{}` 内 `var` 会泄漏到外层函数作用域，`let`/`const` 不会。

---

### Q8. 闭包是什么？常见内存泄漏场景？

**核心结论**：闭包是**函数与其词法作用域的组合**——函数能够记住并访问其定义时所在的词法作用域，即使该函数在其定义作用域之外被调用。

**本质**：当内部函数被返回到外部引用时，其所在的执行上下文（词法环境）不会被销毁，从而形成闭包。

```js
function makeCounter() {
  let count = 0;           // 被内部函数引用，形成闭包
  return function () {
    return ++count;
  };
}
const counter = makeCounter();
console.log(counter()); // 1
console.log(counter()); // 2 —— count 状态被保留
```

**闭包的典型应用**

| 场景 | 说明 |
|------|------|
| 私有变量 | 用闭包封装数据，只暴露访问接口（模块模式） |
| 函数柯里化 / 偏应用 | 记住上一次的参数 |
| 防抖 / 节流 | 内部保存 `timer`、`last` 状态 |
| 循环中捕获变量 | `for (let i…)` 每次迭代独立作用域 |
| 单例 / 缓存 | 用闭包保存私有缓存 |

**内存泄漏场景**

1. **闭包长期持有大对象引用**：事件回调、定时器中引用了外部大对象，回调未移除导致对象无法回收。
2. **未清理的定时器 / 事件监听**：`setInterval` 引用闭包变量，页面卸载时未 `clearInterval`。
3. **DOM 与闭包互相引用**：闭包引用 DOM，DOM 又挂载了闭包事件，形成循环（现代 GC 已能处理大部分，但旧 IE 需要手动解绑）。
4. **Vue/React 中未清理的副作用**：`watch`/`useEffect` 订阅未取消。

```js
// 内存泄漏示例
function leak() {
  const bigData = new Array(1e6).fill('x');
  window.addEventListener('resize', () => {
    console.log(bigData.length); // 闭包一直持有 bigData，无法释放
  });
}
```

**如何释放闭包**

- 将闭包引用置为 `null`；清除定时器、移除监听、取消订阅；避免在闭包中长期引用大对象。

**易错点 / 追问**

- 闭包不是"内存泄漏"的同义词，它只是**持有作用域**的能力，是否泄漏取决于是否被意外长期引用。
- 经典题：`for (var i = 0; i < 3; i++) setTimeout(() => console.log(i))` 输出 `3 3 3`；改用 `let` 或 IIFE 捕获则输出 `0 1 2`。

---

### Q9. IIFE（立即执行函数）的作用？

**核心结论**：IIFE（Immediately Invoked Function Expression）是**定义后立即调用**的函数表达式，主要用来创建独立的函数作用域，避免变量污染全局。

```js
(function () {
  var tmp = 'private';
  console.log(tmp);
})();
// console.log(tmp); // ReferenceError：tmp 被隔离在函数作用域内

// 现代写法（箭头函数）
(() => {
  /* ... */
})();
```

**三大作用**

1. **作用域隔离**：在 ES6 块级作用域、模块化出现前，用函数作用域模拟"私有作用域"，避免变量挂在 `window` 上。
2. **避免全局污染**：大量库（jQuery、早期工具库）用 IIFE 包裹自身，只暴露一个全局变量。
3. **捕获循环变量（旧版 var 陷阱）**：

```js
// 不生效：全部输出 3
for (var i = 0; i < 3; i++) {
  setTimeout(() => console.log(i));
}

// 用 IIFE 捕获：
for (var i = 0; i < 3; i++) {
  (function (j) {
    setTimeout(() => console.log(j)); // 输出 0 1 2
  })(i);
}
```

**易错点 / 追问**

- IIFE 前面的 `;` 很重要：若上一行无分号，`(function(){})()` 可能被解析成上一行的延续而报错。
- 现代更推荐用 `{ }` 块级作用域 + `let/const` 或 ES Module，IIFE 主要用于立即执行一次的场景（如顶层 await 的模拟、库封装）。
- 派生用法：**UMD 模式**常用 IIFE 实现同时兼容 CommonJS / AMD / 全局变量。

---

### Q10. `let`/`const` 与 `var` 的区别？

**核心结论**：`var` 是函数作用域、有提升、可重复声明；`let`/`const` 是块级作用域、有 TDZ、不可重复声明；`const` 还要求**声明即初始化**且**不能重新赋引用**。

| 特性 | `var` | `let` | `const` |
|------|-------|-------|---------|
| 作用域 | 函数作用域 | 块级作用域 `{}` | 块级作用域 `{}` |
| 变量提升 | 有，初始化为 `undefined` | 有，但处于 TDZ | 有，但处于 TDZ |
| 重复声明 | 允许 | 不允许（SyntaxError） | 不允许 |
| 必须初始化 | 否 | 否 | **是** |
| 挂载到全局对象 | 是（浏览器 `window`） | 否 | 否 |
| 可重新赋值 | 是 | 是 | **否**（对象内部属性仍可改） |

**代码示例**

```js
if (true) {
  var v = 1;
  let l = 2;
  const c = 3;
}
console.log(v); // 1（泄漏到外部）
// console.log(l); // ReferenceError
// console.log(c); // ReferenceError

const obj = { a: 1 };
obj.a = 2;     // 合法：修改对象属性
// obj = {};   // TypeError：不能重新赋值引用
```

**经典 for 循环题**

```js
for (let i = 0; i < 3; i++) {
  setTimeout(() => console.log(i)); // 0 1 2（每次迭代生成新绑定）
}
for (var j = 0; j < 3; j++) {
  setTimeout(() => console.log(j)); // 3 3 3（共享同一个 j）
}
```

**易错点 / 追问**

- `const` 对象不可变的是**绑定（引用）**，不是对象内容；要冻结内容需 `Object.freeze`。
- `let`/`const` 的 TDZ 让"先用后声明"直接报错，比 `var` 的 `undefined` 更安全。
- 顶层 `var` 会成为 `window` 属性，`let`/`const` 不会（它们存在于脚本顶层的词法环境中）。
- `for...in`/`for...of` 中 `const` 也可用，因为每次迭代都是新的绑定。

---

## 3. this 绑定

### Q11. `this` 的绑定规则？

**核心结论**：`this` 的指向在**函数被调用时**确定（不是定义时，箭头函数除外），遵循四条绑定规则，优先级为：**new 绑定 > 显式绑定 > 隐式绑定 > 默认绑定**。

**四条规则**

1. **默认绑定**：独立函数调用，`this` 指向全局对象（浏览器 `window`，Node 中为 `global`/`module.exports`）；**严格模式**下为 `undefined`。
2. **隐式绑定**：作为对象方法调用 `obj.fn()`，`this` 指向调用它的对象 `obj`。
3. **显式绑定**：`fn.call(obj)`、`fn.apply(obj)`、`fn.bind(obj)` 手动指定。
4. **new 绑定**：`new Fn()` 时，`this` 指向新建的实例。

```js
function whoAmI() { console.log(this.name); }
const obj = { name: 'obj', fn: whoAmI };

whoAmI();              // 默认绑定：this = window，输出 undefined（严格模式报错）
obj.fn();              // 隐式绑定：this = obj，输出 "obj"
whoAmI.call({ name: 'call' }); // 显式绑定：输出 "call"
new whoAmI();          // new 绑定：this = 新实例

// 隐式绑定丢失
const fn2 = obj.fn;
fn2();                 // 默认绑定：this = window，隐式绑定丢失
```

**优先级示意**

```js
function Fn() { this.name = 'new'; }
Fn.prototype.name = 'proto';

const bound = Fn.bind({ name: 'bind' });
new bound(); // 优先级：new > bind，this 指向新实例（name = 'new'）
```

**易错点 / 追问**

- 隐式绑定**容易丢失**：把方法赋值给变量、作为回调传递（`setTimeout(obj.fn)`）时，`this` 会变回默认绑定。
- 严格模式下无法进行默认绑定（`this` 为 `undefined` 而非 `window`）。
- 箭头函数不适用上述规则，见 Q12。

---

### Q12. 箭头函数中的 `this`？

**核心结论**：箭头函数**没有自己的 `this`**（也没有 `arguments`、`super`、`new.target`），它的 `this` 继承自**定义时所在外层词法作用域**的 `this`，一旦确定就**无法通过 `call/apply/bind` 改变**。

```js
const obj = {
  name: 'vue',
  fn: function () {
    setTimeout(() => {
      console.log(this.name); // "vue"：箭头函数继承 fn 的 this，即 obj
    }, 100);
  },
  fn2: () => {
    // 箭头函数的 this 是定义时外层的 this（模块/全局），不是 obj
  },
};
obj.fn();
```

**对比普通函数**

```js
const obj = {
  name: 'vue',
  fnNormal: function () { console.log(this.name); }, // this = obj
  fnArrow: () => { console.log(this.name); },         // this = 外层（window/undefined）
};
obj.fnNormal(); // "vue"
obj.fnArrow();  // undefined（this 不是 obj）

const bound = obj.fnArrow.bind({ name: 'x' });
bound();        // undefined —— bind 无法改变箭头函数的 this
```

**易错点 / 追问**

- 箭头函数**不能作为构造函数**（`new (() => {})` 抛错），因为它没有 `[[Construct]]`。
- 适合场景：需要保留外层 `this` 的回调（`map`、`setTimeout`、事件处理器、Vue 组合式函数）。
- 不适合场景：对象方法、需要动态 `this` 的场景、需要 `arguments` 的场景。
- 箭头函数也没有自己的 `arguments`，需要用 rest 参数 `(...args)` 代替。

---

### Q13. `call`、`apply`、`bind` 的区别？手写 `bind`？

**核心结论**：三者都用于**显式改变函数执行时的 `this`**。`call`/`apply` **立即执行**，区别仅在参数形式；`bind` **返回新函数**、不立即执行。

| 方法 | 是否立即执行 | 传参方式 | 返回值 |
|------|--------------|----------|--------|
| `fn.call(thisArg, a, b)` | 是 | 逐个 | 函数返回值 |
| `fn.apply(thisArg, [a, b])` | 是 | 数组 | 函数返回值 |
| `fn.bind(thisArg, a)` | 否 | 逐个（可预绑定） | 新函数 |

**代码示例**

```js
function greet(greeting, punctuation) {
  return greeting + ', ' + this.name + punctuation;
}
const person = { name: 'Tom' };

greet.call(person, 'Hi', '!');       // "Hi, Tom!"
greet.apply(person, ['Hi', '!']);    // "Hi, Tom!"
const bound = greet.bind(person, 'Hi'); // 返回新函数
bound('?');                          // "Hi, Tom?"
```

**手写 `bind`（需支持 new 和预绑定参数）**

```js
Function.prototype.myBind = function (context, ...boundArgs) {
  const fn = this;
  function BoundFn(...callArgs) {
    // 若通过 new 调用，this 应是新实例而非 context
    const isNew = this instanceof BoundFn;
    return fn.apply(isNew ? this : context, [...boundArgs, ...callArgs]);
  }
  // 保留原型链，使 new bound() 能继承原函数原型
  BoundFn.prototype = Object.create(fn.prototype);
  return BoundFn;
};
```

**易错点 / 追问**

- `bind` 返回的函数**仍可被 new**，此时 `this` 指向新实例（绑定被忽略）——这是手写 bind 的核心考点。
- `call`/`apply` 在非严格模式下，若 `thisArg` 为 `null`/`undefined`，会指向全局对象；严格模式下保持原样。
- `bind` 多次调用时，**只有第一次绑定的 `this` 生效**（后续 bind 无法覆盖）。
- 手写 `call`/`apply` 见第三部分。

---

## 4. 原型链与继承

### Q14. 原型与原型链？

**核心结论**：每个**函数**都有 `prototype` 属性指向其原型对象；每个**对象**都有内部属性 `[[Prototype]]`（可通过 `Object.getPrototypeOf` / `__proto__` 访问）指向其原型。访问属性时若自身没有，就沿原型链向上查找，直到 `null`。

```js
function Person(name) { this.name = name; }
Person.prototype.sayHi = function () { console.log('Hi, ' + this.name); };

const p = new Person('Tom');
p.sayHi();                          // 自身没有 sayHi，沿原型链在 Person.prototype 上找到

console.log(p.__proto__ === Person.prototype);           // true
console.log(Person.prototype.__proto__ === Object.prototype); // true
console.log(Object.prototype.__proto__);                 // null（原型链终点）
```

**原型链结构图（文字）**

```
p ──[[Prototype]]──► Person.prototype ──► Object.prototype ──► null
```

**易错点 / 追问**

- `prototype` 是**函数**才有的属性；`__proto__`/`[[Prototype]]` 是**对象**都有的。
- `Function.prototype` 本身是函数，它的 `__proto__` 指向 `Object.prototype`；而 `Object.__proto__ === Function.prototype`。
- 查找属性："掩码"机制——自身有则用自身的，即使原型上有同名属性。
- `in` 操作符检查**包括原型链**；`hasOwnProperty` 只检查自身。

---

### Q15. `__proto__` 与 `prototype` 的区别？

**核心结论**：

- `prototype`：**函数独有**，是构造函数的"原型对象"，实例通过它来继承属性和方法。
- `__proto__`（标准写法 `Object.getPrototypeOf(obj)`）：**对象独有**，指向该对象的原型，本质上就是实例指向其构造函数 `prototype` 的引用。

```js
function Foo() {}
const f = new Foo();

console.log(Foo.prototype);        // 原型对象（函数才有）
console.log(f.__proto__);          // 指向 Foo.prototype（对象通过它找原型）
console.log(f.__proto__ === Foo.prototype); // true

// __proto__ 是访问器（getter/setter），推荐用标准 API
Object.getPrototypeOf(f);          // 等价于 f.__proto__
Object.setPrototypeOf(f, other);   // 等价于 f.__proto__ = other
```

**易错点 / 追问**

- `__proto__` 是历史遗留、性能较差（破坏隐藏类），**生产建议用 `Object.getPrototypeOf` / `Object.setPrototypeOf`**。
- `Object.create(proto)` 可以指定新对象的原型，是更语义化的创建方式。
- 一句话记忆：`prototype` 是"函数给实例用的模板"，`__proto__` 是"实例指向模板的指针"。

---

### Q16. ES6 类继承与原型继承的关系？

**核心结论**：`class` 是**原型继承的语法糖**，底层仍基于原型链实现。`extends` 让子类的 `prototype` 原型指向父类 `prototype`，同时子类构造函数的 `[[Prototype]]` 指向父类构造函数（实现静态属性继承）；`super()` 调用父类构造函数。

```js
class Animal {
  constructor(name) { this.name = name; }
  speak() { console.log(this.name + ' makes a sound'); }
  static create() { return new this(); }
}
class Dog extends Animal {
  constructor(name) { super(name); }   // 调用父类构造函数
  speak() { super.speak(); console.log(this.name + ' barks'); }
}

const d = new Dog('Rex');
d.speak();
console.log(Object.getPrototypeOf(Dog) === Animal);              // true（静态继承）
console.log(Object.getPrototypeOf(Dog.prototype) === Animal.prototype); // true（实例继承）
```

**本质对应关系（class vs 原型）**

| class 语法 | 原型等价实现 |
|-----------|-------------|
| `class Child extends Parent` | `child.prototype.__proto__ = parent.prototype` |
| `super()` | `parent.call(this, ...)` |
| `super.method()` | `parent.prototype.method.call(this)` |
| `static foo(){}` | `Parent.foo = function(){}` |

**易错点 / 追问**

- `class` 必须用 `new` 调用，否则报错；原型函数可以普通调用。
- `class` 内部默认严格模式；方法定义在 `prototype` 上且不可枚举。
- `class` 不存在变量提升（必须先声明后使用）。
- `super` 必须在 `this` 访问之前调用（子类构造函数中）。

---

## 5. 异步与事件循环

### Q17. JavaScript 事件循环（Event Loop）机制？

**核心结论**：JavaScript 是**单线程**语言，通过**事件循环**协调同步代码、异步回调、渲染。执行流程：同步代码 → 清空所有微任务 → 取一个宏任务执行 → 再清空微任务 → 循环往复（浏览器在合适的时机穿插渲染）。

**核心概念**

- **调用栈（Call Stack）**：同步代码执行的地方。
- **任务队列**：宏任务队列（Task Queue）与微任务队列（Microtask Queue）。
- **事件循环**：每次循环：先执行一个宏任务 → 清空微任务队列 → 浏览器可能需要渲染 → 下一个宏任务。

**执行流程**

1. 同步代码依次入栈执行。
2. 遇到异步 API（`setTimeout`、`Promise.then` 等），交由宿主（浏览器/Node）在合适时机把回调推入对应队列。
3. 当前宏任务（整段同步代码）执行完、栈空后，**先执行所有微任务**（期间新产生的微任务也一并执行）。
4. 微任务清空后，浏览器可进行**渲染**（`requestAnimationFrame`、样式、布局、绘制）。
5. 然后取**下一个宏任务**，重复以上过程。

**代码示例**

```js
console.log('1');
setTimeout(() => console.log('2'), 0);        // 宏任务
Promise.resolve().then(() => console.log('3')); // 微任务
queueMicrotask(() => console.log('4'));        // 微任务
console.log('5');

// 输出：1 5 3 4 2
```

**易错点 / 追问**

- 微任务在同一轮事件循环中**全部清空**；宏任务每轮只执行一个。
- `setTimeout(fn, 0)` 并非真正的 0ms，浏览器有最小延迟（通常 4ms），且受主线程阻塞影响。
- `requestAnimationFrame` 回调在渲染前执行，属于特殊的"渲染帧"任务，不归属于普通宏/微任务队列。

---

### Q18. 宏任务与微任务分别有哪些？

**核心结论**：宏任务是事件循环的主要单元，微任务在当前宏任务结束后、渲染之前**全部执行完**。

**宏任务（MacroTask / Task）**

- `setTimeout`、`setInterval`
- `setImmediate`（Node）
- I/O 回调（网络请求、文件读取等）
- UI 渲染事件（点击、滚动等用户交互回调）
- `MessageChannel`/`postMessage`
- 整体 script 脚本执行本身

**微任务（MicroTask）**

- `Promise.then` / `.catch` / `.finally` 的回调
- `MutationObserver`
- `queueMicrotask`
- `async/await` 中 `await` 之后的代码（本质是 Promise 的 then）
- `process.nextTick`（Node 特有，**优先级高于 Promise**）

```js
// async/await 也是微任务
async function f() {
  console.log('a');
  await null;
  console.log('b');
}
console.log('start');
f();
console.log('end');
// 输出：start a end b
```

**Node 与浏览器的差异**

- Node 中 `process.nextTick` 队列优先于 Promise 微任务队列（先 nextTick，再 Promise）。
- Node 事件循环有多个阶段（timers、poll、check 等），`setImmediate` 在 check 阶段执行；浏览器没有这些阶段。
- `setTimeout(fn, 0)` 与 `setImmediate` 在 Node 主模块下的执行顺序不确定，取决于事件循环进入时机。

**易错点 / 追问**

- 微任务中**再产生微任务**会被追加到当前微任务队列末尾，仍会在本轮清空（可能造成死循环饿死渲染）。
- `queueMicrotask` 是标准 API，用于在不依赖 Promise 的情况下调度微任务。

---

### Q19. Promise 三种状态？

**核心结论**：Promise 有 `pending`（等待）、`fulfilled`（成功）、`rejected`（失败）三种状态，状态只能从 `pending` 转换到 `fulfilled` 或 `rejected`，**一旦确定不可再变**。

```js
const p = new Promise((resolve, reject) => {
  resolve('ok');
  // 后续再调用 resolve/reject 都不会生效
  reject('err');
});
p.then(v => console.log(v)); // "ok"（状态已锁定为 fulfilled）
```

**状态转换**

```
pending ──resolve(value)──► fulfilled
   │
   └──reject(reason)──► rejected
```

**易错点 / 追问**

- 状态一旦 settle（fulfilled/rejected），后续的 `resolve`/`reject` 调用会被忽略。
- `Promise.resolve()` 与 `Promise.reject()` 是静态快捷方法。
- Promise 的错误具有"冒泡性"：`.then` 不处理会在 `.catch` 或后续链中捕获。
- `then` 返回新的 Promise，因此可以链式调用；每个 `then` 都是独立的微任务。
- `Promise` 是多态兼容（thenable）的，`resolve` 一个 thenable 会被展开。

---

### Q20. `async/await` 与 `Promise` 的关系？

**核心结论**：`async/await` 是 **Promise 的语法糖**（本质是 generator + 自动执行器 + Promise 的封装），让异步代码的书写看起来像同步代码，但底层仍依赖微任务与 Promise。

- `async` 函数**总是返回一个 Promise**（即使函数体没有 return，也返回 `Promise.resolve(undefined)`）。
- `await` 后面接的值会被 `Promise.resolve()` 包装，等待其 settle 后继续执行（相当于在当前 async 函数内"暂停"）。
- `await` 只在 async 函数内部有效。

```js
async function getData() {
  try {
    const res = await fetch('/api'); // 暂停当前 async 函数，不阻塞主线程
    const data = await res.json();
    return data; // 返回 Promise，resolve 为 data
  } catch (err) {
    console.error(err); // 替代 .catch()
  }
}
```

**Promise 改写对比**

```js
// Promise 写法
function getData() {
  return fetch('/api')
    .then(res => res.json())
    .then(data => data)
    .catch(err => console.error(err));
}
```

**易错点 / 追问**

- **串行 vs 并行**：`await a(); await b()` 是串行；想并行用 `const [ra, rb] = await Promise.all([a(), b()])`。
- `for` 循环里 `await` 会串行执行，若需并行可先 `map` 出 Promise 数组再 `Promise.all`。
- `await` 一个非 Promise 值（如 `await 1`）会异步等待一个微任务。
- 错误处理：async 函数内部未捕获的异常会让返回的 Promise 变为 rejected。
- 顶层 `await`（Top-level await）在 ES Module 中可用。

---

### Q21. 下面代码输出顺序？

```js
console.log('1');
setTimeout(() => console.log('2'), 0);
Promise.resolve().then(() => console.log('3'));
console.log('4');
```

**答案**：`1` `4` `3` `2`

**解析**

1. 同步代码先执行：`console.log('1')` → 输出 `1`；`console.log('4')` → 输出 `4`。
2. `setTimeout` 回调进入宏任务队列。
3. `Promise.then` 回调进入微任务队列。
4. 同步代码执行完，调用栈清空 → 先清空微任务队列 → 输出 `3`。
5. 再取宏任务 → 输出 `2`。

**进阶变体**

```js
async function async1() {
  console.log('async1 start');
  await async2();
  console.log('async1 end');
}
async function async2() {
  console.log('async2');
}
console.log('script start');
setTimeout(() => console.log('setTimeout'), 0);
async1();
new Promise(resolve => {
  console.log('promise1');
  resolve();
}).then(() => console.log('promise2'));
console.log('script end');

// 输出顺序：
// script start / async1 start / async2 / promise1 / script end
// / async1 end / promise2 / setTimeout
```

**要点**：`async1` 中 `await async2()` 之前是同步的，`await` 之后的代码（`async1 end`）作为微任务；`new Promise` 的执行器是同步的（`promise1`），`.then` 回调和 `async1 end` 都是微任务。

---

## 6. 数组与对象

### Q22. `map`、`filter`、`reduce`、`forEach` 的区别？

**核心结论**：四者都是数组的遍历方法，区别在于**是否返回新数组**、**是否有返回值**、**典型用途**。

| 方法 | 返回值 | 是否改变原数组 | 用途 |
|------|--------|----------------|------|
| `forEach` | `undefined` | 否 | 纯遍历、产生副作用（如打印、修改外部变量） |
| `map` | **新数组**（等长） | 否 | 把每项映射成新值 |
| `filter` | **新数组**（长度可能变短） | 否 | 按条件筛选 |
| `reduce` | **任意值**（累加器最终值） | 否 | 归约/汇总（求和、分组、扁平化等） |

```js
const nums = [1, 2, 3, 4];

const mapped = nums.map(n => n * 2);        // [2, 4, 6, 8]
const filtered = nums.filter(n => n % 2 === 0); // [2, 4]
const sum = nums.reduce((acc, n) => acc + n, 0); // 10

nums.forEach(n => console.log(n));          // 逐个打印，返回 undefined
```

**reduce 的强大用法**

```js
// 扁平化
[[1, 2], [3, 4]].reduce((acc, cur) => acc.concat(cur), []); // [1,2,3,4]

// 分组
const people = [{ age: 20 }, { age: 30 }, { age: 20 }];
people.reduce((acc, p) => {
  (acc[p.age] = acc[p.age] || []).push(p);
  return acc;
}, {}); // { 20: [...], 30: [...] }

// 统计词频
['a', 'b', 'a'].reduce((acc, w) => {
  acc[w] = (acc[w] || 0) + 1;
  return acc;
}, {}); // { a: 2, b: 1 }
```

**易错点 / 追问**

- 四者都**不会遍历空位**（稀疏数组的 `empty`），且 `forEach`/`map`/`filter` 中途无法 `break`（需 `for` 循环或 `some`/`every`）。
- `map` 会创建并返回新数组，`forEach` 不会——把 `map` 当 `forEach` 用会浪费内存。
- `reduce` 不传初始值时，会用数组第一个元素作为初始累加器，空数组会报错。
- 想要"可中断"的遍历：用 `some`（返回 true 时停）、`every`（返回 false 时停）或原生 `for`。

---

### Q23. `Object.freeze` 与 `Object.seal`？

**核心结论**：`freeze` 是"完全冻结"（不能新增、删除、修改）；`seal` 是"密封"（不能新增、删除，但**可以修改已有属性值**）。两者都是**浅操作**，不影响嵌套对象。

| 操作 | `Object.freeze` | `Object.seal` |
|------|-----------------|---------------|
| 新增属性 | ❌ | ❌ |
| 删除属性 | ❌ | ❌ |
| 修改已有属性值 | ❌ | ✅ |
| 修改属性描述符（配置） | ❌ | ❌ |

```js
const frozen = Object.freeze({ a: 1 });
frozen.a = 2;        // 静默失败（严格模式抛 TypeError）
frozen.b = 3;        // 静默失败
console.log(frozen); // { a: 1 }

const sealed = Object.seal({ a: 1 });
sealed.a = 2;        // 成功
sealed.b = 3;        // 静默失败
delete sealed.a;     // 静默失败
console.log(sealed); // { a: 2 }

// 浅冻结：嵌套对象仍可修改
const obj = Object.freeze({ nested: { x: 1 } });
obj.nested.x = 999;  // 成功！
```

**易错点 / 追问**

- 两者都是**浅冻结/浅密封**，深层冻结需要**递归实现**。
- 是否冻结可用 `Object.isFrozen` / `Object.isSealed` 检测。
- 严格模式下对冻结对象赋值会抛 `TypeError`，非严格模式静默失败。
- 冻结不影响对象的引用，只限制其属性操作。

---

### Q24. `Symbol` 作为对象 key 的特点？

**核心结论**：`Symbol` 作为对象属性名时具有**唯一性**，能避免属性名冲突，且**默认不被常规遍历和序列化**发现。

```js
const key = Symbol('id');
const obj = { [key]: 123, name: 'tom' };

console.log(obj[key]);              // 123（需通过 Symbol 引用访问）

// 常规遍历拿不到 Symbol 属性
console.log(Object.keys(obj));      // ["name"]
for (const k in obj) {}             // 只有 "name"
console.log(JSON.stringify(obj));   // '{"name":"tom"}'

// 需专用 API 获取
console.log(Object.getOwnPropertySymbols(obj)); // [Symbol(id)]
console.log(Reflect.ownKeys(obj));  // ["name", Symbol(id)]
```

**特性小结**

| 特性 | 说明 |
|------|------|
| 唯一性 | `Symbol()` 永不重复；`Symbol.for()` 全局共享 |
| 不可枚举性 | 不在 `for...in`、`Object.keys`、`JSON.stringify` 中出现 |
| 专有获取 | `Object.getOwnPropertySymbols()`、`Reflect.ownKeys()` |
| 用途 | 私有/内部属性、避免库冲突、定义协议（如 `Symbol.iterator`） |

**易错点 / 追问**

- Symbol 属性**不是私有的**！只要拿到 Symbol 引用就能访问，只是"不易被发现"。
- JSON 序列化会直接丢弃 Symbol key；结构化克隆 `structuredClone` 也会丢弃。
- 使用 `Symbol.for(key)` 注册的 Symbol 会进入全局注册表，可用 `Symbol.keyFor(sym)` 反查。

---

## 7. 模块化

### Q25. CommonJS 与 ES Module 的区别？

**核心结论**：CommonJS 是**运行时加载**、导出的是**值的拷贝**；ES Module 是**编译时静态解析**、导出的是**实时绑定（live binding）**。两者在加载时机、语法、循环依赖处理上都有本质差异。

| 维度 | CommonJS | ES Module |
|------|----------|-----------|
| 语法 | `require` / `module.exports` | `import` / `export` |
| 加载时机 | 运行时（动态） | 编译时（静态） |
| 导出内容 | **值的拷贝**（快照） | **实时绑定**（引用，只读） |
| 能否条件加载 | 可以（`require` 在任意位置） | 不可以（`import` 必须顶层） |
| 加载方式 | 同步加载 | 异步加载（浏览器） |
| `this` | 指向 `module.exports` | 指向 `undefined` |
| 循环依赖 | 拿到已执行部分的值（可能不完整） | 静态分析，可能拿到未初始化的绑定 |

**值的拷贝 vs 实时绑定**

```js
// CommonJS：导出值拷贝
// a.js
let count = 0;
module.exports = { count, increment: () => count++ };
// b.js
const mod = require('./a');
mod.increment();
console.log(mod.count); // 0（拷贝，不随内部变化）

// ESM：实时绑定
// a.mjs
export let count = 0;
export function increment() { count++; }
// b.mjs
import { count, increment } from './a.mjs';
increment();
console.log(count); // 1（实时绑定，跟随变化）
```

**循环依赖表现**

```js
// CommonJS：a 依赖 b，b 依赖 a，可能拿到 undefined 或不完整对象
// ESM：静态分析阶段建立连接，读取时若尚未初始化会抛 ReferenceError（TDZ）
```

**易错点 / 追问**

- ESM 的 `import` 是**静态声明**，会被提升到模块顶部，且导入的名字是**只读**的（不能重新赋值）。
- 动态导入 `import()`（返回 Promise）可替代条件加载，是 ESM 的运行时动态方案。
- Node 中 `.mjs` 强制 ESM，`package.json` 的 `"type": "module"` 可切换默认模块系统。
- ESM 天然支持 Tree Shaking（静态分析可剔除未使用导出），CommonJS 较难。
- 浏览器原生 `<script type="module">` 自动 defer、严格模式、模块作用域。

---

# 第二部分：TypeScript

## 1. 基础类型与配置

### Q26. TypeScript 与 JavaScript 的区别？

**核心结论**：TypeScript 是 JavaScript 的**超集**，在 JS 基础上增加了**静态类型系统**和面向对象/工程化特性，需在编译期检查类型后转译成 JS 才能运行。

| 维度 | JavaScript | TypeScript |
|------|-----------|-----------|
| 类型系统 | 动态类型，运行时检查 | 静态类型，**编译时检查** |
| 运行环境 | 可直接在浏览器/Node 运行 | 需编译成 JS 后运行 |
| 类型标注 | 无 | 支持强制类型标注 |
| 高级特性 | 无 | 接口、泛型、枚举、装饰器、命名空间 |
| 工具支持 | 弱 | IDE 智能提示、重构、错误提前暴露 |
| 学习成本 | 低 | 较高 |

```ts
// TS 在编译期就能发现类型错误
function add(a: number, b: number): number {
  return a + b;
}
add(1, '2'); // 编译报错：类型 '"2"' 不能赋给 number
```

**易错点 / 追问**

- TS 类型只在**编译期**存在，运行时会被擦除（`type`、`interface`、泛型都被抹掉，只有 `enum`/`namespace` 会生成运行时代码）。
- TS 并不能保证"运行时类型安全"，例如从接口返回的数据仍是 `any` 推断或需手动校验。
- "超集"意味着合法 JS 一定是合法 TS（但 TS 开启严格检查后，一些 JS 写法会报错）。

---

### Q27. `any`、`unknown`、`never`、`void` 的区别？

**核心结论**：`any` 关闭类型检查，`unknown` 是"类型安全的 any"，`never` 表示"永不存在的值"，`void` 表示"无返回值"。核心区别在**赋值兼容性**。

| 类型 | 含义 | 可赋给别的类型 | 别类可赋给它 | 典型用途 |
|------|------|---------------|-------------|----------|
| `any` | 任意类型，放弃检查 | ✅ | ✅ | 迁移期临时逃逸、第三方库无类型 |
| `unknown` | 未知类型，安全版 any | ❌（须先窄化） | ✅ | 接收不确定来源的值（如 `catch`） |
| `never` | 永不发生的值 | ✅（是任何类型的子类型） | ❌（除 never） | 抛异常函数、穷尽检查 |
| `void` | 无返回值 | ❌ | ✅（仅 null/undefined） | 函数无返回值 |

```ts
let a: any = 'x'; a = 1; a.toUpperCase(); // 都不报错

let u: unknown = 'x';
u.toUpperCase();              // 报错：
if (typeof u === 'string') u.toUpperCase(); // 必须先窄化

function fail(msg: string): never { throw new Error(msg); } // 永不返回

function log(): void { console.log('hi'); } // 无返回值
```

**易错点 / 追问**

- `unknown` 是 `any` 的"安全替代品"：能接收任何值，但使用前必须类型窄化（`typeof`、`instanceof`、断言）。
- `never` 是所有类型的子类型，可赋值给任何类型；但除 `never` 外没有类型能赋值给 `never`。
- `catch` 的 error 在 TS 4.4+ 默认是 `unknown`（`useUnknownInCatchVariables`），处理前需判断类型。
- `void` 与 `undefined`：返回 `void` 的函数可返回 `undefined`；`void` 类型的变量只能赋 `undefined`（严格模式下）。

---

### Q28. `enum` 的特点？

**核心结论**：`enum` 是 TS 特有的类型，用于定义一组命名常量，编译后生成**双向映射对象**（数字枚举）。推荐用 `const enum` 或联合类型/`as const` 对象替代以获得更好 Tree Shaking。

```ts
enum Direction {
  Up,      // 0
  Down,    // 1
  Left,    // 2
  Right,   // 3
}
console.log(Direction.Up);    // 0
console.log(Direction[0]);    // "Up"（双向映射）

// 字符串枚举（无反向映射）
enum Status { Success = 'SUCCESS', Fail = 'FAIL' }

// const enum：编译时内联，无运行时对象
const enum Color { Red, Green }
const c = Color.Red; // 编译后直接变成 const c = 0
```

**编译产物（数字枚举）**

```js
var Direction;
(function (Direction) {
  Direction[Direction["Up"] = 0] = "Up";
  // ...
})(Direction || (Direction = {}));
```

**易错点 / 追问**

- 数字枚举有双向映射（`Direction[0] === "Up"`），字符串枚举只有单向。
- `const enum` 编译后完全内联，不会生成运行时代码，但跨模块使用时受限（`isolatedModules` 下可能报错）。
- 现代主流做法：用**联合字面量类型** `type Status = 'success' | 'fail'` 或 `as const` 对象，Tree Shaking 更友好、类型更精确。

```ts
const Status = { Success: 'SUCCESS', Fail: 'FAIL' } as const;
type Status = typeof Status[keyof typeof Status]; // "SUCCESS" | "FAIL"
```

---

## 2. 接口、类型别名与类型守卫

### Q29. `interface` 与 `type` 的区别？

**核心结论**：`interface` 侧重**对象形状**，支持**声明合并**和 `extends`；`type` 是**类型别名**，更灵活，能给任意类型（联合、元组、原始类型）命名。

| 特性 | `interface` | `type` |
|------|-------------|--------|
| 能描述对象形状 | ✅ | ✅ |
| 扩展方式 | `extends` | `&` 交叉类型 |
| 声明合并 | ✅（同名自动合并） | ❌（同名报错） |
| 定义联合类型 | ❌ | ✅ |
| 定义元组 | ❌（间接） | ✅ |
| 定义原始类型别名 | ❌ | ✅ |
| 映射类型/条件类型 | ❌ | ✅ |
| 类 implements | ✅ | ✅ |

```ts
interface User { name: string; }
interface User { age: number; } // 声明合并：{ name; age }

type Point = { x: number; y: number };
type ID = string | number;      // 联合
type Pair = [number, string];   // 元组
type Shape = { area: number } & { perimeter: number }; // 交叉

// interface 扩展
interface Admin extends User { role: string; }
// type 扩展
type Admin2 = User & { role: string };
```

**易错点 / 追问**

- **声明合并**是 `interface` 独有能力，常用于扩展第三方库的类型（如扩展 `Window`、`Vue` 组件属性）。
- 性能上：`interface` 更利于编译器缓存；`type` 更灵活。
- 最佳实践：对象形状优先 `interface`；需要联合/元组/映射/条件类型时用 `type`；团队可统一风格（很多 ESLint 规则倾向一致使用 `type`）。

---

### Q30. 类型断言与类型守卫？

**核心结论**：**类型断言**是开发者"告诉编译器"某个值的类型（编译期强制，不做运行时检查）；**类型守卫**是运行时检查 + 类型窄化（安全）。优先用类型守卫。

**类型断言**

```ts
const input: unknown = 'hello';

// as 语法（推荐，JSX 中只能用这个）
const len1 = (input as string).length;

// 尖括号语法（JSX/TSX 中不可用，会与标签冲突）
const len2 = (<string>input).length;

// 非空断言 !
const el = document.querySelector('.app')!; // 断言非 null

// 双重断言（当类型毫无重叠时）
const num = ('123' as unknown) as number;
```

**类型守卫（类型窄化）**

```ts
// 1. typeof 守卫
function fn(x: string | number) {
  if (typeof x === 'string') x.toUpperCase();
}

// 2. instanceof 守卫
function fn2(x: Date | RegExp) {
  if (x instanceof Date) x.getTime();
}

// 3. 自定义类型谓词 is
function isString(val: unknown): val is string {
  return typeof val === 'string';
}

// 4. in 守卫
interface A { a: number }
interface B { b: number }
function fn3(x: A | B) {
  if ('a' in x) x.a;
}

// 5. 可辨识联合（字面量判别）
type Shape =
  | { kind: 'circle'; r: number }
  | { kind: 'square'; side: number };
function area(s: Shape) {
  if (s.kind === 'circle') return Math.PI * s.r ** 2;
  return s.side ** 2;
}
```

**易错点 / 追问**

- 类型断言**不产生运行时检查**，断言错误只会在运行时暴露，风险自担。
- `as const` 是特殊的断言，把值断言成**字面量类型且只读**。
- 类型谓词 `x is T` 是自定义守卫的核心，需谨慎保证守卫逻辑正确。
- 可辨识联合（discriminated union）是 TS 里做类型窄化的最佳实践。

---

### Q31. `keyof` 与 `typeof` 操作符？

**核心结论**：`keyof T` 取类型 `T` 的所有**键名**组成的联合类型；`typeof x` 取**变量 x 的类型**（类型层面），常用于从已有的值推导类型。

**`keyof`**

```ts
interface User { name: string; age: number; }
type UserKey = keyof User; // "name" | "age"

// 索引访问类型，取某键对应的值类型
type NameType = User['name']; // string
type ValueOfUser = User[keyof User]; // string | number

function getValue<T, K extends keyof T>(obj: T, key: K): T[K] {
  return obj[key];
}
```

**`typeof`**

```ts
const config = { host: 'localhost', port: 3000 };
type Config = typeof config;      // { host: string; port: number }
type Keys = keyof typeof config;  // "host" | "port"

// 从函数推导类型
function fn(a: string) { return a.length; }
type FnType = typeof fn; // (a: string) => number
```

**易错点 / 追问**

- `typeof` 在**类型位置**与在**值位置**含义不同：值位置 `typeof x` 返回类型字符串（如 `"string"`）；类型位置 `typeof x` 获取 x 的 TS 类型。
- `keyof any` = `string | number | symbol`（所有合法属性键）。
- 组合使用：`typeof obj[keyof typeof obj]` 是"取对象所有值类型"的常用写法（前提是 `obj as const` 或值类型一致）。

---

## 3. 泛型与高级类型

### Q32. 泛型是什么？常见应用？

**核心结论**：泛型（Generics）让函数、接口、类在**定义时不写死具体类型**，把类型当作**参数**在使用时传入，从而在保证**类型安全**的前提下复用代码。

```ts
// 泛型函数
function identity<T>(arg: T): T {
  return arg;
}
const s = identity<string>('hi'); // 显式指定
const n = identity(42);            // 自动推断为 number

// 泛型接口
interface Box<T> { value: T; }

// 泛型类
class Stack<T> {
  private items: T[] = [];
  push(item: T) { this.items.push(item); }
  pop(): T | undefined { return this.items.pop(); }
}

// 泛型约束
function getLength<T extends { length: number }>(arg: T): number {
  return arg.length;
}
```

**常见应用**

- 工具函数：`identity`、`pick`、`get`。
- 数据结构：`Stack<T>`、`Map<K, V>`、`Promise<T>`。
- 组件 Props / 事件类型：Vue `defineProps<T>()`、React 泛型组件。
- 异步封装：`type Result<T> = { code: number; data: T }`。
- 内置类型本身就是泛型：`Array<T>`、`Ref<T>`、`Partial<T>`。

**易错点 / 追问**

- 泛型参数命名约定：`T`（Type）、`K`（Key）、`V`（Value）、`E`（Element）、`R`（Return）。
- 多个泛型参数：`<K, V>`；可设默认值 `<T = string>`。
- 泛型是**编译期**概念，运行时完全擦除。

---

### Q33. 泛型约束 `extends`？

**核心结论**：`T extends Constraint` 表示泛型参数 `T` **必须满足（可赋值给）某个约束类型**，从而在函数体内安全访问约束上的属性。

```ts
interface Lengthwise {
  length: number;
}

function logLength<T extends Lengthwise>(arg: T): T {
  console.log(arg.length); // 因为约束了 length，安全访问
  return arg;
}

logLength('hello');  // ✅ 字符串有 length
logLength([1, 2, 3]); // ✅ 数组有 length
logLength(123);       // ❌ 数字没有 length
```

**约束 + keyof 组合**

```ts
function getProp<T, K extends keyof T>(obj: T, key: K): T[K] {
  return obj[key];
}
const user = { name: 'a', age: 18 };
getProp(user, 'name'); // ✅
getProp(user, 'xxx');  // ❌ 'xxx' 不是 user 的键
```

**易错点 / 追问**

- `extends` 在不同语境语义不同：泛型约束里是"是不是子类型/可赋值"；条件类型 `T extends U ? ... : ...` 里是"是否兼容"；类里是"继承"。
- 注意 `T extends object` 会排除 `null`/`undefined`。
- 与默认值区分：`<T extends string = 'abc'>` 同时给约束和默认值。

---

### Q34. 常见内置工具类型？

**核心结论**：TS 内置了一批基于**映射类型/条件类型**的工具类型，用于类型变换，几乎都基于 `keyof` + 映射。

| 工具类型 | 含义 | 示例 |
|----------|------|------|
| `Partial<T>` | 全部属性变**可选** | `Partial<User>` |
| `Required<T>` | 全部属性变**必填** | `Required<User>` |
| `Readonly<T>` | 全部属性变**只读** | `Readonly<User>` |
| `Pick<T, K>` | 从 T 中**选取** K 属性 | `Pick<User, 'id'\|'name'>` |
| `Omit<T, K>` | 从 T 中**排除** K 属性 | `Omit<User, 'password'>` |
| `Record<K, V>` | 构造键为 K、值为 V 的对象类型 | `Record<string, number>` |
| `Exclude<T, U>` | 联合类型中**排除**可赋值给 U 的 | `Exclude<'a'\|'b'\|'c', 'a'>` |
| `Extract<T, U>` | 联合类型中**提取**可赋值给 U 的 | `Extract<'a'\|'b'\|'c', 'a'\|'b'>` |
| `NonNullable<T>` | 排除 `null` 和 `undefined` | `NonNullable<string \| null>` |
| `ReturnType<F>` | 获取函数返回值类型 | `ReturnType<typeof fn>` |
| `Parameters<F>` | 获取函数参数元组类型 | `Parameters<typeof fn>` |
| `Awaited<T>` | 递归解包 Promise 的类型 | `Awaited<Promise<string>>` → `string` |

**源码级理解（实现）**

```ts
type Partial<T> = { [P in keyof T]?: T[P] };
type Required<T> = { [P in keyof T]-?: T[P] };
type Readonly<T> = { readonly [P in keyof T]: T[P] };
type Pick<T, K extends keyof T> = { [P in K]: T[P] };
type Record<K extends keyof any, T> = { [P in K]: T };

type Exclude<T, U> = T extends U ? never : T;
type Extract<T, U> = T extends U ? T : never;
type NonNullable<T> = T extends null | undefined ? never : T;
type ReturnType<T extends (...a: any) => any> =
  T extends (...a: any) => infer R ? R : any;
```

**易错点 / 追问**

- `Partial`/`Readonly` 都是**浅层**的，嵌套对象需要递归工具类型（自己写 DeepPartial/DeepReadonly）。
- `Omit` 基于 `Pick` + `Exclude`：`Omit<T, K> = Pick<T, Exclude<keyof T, K>>`。
- `Awaited`（TS 4.5+）取代了以前手写解包 Promise 的 `UnwrapPromise`。

---

### Q35. 条件类型 `extends`？

**核心结论**：条件类型语法为 `T extends U ? X : Y`，根据 `T` 是否可赋值给 `U` 选择分支，是 TS 类型编程的核心。作用于**联合类型**时会**分发**（Distributive）。

```ts
type IsString<T> = T extends string ? true : false;
type A = IsString<'hi'>; // true
type B = IsString<42>;   // false
```

**分发条件类型（Distributive Conditional Types）**

```ts
type ToArray<T> = T extends any ? T[] : never;
type R = ToArray<string | number>; // string[] | number[]（不是 (string|number)[]）

// 用元组包裹可阻止分发
type ToArrayNoDist<T> = [T] extends [any] ? T[] : never;
type R2 = ToArrayNoDist<string | number>; // (string | number)[]
```

**内置 Exclude 即用分发特性**

```ts
type Exclude<T, U> = T extends U ? never : T;
type R = Exclude<'a' | 'b' | 'c', 'a'>; // 'b' | 'c'
// 分发过程：'a'→never, 'b'→'b', 'c'→'c'，never 在联合中被忽略
```

**易错点 / 追问**

- 分发只在 `T` 是**裸类型参数**时发生；用元组 `[T]` 包裹可关闭分发。
- `never` 是空联合，分发时结果仍是 `never`（特殊情况）。
- 条件类型常与 `infer`、映射类型组合，实现 KD 高级类型。

---

### Q36. `infer` 关键字？

**核心结论**：`infer` 用于在**条件类型中声明一个待推断的类型变量**，配合 `extends` 从某些结构中"提取"类型。

```ts
// 提取函数返回值类型
type ReturnType<T> = T extends (...args: any[]) => infer R ? R : never;
type R = ReturnType<() => string>; // string

// 提取数组元素类型
type ElementType<T> = T extends (infer E)[] ? E : never;
type E = ElementType<number[]>; // number

// 提取 Promise 的 resolve 类型
type UnwrapPromise<T> = T extends Promise<infer U> ? U : never;
type P = UnwrapPromise<Promise<string>>; // string

// 提取函数第一个参数类型
type FirstArg<T> = T extends (first: infer F, ...rest: any[]) => any ? F : never;
type F = FirstArg<(a: number, b: string) => void>; // number
```

**多个 infer 与嵌套**

```ts
// 提取 Promise 链的最终类型（递归）
type DeepAwaited<T> = T extends Promise<infer U> ? DeepAwaited<U> : T;

// 提取元组首元素
type Head<T extends any[]> = T extends [infer H, ...any[]] ? H : never;
```

**易错点 / 追问**

- `infer` 只能在 `extends` 子句中（条件类型的 true 分支可用）声明。
- 位置决定了推断规则：`(infer R)[]` 推断元素、`(...args: infer A) => any` 推断参数元组。
- `infer` 变量可加约束：TS 4.7+ 支持 `infer U extends string`。

---

### Q37. 模板字面量类型？

**核心结论**：模板字面量类型用反引号在**类型层面拼接字符串**，可结合 `${}` 插值和内置字符串工具类型（`Uppercase`、`Lowercase`、`Capitalize`、`Uncapitalize`）实现字符串类型的强约束。

```ts
type World = 'world';
type Greeting = `hello ${World}`; // "hello world"

// 事件名生成
type EventName<T extends string> = `on${Capitalize<T>}`;
type Click = EventName<'click'>; // "onClick"

// 组合联合类型会产生笛卡尔积
type Color = 'red' | 'blue';
type Size = 'sm' | 'lg';
type ClassName = `${Color}-${Size}`; // "red-sm" | "red-lg" | "blue-sm" | "blue-lg"

// 字符串工具类型
type A = Uppercase<'abc'>;      // "ABC"
type B = Capitalize<'abc'>;     // "Abc"
```

**实战：类型安全的 CSS 类名 / 路由 / i18n key**

```ts
type Margin = `m-${number}`;
const m: Margin = 'm-4'; // ✅
// const bad: Margin = 'mx-4'; // ❌
```

**易错点 / 追问**

- 模板字面量类型联合会产生**笛卡尔积**组合，注意规模爆炸。
- 可与映射类型组合实现"根据 keys 生成函数名"等高级用法（如 `getUser`/`setUser`）。
- 运行时无开销，纯类型层面字符串操作。

---

## 4. 装饰器与工程化

### Q38. TypeScript 装饰器执行顺序？

**核心结论**：装饰器执行遵循"**从下到上、从右到左**"的求值 → 调用顺序，类似洋葱模型。同类装饰器**靠下的先执行**（离被装饰目标最近）。

```ts
function dec1() { console.log('dec1'); }
function dec2() { console.log('dec2'); }

@dec1
@dec2
class MyClass {}
// 输出：dec2 → dec1（下方的先执行）
```

**不同目标装饰器执行顺序（同一类内）**

1. 实例属性/方法装饰器
2. 访问器装饰器
3. 方法参数装饰器
4. 类装饰器（最后执行）

**完整的洋葱顺序记忆**

- **求值顺序**（表达式从上到下、从左到右评估）。
- **调用顺序**（应用）：类成员装饰器 → 类装饰器；同类中从下到上。

```ts
@ClassDec
class A {
  @MethodDec
  method(@ParamDec p: number) {}
}
// 执行：ParamDec → MethodDec → ClassDec
```

**易错点 / 追问**

- **参数装饰器在方法装饰器之前**执行。
- 装饰器有两种规范：**实验性装饰器**（`experimentalDecorators: true`，TS 长期使用）和新 **Stage 3 装饰器**（TS 5.0+ 标准，行为略有差异，如类装饰器不能改原型）。
- 类装饰器若返回新类，会替换原类；方法装饰器可返回 descriptor 修改行为。

---

### Q39. `tsconfig.json` 常见配置？

**核心结论**：`tsconfig.json` 是 TS 项目的编译配置，核心关注 `target`、`module`、`strict` 三大项及若干严格检查开关。

| 选项 | 常见值 | 含义 |
|------|--------|------|
| `target` | `ES2020` / `ESNext` | 编译输出的 JS 版本 |
| `module` | `ESNext` / `CommonJS` / `NodeNext` | 模块系统 |
| `lib` | `["ES2020","DOM"]` | 可用的内置类型库 |
| `strict` | `true` | **开启所有严格模式总开关** |
| `strictNullChecks` | `true` | 严格空值检查（null/undefined 不可赋给其他类型） |
| `noImplicitAny` | `true` | 禁止隐式 `any` |
| `strictFunctionTypes` | `true` | 函数参数逆变检查 |
| `strictBindCallApply` | `true` | 严格校验 bind/call/apply |
| `esModuleInterop` | `true` | 允许默认导入 CommonJS 模块 |
| `skipLibCheck` | `true` | 跳过 `.d.ts` 类型检查（加速编译） |
| `declaration` | `true` | 生成 `.d.ts` 声明文件 |
| `outDir` / `rootDir` | — | 输出目录 / 源码根目录 |
| `paths` | `{"@/*": ["src/*"]}` | 路径别名 |
| `moduleResolution` | `bundler` / `node` | 模块解析策略 |
| `isolatedModules` | `true` | 保证每个文件可独立编译（Vite/esbuild 需要） |
| `noEmit` | `true` | 只做类型检查不产出（配合构建工具） |

**`strict` 家族拆分**

```jsonc
{
  "compilerOptions": {
    "strict": true,            // 等价于下面所有开关为 true
    // "noImplicitAny": true,
    // "strictNullChecks": true,
    // "strictFunctionTypes": true,
    // "strictBindCallApply": true,
    // "strictPropertyInitialization": true,
    // "noImplicitThis": true,
    // "alwaysStrict": true
  }
}
```

**易错点 / 追问**

- `strict: true` 是一组严格开关的**总和**，新项目务必开启。
- `skipLibCheck: true` 可显著加速编译，只跳过 `node_modules` 里的 `.d.ts`，不检查自写代码。
- `esModuleInterop` 解决 `import express from 'express'` 这类 CommonJS 默认导入问题。
- Vite + TS 项目通常 `noEmit: true`，类型检查交给 `tsc --noEmit` 或 IDE，构建交给 esbuild。

---

# 第三部分：手写代码题

> 手写题是面试的硬门槛。每题给出**核心思路 → 完整实现（含边界处理）→ 测试用例 → 易错点**，建议在草稿纸上能默写出来。

### Q40. 手写深拷贝

**思路**：递归处理；用 `WeakMap` 记录已拷贝对象以解决**循环引用**；区分 `Array` 与普通对象；处理 `Date`、`RegExp`、`Map`、`Set` 等特殊类型；只拷贝**自有可枚举属性**。

**实现（生产级）**

```js
function deepClone(target, map = new WeakMap()) {
  // 1. 原始类型 / null / 函数直接返回
  if (target === null || typeof target !== 'object') return target;

  // 2. 循环引用：命中缓存直接返回已创建的副本
  if (map.has(target)) return map.get(target);

  // 3. 处理 Date / RegExp
  if (target instanceof Date) return new Date(target);
  if (target instanceof RegExp) return new RegExp(target);

  // 4. 处理 Map / Set
  if (target instanceof Map) {
    const m = new Map();
    map.set(target, m);
    target.forEach((v, k) => m.set(deepClone(k, map), deepClone(v, map)));
    return m;
  }
  if (target instanceof Set) {
    const s = new Set();
    map.set(target, s);
    target.forEach(v => s.add(deepClone(v, map)));
    return s;
  }

  // 5. 创建同类型容器（保留数组/对象原型）
  const clone = Array.isArray(target)
    ? []
    : Object.create(Object.getPrototypeOf(target));
  map.set(target, clone);

  // 6. 递归拷贝自有可枚举属性（含 Symbol key 可用 Reflect.ownKeys）
  for (const key of Reflect.ownKeys(target)) {
    if (Object.prototype.propertyIsEnumerable.call(target, key)) {
      clone[key] = deepClone(target[key], map);
    }
  }
  return clone;
}
```

**测试用例**

```js
const obj = { a: 1, b: { c: 2 }, d: [1, 2, { e: 3 }], f: new Date(), g: /x/g };
obj.self = obj; // 循环引用
const copy = deepClone(obj);
console.log(copy.b !== obj.b);      // true（独立）
console.log(copy.self === copy);    // true（循环引用保持）
console.log(copy.f instanceof Date); // true
```

**易错点 / 追问**

- 必须有 `WeakMap` 做缓存，否则循环引用会**栈溢出**。
- `for...in` 会遍历到原型链属性，需配合 `hasOwnProperty`；推荐 `Reflect.ownKeys` + `propertyIsEnumerable` 以兼容 Symbol 键。
- 函数一般不拷贝（引用共享）。
- 现代首选 `structuredClone()`（原生、支持循环引用/Date/Map/Set，但不支持函数、DOM 节点），手写版用于面试和无该 API 的环境。

---

### Q41. 手写 `new`

**思路**：`new Fn(...args)` 做了四件事：①创建新对象；②对象原型指向 `Fn.prototype`；③执行构造函数并绑定 `this` 为新对象；④若构造函数返回的是**对象**则用该对象，否则用新对象。

**实现**

```js
function myNew(Constructor, ...args) {
  if (typeof Constructor !== 'function') {
    throw new TypeError('Constructor must be a function');
  }
  // ① 创建对象，② 绑定原型
  const obj = Object.create(Constructor.prototype);
  // ③ 执行构造函数，this 指向 obj
  const result = Constructor.apply(obj, args);
  // ④ 构造函数返回对象则返回它，否则返回 obj
  return result !== null && typeof result === 'object' ? result : obj;
}
```

**测试用例**

```js
function Person(name) { this.name = name; }
Person.prototype.say = function () { return this.name; };

const p = myNew(Person, 'Tom');
console.log(p.name);                 // "Tom"
console.log(p.say());                // "Tom"
console.log(p instanceof Person);    // true

function Weird() { return { custom: true }; } // 显式返回对象
console.log(myNew(Weird));           // { custom: true }（返回该对象）
function Weird2() { return 1; }       // 返回原始值被忽略
console.log(myNew(Weird2) instanceof Weird2); // true
```

**易错点 / 追问**

- 构造函数**返回原始值**（数字/字符串等）会被忽略，仍返回新对象；只有返回**对象**才覆盖。
- `result !== null && typeof result === 'object'` 要把 `null` 排除（`typeof null === 'object'`）。
- 面向对象 `class` 不能用 `apply` 调用，`myNew` 对 class 会抛错（class 必须用 `new`），这是已知限制。

---

### Q42. 手写 `call` / `apply` / `bind`

**思路**：核心技巧是把函数**临时挂到目标对象上**调用（让 `this` 隐式指向目标对象），调用完再删除。用 `Symbol` 作临时 key 避免属性冲突。

**`call`**

```js
Function.prototype.myCall = function (context = globalThis, ...args) {
  // ① 处理原始值 this（如 fn.call(1)）
  context = Object(context);
  const key = Symbol('fn'); // ② 用 Symbol 避免覆盖已有属性
  context[key] = this;
  const result = context[key](...args); // ③ 隐式绑定 this
  delete context[key]; // ④ 清理
  return result;
};
```

**`apply`**

```js
Function.prototype.myApply = function (context = globalThis, args = []) {
  context = Object(context);
  const key = Symbol('fn');
  context[key] = this;
  const result = args == null ? context[key]() : context[key](...args);
  delete context[key];
  return result;
};
```

**`bind`（支持 new、预绑定参数、原型继承）**

```js
Function.prototype.myBind = function (context, ...boundArgs) {
  const fn = this;
  function BoundFn(...callArgs) {
    // new 调用时 this 是实例，否则用绑定的 context
    const isNew = this instanceof BoundFn;
    return fn.apply(isNew ? this : context, [...boundArgs, ...callArgs]);
  }
  // 保留原函数原型链，使 new bound() 继承正确
  BoundFn.prototype = fn.prototype
    ? Object.create(fn.prototype)
    : null;
  return BoundFn;
};
```

**测试用例**

```js
function f(a, b) { return this.x + a + b; }
const o = { x: 1 };
console.log(f.myCall(o, 2, 3));   // 6
console.log(f.myApply(o, [2, 3])); // 6

const bound = f.myBind(o, 2);
console.log(bound(3));            // 6
```

**易错点 / 追问**

- 用 `Symbol` 做临时 key，避免 `context` 本来就有同名属性被覆盖。
- 非严格模式下原始值 `this` 会被装箱成对象（`Object(context)`）。
- 手写 `bind` 的**核心考点**是 `new` 调用时 `this` 不能被绑定值覆盖（用 `this instanceof BoundFn` 判断）。
- `bind` 预绑定的参数会排在调用参数前面。

---

### Q43. 手写 `Promise.all` 与 `Promise.race`

**思路**：`Promise.all` 用计数器记录完成数，全部完成才 resolve 结果数组，任一 reject 立即 reject；`Promise.race` 只关心**最先 settle** 的那个。

**`Promise.all`**

```js
function myPromiseAll(promises) {
  return new Promise((resolve, reject) => {
    if (!Array.isArray(promises)) {
      return reject(new TypeError('arguments must be an array'));
    }
    const results = new Array(promises.length); // 保持顺序
    let completed = 0;
    if (promises.length === 0) return resolve(results);

    promises.forEach((item, i) => {
      // Promise.resolve 兼容非 Promise 值
      Promise.resolve(item).then(
        val => {
          results[i] = val;
          if (++completed === promises.length) resolve(results);
        },
        reject // 任一失败立即 reject
      );
    });
  });
}
```

**`Promise.race`**

```js
function myPromiseRace(promises) {
  return new Promise((resolve, reject) => {
    for (const item of promises) {
      Promise.resolve(item).then(resolve, reject); // 最先 settle 者决定结果
    }
  });
}
```

**测试用例**

```js
myPromiseAll([1, Promise.resolve(2), Promise.resolve(3)]).then(console.log); // [1,2,3]
myPromiseAll([Promise.reject('err'), Promise.resolve(2)]).catch(console.log); // "err"
myPromiseRace([
  new Promise(r => setTimeout(() => r('slow'), 100)),
  Promise.resolve('fast'),
]).then(console.log); // "fast"
```

**易错点 / 追问**

- `Promise.all` 结果**严格按输入顺序**返回（用索引 `results[i]` 而非 `push`）。
- 必须用 `Promise.resolve(item)` 包装，以兼容直接传入的普通值（如 `myPromiseAll([1, 2, 3])`）。
- 空数组应立即 resolve 空数组。
- 常见的还有 `Promise.allSettled`（等待全部，返回 `{status, value/reason}` 数组）、`Promise.any`（第一个成功）。

---

### Q44. 手写防抖与节流

**思路**：防抖（debounce）—— 事件触发后延迟执行，期间再次触发则**重置计时器**（最后一次生效）；节流（throttle）—— 固定时间窗口内**只执行一次**（均匀触发）。

**防抖（含立即执行选项）**

```js
function debounce(fn, delay, immediate = false) {
  let timer = null;
  return function (...args) {
    if (timer) clearTimeout(timer);
    if (immediate && !timer) {
      fn.apply(this, args); // 首次立即执行
    }
    timer = setTimeout(() => {
      if (!immediate) fn.apply(this, args); // 尾部执行
      timer = null;
    }, delay);
  };
}
```

**节流（时间戳版）**

```js
function throttle(fn, delay) {
  let last = 0;
  return function (...args) {
    const now = Date.now();
    if (now - last >= delay) {
      last = now;
      fn.apply(this, args);
    }
  };
}
```

**节流（定时器版，保证最后一次触发会执行）**

```js
function throttleByTimer(fn, delay) {
  let timer = null;
  return function (...args) {
    if (timer) return;
    timer = setTimeout(() => {
      fn.apply(this, args);
      timer = null;
    }, delay);
  };
}
```

**测试用例**

```js
// 防抖：连续输入只打印一次
const input = debounce(console.log, 300);
input('a'); input('b'); input('c'); // 300ms 后只打印 "c"

// 节流：连续滚动，每 200ms 执行一次
const onScroll = throttle(() => console.log('scroll'), 200);
```

**易错点 / 追问**

- 必须返回一个新函数并用闭包保存 `timer`/`last` 状态。
- 用 `fn.apply(this, args)` 保留调用者的 `this` 和参数。
- 防抖 vs 节流：**防抖关注"最终结果"**（搜索联想、输入校验、窗口 resize 结束）；**节流关注"过程均匀"**（滚动加载、拖拽、鼠标移动）。
- 时间戳版节流首次立即执行、最后一次可能不执行；定时器版首次延迟执行、能保证最后一次——可结合两者实现"首尾都执行"。

---

### Q45. 手写 `instanceof`

**思路**：`a instanceof B` 判断 `B.prototype` 是否在 `a` 的**原型链**上。不断取 `a` 的 `__proto__`（`Object.getPrototypeOf`）向上查找，直到 `null`。

**实现**

```js
function myInstanceof(left, right) {
  if (typeof right !== 'function') {
    throw new TypeError('Right-hand side of instanceof is not callable');
  }
  if (left === null || (typeof left !== 'object' && typeof left !== 'function')) {
    return false; // 原始类型直接返回 false
  }
  let proto = Object.getPrototypeOf(left);
  const target = right.prototype;
  while (proto) {
    if (proto === target) return true;
    proto = Object.getPrototypeOf(proto);
  }
  return false;
}
```

**测试用例**

```js
console.log(myInstanceof([], Array));       // true
console.log(myInstanceof([], Object));       // true（Array 也继承 Object）
console.log(myInstanceof({}, Array));        // false
console.log(myInstanceof(1, Number));        // false（原始类型）
console.log(myInstanceof(new Date(), Date)); // true
```

**易错点 / 追问**

- 原始类型直接 `false`（`1 instanceof Number` 为 `false`，但 `new Number(1)` 为 `true`）。
- `Array instanceof Object` 为 `true`，因为原型链上也有 `Object.prototype`。
- 跨 `iframe` 会失效（不同 Realm 的构造函数不同），这也是 `Array.isArray` 存在的原因。
- `Symbol.hasInstance` 可覆盖 `instanceof` 的行为，原生 `instanceof` 内部会优先调用它。

---

### Q46. 手写柯里化（Curry）

**思路**：柯里化把多参数函数转为**一系列单参数函数**，直到参数个数满足原函数 `fn.length` 才真正执行。用闭包累积参数。

**实现（支持任意参数、满足 length 即执行）**

```js
function curry(fn) {
  return function curried(...args) {
    // 参数已足够，直接执行
    if (args.length >= fn.length) {
      return fn.apply(this, args);
    }
    // 参数不足，返回新函数继续收集
    return (...restArgs) => curried.apply(this, [...args, ...restArgs]);
  };
}
```

**测试用例**

```js
function add(a, b, c) { return a + b + c; }
const curriedAdd = curry(add);
console.log(curriedAdd(1)(2)(3)); // 6
console.log(curriedAdd(1, 2)(3)); // 6
console.log(curriedAdd(1)(2, 3)); // 6
console.log(curriedAdd(1, 2, 3)); // 6
```

**关键机制剖析**

1. 函数 `.length` 属性记录**形参个数**（不含默认值和剩余参数）。
2. 每次调用把新参数 `restArgs` 拼到已有 `args` 后面。
3. 判断 `args.length >= fn.length` 决定"执行"还是"继续收集"。

**易错点 / 追问**

- `.length` 只统计到第一个带默认值/剩余参数之前，含默认值的函数柯里化需手动传期望参数个数。
- 更通用的实现可接受一个"期望参数个数"参数（`curry(fn, arity)`），以适应可选参数场景。
- 柯里化的价值：**参数复用**、**延迟执行**、配合函数式组合 `compose`/`pipe`。
- 相关概念：**偏函数（partial）**只固定部分参数，返回接受剩余参数的函数。

---

# 第四部分：面试速答清单

| # | 问题 | 一句话答案 / 核心要点 |
|---|------|---------------------|
| 1 | `null == undefined` 结果？ | `true`（`===` 为 `false`；`null` 只等于 `undefined`） |
| 2 | `typeof null` 结果？ | `"object"`（历史 Bug，null 不是对象） |
| 3 | `NaN` 是什么类型？ | `"number"`，且 `NaN !== NaN`（用 `Number.isNaN` 判断） |
| 4 | `0.1 + 0.2 === 0.3` 吗？ | `false`（浮点数精度问题，用 `Math.abs(0.1+0.2-0.3) < Number.EPSILON`） |
| 5 | `let`/`const` 声明后可重复赋值吗？ | `let` 可，`const` 不可重新赋（但对象属性可改）；都不可重复声明 |
| 6 | `const` 声明对象可修改属性吗？ | 可，`const` 锁的是**引用**而非内容；冻结需 `Object.freeze` |
| 7 | `Promise.resolve()` 返回什么？ | 一个状态为 `fulfilled` 的 Promise（无值） |
| 8 | `async` 函数不写 `await` 会怎样？ | 返回一个 resolved 的 Promise，函数内代码仍同步执行，不阻塞 |
| 9 | TS 中 `any` 与 `unknown` 主要区别？ | `unknown` 赋值给其他类型前必须做类型窄化（类型安全） |
| 10 | TS `interface` 能合并声明吗？ | 能（同名自动合并）；`type` 不能 |
| 11 | Vue 3 与 React 响应式最大区别？ | Vue 基于 Proxy 的**细粒度依赖追踪**（数据变动只更新相关依赖）；React 基于 **setState 的组件层面重新渲染** |
| 12 | `===` vs `Object.is` 区别？ | 唯二处：`Object.is(NaN, NaN)` 为 `true`，`Object.is(0, -0)` 为 `false` |
| 13 | `map` vs `forEach` 区别？ | `map` 返回新数组；`forEach` 返回 `undefined`（只用于副作用） |
| 14 | `typeof` 能判断数组吗？ | 不能（均为 `"object"`，用 `Array.isArray`） |
| 15 | `instanceof` 跨 iframe 失效吗？ | 失效（不同 Realm 的构造函数不相等） |
| 16 | `Object.freeze` 是深度冻结吗？ | 否，是浅冻结（嵌套对象仍可变） |
| 17 | `Symbol` 属性会被 `JSON.stringify` 序列化吗？ | 不会（直接丢弃） |
| 18 | `reduce` 不传初始值空数组会怎样？ | 抛 `TypeError`（Reduce of empty array with no initial value） |
| 19 | `async/await` 错误怎么捕获？ | 用 `try/catch`（或 Promise 的 `.catch`） |
| 20 | `enum` 推荐用吗？ | 推荐 `const enum` 或 `as const` 对象/联合类型（更利于 Tree Shaking） |
| 21 | `export default` 和 `export` 区别？ | 默认导出一个（可自定义别名）；具名导出可多个，导入时需对应大括号 |
| 22 | `commonjs` 与 `esm` 导出有何不同？ | CJS 导出值拷贝；ESM 是实时绑定（live binding） |
| 23 | `call/apply/bind` 的区别？ | call/apply 立即执行；bind 返回新函数（且不立即执行） |
| 24 | 箭头函数有自己的 `this` 吗？ | 没有，继承定义时外层词法作用域的 `this`，不可被 bind 改变 |
| 25 | `let`/`const` 与 `var` 作用域区别？ | 前两者块级作用域；var 函数作用域；前两者有 TDZ |

---

## 复习建议

1. **先夯 JavaScript 核心**：作用域/闭包、this 绑定、原型链、事件循环是必考，务必能默写手写题（`new`、`bind`、`Promise.all`、防抖节流、深拷贝）。
2. **再深 TypeScript 类型**：重点掌握泛型约束、条件类型 `extends infer`、映射类型、`keyof`/`typeof`、`interface vs type`。
3. **手写题能写能改**：不光要写出代码，还要能说出边界情况（空数组、循环引用、非 Promise 值、new 调用 bind 等）。
4. **速答清单当背书**：面试开场或压力面时，快速回答上述 25 条能给面试官留下扎实印象。

如需配合 Vue 项目实战，可参考 `vue3-reactivity.md` 中的源码对照表，将上述机制落地到框架层面。




