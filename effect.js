// targetMap: { target: { key: Set<effect> } }
const targetMap = new Map();

// 当前正在执行的 effect
let activeEffect = null;

// 收集依赖：把当前 activeEffect 注册到 target[key] 的 dep 集合中
function track(target, key) {
  console.log('activeEffect', activeEffect)
  if (!activeEffect) return;

  let depsMap = targetMap.get(target);
  if (!depsMap) {
    targetMap.set(target, (depsMap = new Map()));
  }

  let dep = depsMap.get(key);
  if (!dep) {
    depsMap.set(key, (dep = new Set()));
  }

  dep.add(activeEffect);
}

// 触发依赖：取出 target[key] 所在的 dep 集合，逐个执行 effect
function trigger(target, key) {
  const depsMap = targetMap.get(target);
  if (!depsMap) return;

  const dep = depsMap.get(key);
  if (dep) {
    dep.forEach((fn) => fn());
  }
}

// 创建响应式代理
function reactive(target) {
  return new Proxy(target, {
    get(target, key) {
      console.log('target', target, 'key' , key)
      track(target, key);
      return Reflect.get(target, key);
    },
    set(target, key, value) {
      Reflect.set(target, key, value);
      trigger(target, key);
      return true;
    },
  });
}

// 注册一个副作用函数，立即执行一次以完成依赖收集
function effect(fn) {
  activeEffect = fn;
  fn();
  activeEffect = null;
}
 
const obj = reactive({ name: 'John', age: 30 });
let realAge = 0;

effect(() => {
  realAge = obj.age + 1;   // 读取 obj.age → track 会把这个 effect 注册到 age 的 dep
});


const obj1 = {
  fn: function () {},          // 1. 函数丢失
  u: undefined,                // 2. undefined 丢失
  sym: Symbol('s'),            // 3. Symbol 丢失
  date: new Date(),            // 4. Date 变字符串，失去方法
  reg: /abc/g,                 // 5. RegExp 变空对象 {}
  map: new Map([['k', 'v']]),  // 6. Map/Set 变空对象 {}
  nan: NaN,                    // 7. NaN/Infinity 变 null
  inf: Infinity,
};   
obj1.self = obj1;

console.log(JSON.parse(JSON.stringify(obj1)));