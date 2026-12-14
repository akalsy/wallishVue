import { invoke } from "@tauri-apps/api/core";
import { reactive, watch } from "vue";

// 计数（喝水、俯卧撑、花销…）的数据都放在这里：
// metrics 是「计什么」，records 是「哪一天计了多少」，键统一用本地日期 YYYY-MM-DD。
const STORAGE_KEY = "wallishCounters";
const SAVE_DELAY = 300;

export const COLORS = ["#fca5a5", "#bae6fd", "#bbf7d0", "#fde68a", "#ddd6fe", "#fed7aa", "#f9a8d4", "#a5f3fc"];

export const state = reactive({
  loaded: false,
  loading: false,
  error: "",
  metrics: [],
  records: {},
});

const DEFAULT_METRICS = [
  { id: "money", name: "花销", unit: "元", tag: "开销", step: 10, target: 0, color: "#fca5a5" },
  { id: "water", name: "喝水", unit: "杯", tag: "健康", step: 1, target: 8, color: "#bae6fd" },
  { id: "pushup", name: "俯卧撑", unit: "个", tag: "健康", step: 10, target: 60, color: "#bbf7d0" },
];

let saveTimer = null;
let loadPromise = null;
let suppressWatch = false;

function pad2(value) {
  return String(value).padStart(2, "0");
}

// 用本地时间拼日期，别用 toISOString（会被时区推到前一天）。
export function dateKey(date) {
  return `${date.getFullYear()}-${pad2(date.getMonth() + 1)}-${pad2(date.getDate())}`;
}

export function parseDateKey(key) {
  const [year, month, day] = String(key).split("-").map(Number);
  return new Date(year || 1970, (month || 1) - 1, day || 1);
}

export function todayKey() {
  return dateKey(new Date());
}

export function shiftDay(key, amount) {
  const date = parseDateKey(key);
  date.setDate(date.getDate() + amount);
  return dateKey(date);
}

function monthKey(year, month) {
  return `${year}-${pad2(month + 1)}`;
}

function makeId() {
  return `m-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;
}

function toNumber(value, fallback) {
  const number = Number(value);
  return Number.isFinite(number) ? number : fallback;
}

function round2(value) {
  return Math.round(value * 100) / 100;
}

function normalize(raw) {
  const source = raw && typeof raw === "object" ? raw : {};
  const rawMetrics = Array.isArray(source.metrics) ? source.metrics : null;
  const metrics = (rawMetrics || DEFAULT_METRICS).map((item) => ({
    id: String(item && item.id ? item.id : makeId()),
    name: String((item && item.name) || "未命名"),
    unit: String((item && item.unit) || ""),
    tag: String((item && item.tag) || ""),
    step: Math.max(0.01, toNumber(item && item.step, 1)),
    target: Math.max(0, toNumber(item && item.target, 0)),
    color: String((item && item.color) || COLORS[0]),
  }));

  const known = new Set(metrics.map((item) => item.id));
  const records = {};
  const rawRecords = source.records && typeof source.records === "object" ? source.records : {};
  for (const [day, values] of Object.entries(rawRecords)) {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(day) || !values || typeof values !== "object") continue;
    const entry = {};
    for (const [metricId, value] of Object.entries(values)) {
      if (!known.has(metricId)) continue;
      const number = round2(toNumber(value, 0));
      if (number > 0) entry[metricId] = number;
    }
    if (Object.keys(entry).length) records[day] = entry;
  }
  return { metrics, records };
}

async function readRaw() {
  try {
    const data = await invoke("load_counters");
    if (data) return data;
  } catch (err) {
    // 浏览器里 npm run dev 时没有 Tauri 后端，退回 localStorage。
  }
  try {
    const text = window.localStorage.getItem(STORAGE_KEY);
    return text ? JSON.parse(text) : null;
  } catch (err) {
    return null;
  }
}

// 优先落到应用数据目录的 counters.json；浏览器里没有 Tauri 时退回 localStorage。
// "file"=写进文件，"cache"=只进了浏览器缓存（用开发服务器预览时才该出现）。
async function writeRaw(data) {
  try {
    await invoke("save_counters", { data });
  } catch (err) {
    try {
      window.localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
      return "cache";
    } catch (fallback) {
      throw new Error("计数没有保存");
    }
  }
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  } catch (err) {
    // 隐私模式下 localStorage 写不了没关系，文件已经是准的。
  }
  return "file";
}

async function persist() {
  if (!state.loaded) return;
  const payload = {
    version: 1,
    metrics: state.metrics.map((item) => ({ ...item })),
    records: Object.fromEntries(Object.entries(state.records).map(([day, values]) => [day, { ...values }])),
  };
  try {
    const where = await writeRaw(payload);
    state.error = where === "file" ? "" : "计数只写进了本地缓存，磁盘那份没更新";
  } catch (err) {
    state.error = "计数没有保存";
  }
}

function scheduleSave() {
  if (saveTimer) window.clearTimeout(saveTimer);
  saveTimer = window.setTimeout(() => {
    saveTimer = null;
    persist();
  }, SAVE_DELAY);
}

watch(
  () => [state.metrics, state.records],
  () => {
    if (!state.loaded || suppressWatch) return;
    scheduleSave();
  },
  { deep: true }
);

export function ensureLoaded() {
  if (!loadPromise) {
    loadPromise = (async () => {
      state.loading = true;
      const raw = await readRaw();
      const data = normalize(raw);
      suppressWatch = true;
      state.metrics = data.metrics;
      state.records = data.records;
      state.loaded = true;
      state.loading = false;
      // 等 watcher 这一轮跑完再解除屏蔽，读取本身不该触发写盘。
      window.setTimeout(() => {
        suppressWatch = false;
      }, 0);
      // 第一次打开时把默认的几个计数项落盘，之后就能直接备份/编辑数据文件。
      if (!raw) persist();
    })().catch(() => {
      state.loading = false;
      state.error = "计数数据没有读到";
    });
  }
  return loadPromise;
}

export function valueOf(metricId, day) {
  const entry = state.records[day];
  const value = entry ? Number(entry[metricId]) : 0;
  return Number.isFinite(value) ? value : 0;
}

export function setValue(metricId, day, next) {
  const value = round2(Math.max(0, toNumber(next, 0)));
  if (value <= 0) {
    const entry = state.records[day];
    if (!entry || !(metricId in entry)) return;
    delete entry[metricId];
    if (!Object.keys(entry).length) delete state.records[day];
    return;
  }
  if (!state.records[day]) state.records[day] = {};
  state.records[day][metricId] = value;
}

export function bumpValue(metricId, day, direction) {
  const metric = state.metrics.find((item) => item.id === metricId);
  const step = metric ? Math.max(0.01, toNumber(metric.step, 1)) : 1;
  setValue(metricId, day, valueOf(metricId, day) + direction * step);
}

function recordsOfMonth(year, month) {
  const prefix = `${monthKey(year, month)}-`;
  return Object.keys(state.records).filter((day) => day.startsWith(prefix));
}

export function totalsOfMonth(year, month) {
  const totals = {};
  for (const day of recordsOfMonth(year, month)) {
    for (const [metricId, value] of Object.entries(state.records[day])) {
      totals[metricId] = round2((totals[metricId] || 0) + value);
    }
  }
  return totals;
}

export function addMetric(fields) {  const metric = {
    id: makeId(),
    name: String(fields.name || "未命名").trim() || "未命名",
    unit: String(fields.unit || "").trim(),
    tag: String(fields.tag || "").trim(),
    step: Math.max(0.01, toNumber(fields.step, 1)),
    target: Math.max(0, toNumber(fields.target, 0)),
    color: fields.color || COLORS[0],
    createdAt: Date.now(),
  };
  state.metrics.push(metric);
  return metric;
}

export function updateMetric(id, patch) {
  const metric = state.metrics.find((item) => item.id === id);
  if (!metric) return;
  const next = { ...patch };
  // 输入框清空时别把步长/目标打成 0，保留原值等用户继续输入。
  if ("step" in next) {
    const raw = String(next.step ?? "").trim();
    next.step = raw ? Math.max(0.01, toNumber(raw, metric.step)) : metric.step;
  }
  if ("target" in next) {
    const raw = String(next.target ?? "").trim();
    next.target = raw ? Math.max(0, toNumber(raw, metric.target)) : metric.target;
  }
  Object.assign(metric, next);
}

export function removeMetric(id) {
  state.metrics = state.metrics.filter((item) => item.id !== id);
  for (const day of Object.keys(state.records)) {
    const entry = state.records[day];
    if (!entry || !(id in entry)) continue;
    delete entry[id];
    if (!Object.keys(entry).length) delete state.records[day];
  }
}
