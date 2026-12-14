<script setup>
import { computed, nextTick, ref } from "vue";
import {
  state,
  COLORS,
  addMetric,
  bumpValue,
  dateKey,
  ensureLoaded,
  parseDateKey,
  removeMetric,
  setValue,
  shiftDay,
  todayKey,
  totalsOfMonth,
  updateMetric,
  valueOf,
} from "../counters.js";

const emit = defineEmits(["back"]);

const WEEKDAYS = ["一", "二", "三", "四", "五", "六", "日"];
const WEEKDAY_NAMES = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];

const today = todayKey();
const day = ref(today);
const cursor = ref(monthOf(today));
const activeTag = ref("all");
const manage = ref(false);
const editing = ref({ id: "", text: "" });
const confirmId = ref("");
const newOpen = ref(false);
const newDraft = ref(emptyDraft());
const inputs = ref({});

ensureLoaded();

function monthOf(key) {
  const date = parseDateKey(key);
  return { year: date.getFullYear(), month: date.getMonth() };
}

function emptyDraft() {
  return { name: "", unit: "", tag: "", step: 1, target: 0, color: COLORS[0] };
}

function fmt(value) {
  const number = Number(value);
  if (!Number.isFinite(number)) return "0";
  return String(Math.round(number * 100) / 100);
}

const tagList = computed(() => {
  const seen = [];
  for (const metric of state.metrics) {
    const tag = (metric.tag || "").trim();
    if (tag && !seen.includes(tag)) seen.push(tag);
  }
  return seen;
});

const visibleMetrics = computed(() =>
  activeTag.value === "all"
    ? state.metrics
    : state.metrics.filter((metric) => (metric.tag || "").trim() === activeTag.value)
);

const dayLabel = computed(() => {
  const date = parseDateKey(day.value);
  const prefix = day.value === today ? "今天 · " : "";
  return `${prefix}${date.getMonth() + 1} 月 ${date.getDate()} 日 ${WEEKDAY_NAMES[date.getDay()]}`;
});

const dayCount = computed(() =>
  state.metrics.reduce((sum, metric) => (valueOf(metric.id, day.value) > 0 ? sum + 1 : sum), 0)
);

const cursorLabel = computed(() => `${cursor.value.year} 年 ${cursor.value.month + 1} 月`);

const cells = computed(() => {
  const { year, month } = cursor.value;
  const first = new Date(year, month, 1);
  const offset = (first.getDay() + 6) % 7;
  const total = new Date(year, month + 1, 0).getDate();
  const list = Array.from({ length: offset }, () => null);
  for (let index = 1; index <= total; index += 1) {
    const key = dateKey(new Date(year, month, index));
    list.push({
      key,
      num: index,
      dots: state.metrics
        .filter((metric) => valueOf(metric.id, key) > 0)
        .map((metric) => metric.color)
        .slice(0, 4),
      selected: key === day.value,
      isToday: key === today,
    });
  }
  return list;
});

const monthRows = computed(() => {
  const totals = totalsOfMonth(cursor.value.year, cursor.value.month);
  return state.metrics
    .filter((metric) => (totals[metric.id] || 0) > 0)
    .filter((metric) => activeTag.value === "all" || (metric.tag || "").trim() === activeTag.value)
    .map((metric) => ({ metric, total: totals[metric.id] }));
});

function percent(metric) {
  const target = Number(metric.target) || 0;
  if (target <= 0) return 0;
  return Math.min(100, Math.round((valueOf(metric.id, day.value) / target) * 100));
}

function chooseDay(key) {
  if (!key) return;
  day.value = key;
  cursor.value = monthOf(key);
  cancelEdit();
}

function stepDay(amount) {
  chooseDay(shiftDay(day.value, amount));
}

function stepMonth(amount) {
  const date = new Date(cursor.value.year, cursor.value.month + amount, 1);
  cursor.value = { year: date.getFullYear(), month: date.getMonth() };
}

function startEdit(metric) {
  editing.value = { id: metric.id, text: valueOf(metric.id, day.value) ? fmt(valueOf(metric.id, day.value)) : "" };
  nextTick(() => {
    const input = inputs.value[metric.id];
    if (input) {
      input.focus();
      input.select();
    }
  });
}

function cancelEdit() {
  editing.value = { id: "", text: "" };
}

function commitEdit() {
  const { id, text } = editing.value;
  if (!id) return;
  const raw = String(text).trim();
  editing.value = { id: "", text: "" };
  if (!raw) {
    setValue(id, day.value, 0);
    return;
  }
  const number = Number(raw);
  if (Number.isFinite(number)) setValue(id, day.value, number);
}

function submitNew() {
  const draft = newDraft.value;
  if (!String(draft.name || "").trim()) return;
  addMetric(draft);
  newDraft.value = emptyDraft();
  newOpen.value = false;
}

function doRemove(id) {
  removeMetric(id);
  confirmId.value = "";
  if (editing.value.id === id) cancelEdit();
}
</script>

<template>
  <main class="wallish-counter">
    <header class="wallish-counter__bar">
      <button class="wallish-counter__back" type="button" @click="emit('back')">‹ 返回</button>
      <h1 class="wallish-counter__title">计数</h1>
      <button
        class="wallish-counter__manage"
        :class="{ 'wallish-counter__manage--on': manage }"
        type="button"
        @click="manage = !manage; confirmId = ''"
      >
        {{ manage ? "完成" : "管理" }}
      </button>
    </header>

    <section class="wallish-counter__daybar">
      <button class="wallish-counter__arrow" type="button" title="前一天" @click="stepDay(-1)">‹</button>
      <div class="wallish-counter__daymain">
        <p class="wallish-counter__daylabel">{{ dayLabel }}</p>
        <input
          class="wallish-counter__dateinput"
          type="date"
          :value="day"
          @change="chooseDay($event.target.value)"
        />
      </div>
      <button class="wallish-counter__arrow" type="button" title="后一天" @click="stepDay(1)">›</button>
      <button class="wallish-counter__today" type="button" :disabled="day === today" @click="chooseDay(today)">今天</button>
    </section>

    <div class="wallish-counter__tags">
      <button
        class="wallish-counter__chipbtn"
        :class="{ 'wallish-counter__chipbtn--on': activeTag === 'all' }"
        type="button"
        @click="activeTag = 'all'"
      >
        全部 {{ state.metrics.length }}
      </button>
      <button
        v-for="tag in tagList"
        :key="tag"
        class="wallish-counter__chipbtn"
        :class="{ 'wallish-counter__chipbtn--on': activeTag === tag }"
        type="button"
        @click="activeTag = tag"
      >
        {{ tag }}
      </button>
    </div>

    <p v-if="state.loading" class="wallish-counter__status">正在读计数…</p>
    <p v-if="state.error" class="wallish-home__error">{{ state.error }}</p>

    <section class="wallish-counter__grid">
      <article
        v-for="metric in visibleMetrics"
        :key="metric.id"
        class="wallish-counter__card"
        :style="{ '--tint': metric.color }"
      >
        <header class="wallish-counter__cardhead">
          <span class="wallish-counter__name">{{ metric.name || "未命名" }}</span>
          <span v-if="metric.tag" class="wallish-counter__chip">{{ metric.tag }}</span>
        </header>

        <template v-if="!manage">
          <div class="wallish-counter__figure">
            <div v-if="editing.id === metric.id" class="wallish-counter__editrow">
              <input
                :ref="(el) => (inputs[metric.id] = el)"
                v-model="editing.text"
                class="wallish-counter__numinput"
                type="text"
                inputmode="decimal"
                @keyup.enter="commitEdit"
                @keyup.esc="cancelEdit"
                @blur="commitEdit"
              />
              <span class="wallish-counter__unit">{{ metric.unit }}</span>
            </div>
            <button
              v-else
              class="wallish-counter__value"
              type="button"
              title="点一下直接改数字"
              @click="startEdit(metric)"
            >
              <span class="wallish-counter__number">{{ fmt(valueOf(metric.id, day)) }}</span>
              <span class="wallish-counter__unit">{{ metric.unit }}</span>
            </button>
            <p v-if="metric.target > 0" class="wallish-counter__goal">
              目标 {{ fmt(metric.target) }} {{ metric.unit }}
            </p>
          </div>

          <div v-if="metric.target > 0" class="wallish-counter__track">
            <span
              class="wallish-counter__fill"
              :style="{ width: `${percent(metric)}%`, background: metric.color }"
            />
          </div>

          <div class="wallish-counter__controls">
            <button class="wallish-counter__step" type="button" @click="bumpValue(metric.id, day, -1)">
              −{{ fmt(metric.step) }}
            </button>
            <button
              class="wallish-counter__step wallish-counter__step--plus"
              type="button"
              @click="bumpValue(metric.id, day, 1)"
            >
              +{{ fmt(metric.step) }}
            </button>
          </div>
        </template>

        <div v-else class="wallish-counter__fields">
          <label class="wallish-counter__field">
            <span>名称</span>
            <input :value="metric.name" @input="updateMetric(metric.id, { name: $event.target.value })" />
          </label>
          <label class="wallish-counter__field">
            <span>单位</span>
            <input
              :value="metric.unit"
              placeholder="杯 / 元 / 个"
              @input="updateMetric(metric.id, { unit: $event.target.value })"
            />
          </label>
          <label class="wallish-counter__field">
            <span>标签</span>
            <input
              :value="metric.tag"
              list="wallish-counter-tags"
              placeholder="健康 / 开销"
              @input="updateMetric(metric.id, { tag: $event.target.value })"
            />
          </label>
          <label class="wallish-counter__field">
            <span>每次加减</span>
            <input
              type="number"
              min="0.01"
              step="any"
              :value="metric.step"
              @input="updateMetric(metric.id, { step: $event.target.value })"
            />
          </label>
          <label class="wallish-counter__field">
            <span>每日目标</span>
            <input
              type="number"
              min="0"
              step="any"
              :value="metric.target"
              @input="updateMetric(metric.id, { target: $event.target.value })"
            />
          </label>
          <div class="wallish-counter__swatches">
            <button
              v-for="color in COLORS"
              :key="color"
              class="wallish-counter__swatch"
              :class="{ 'wallish-counter__swatch--on': metric.color === color }"
              type="button"
              :style="{ background: color }"
              @click="updateMetric(metric.id, { color })"
            />
          </div>
          <button
            v-if="confirmId !== metric.id"
            class="wallish-counter__del"
            type="button"
            @click="confirmId = metric.id"
          >
            删除这个计数项
          </button>
          <button
            v-else
            class="wallish-counter__del wallish-counter__del--sure"
            type="button"
            @click="doRemove(metric.id)"
          >
            再点一次，连同历史一起删除
          </button>
        </div>
      </article>

      <article v-if="manage" class="wallish-counter__card wallish-counter__card--new">
        <template v-if="!newOpen">
          <button class="wallish-counter__addbtn" type="button" @click="newOpen = true">＋ 新建计数项</button>
          <p class="wallish-counter__hint">像「喝咖啡」「冥想分钟数」都可以自己加。</p>
        </template>
        <div v-else class="wallish-counter__fields">
          <label class="wallish-counter__field">
            <span>名称</span>
            <input v-model="newDraft.name" placeholder="喝水" @keyup.enter="submitNew" />
          </label>
          <label class="wallish-counter__field">
            <span>单位</span>
            <input v-model="newDraft.unit" placeholder="杯" />
          </label>
          <label class="wallish-counter__field">
            <span>标签</span>
            <input v-model="newDraft.tag" list="wallish-counter-tags" placeholder="健康 / 开销" />
          </label>
          <label class="wallish-counter__field">
            <span>每次加减</span>
            <input v-model="newDraft.step" type="number" min="0.01" step="any" />
          </label>
          <label class="wallish-counter__field">
            <span>每日目标</span>
            <input v-model="newDraft.target" type="number" min="0" step="any" />
          </label>
          <div class="wallish-counter__swatches">
            <button
              v-for="color in COLORS"
              :key="color"
              class="wallish-counter__swatch"
              :class="{ 'wallish-counter__swatch--on': newDraft.color === color }"
              type="button"
              :style="{ background: color }"
              @click="newDraft.color = color"
            />
          </div>
          <div class="wallish-counter__newactions">
            <button class="wallish-counter__save" type="button" @click="submitNew">添加</button>
            <button class="wallish-counter__cancel" type="button" @click="newOpen = false; newDraft = emptyDraft()">
              取消
            </button>
          </div>
        </div>
      </article>
    </section>

    <p v-if="!state.loading && !visibleMetrics.length && !manage" class="wallish-counter__status">
      这个标签下还没有计数项，点右上角「管理」新建一个。
    </p>
    <p v-else-if="!state.loading && state.metrics.length" class="wallish-counter__status">
      {{ day === today ? "今天" : "这天" }}已记 {{ dayCount }} 项 · 点大数字可以直接改
    </p>

    <section class="wallish-counter__calendar">
      <header class="wallish-counter__calhead">
        <button class="wallish-counter__arrow" type="button" @click="stepMonth(-1)">‹</button>
        <p class="wallish-counter__callabel">{{ cursorLabel }}</p>
        <button class="wallish-counter__arrow" type="button" @click="stepMonth(1)">›</button>
      </header>
      <div class="wallish-counter__week">
        <span v-for="week in WEEKDAYS" :key="week">{{ week }}</span>
      </div>
      <div class="wallish-counter__cells">
        <template v-for="(cell, index) in cells" :key="cell ? cell.key : `blank-${index}`">
          <button
            v-if="cell"
            class="wallish-counter__cell"
            :class="{
              'wallish-counter__cell--on': cell.selected,
              'wallish-counter__cell--today': cell.isToday,
              'wallish-counter__cell--data': cell.dots.length,
            }"
            type="button"
            @click="chooseDay(cell.key)"
          >
            <span class="wallish-counter__cellnum">{{ cell.num }}</span>
            <span class="wallish-counter__dots">
              <i v-for="(color, dot) in cell.dots" :key="dot" :style="{ background: color }" />
            </span>
          </button>
          <span v-else class="wallish-counter__cell wallish-counter__cell--blank" />
        </template>
      </div>
      <p class="wallish-counter__calhint">小色点=那天有记录，点一下就能查看、修改当天的数量。</p>

      <div v-if="monthRows.length" class="wallish-counter__summary">
        <p class="wallish-counter__sumtitle">{{ cursorLabel }} 合计</p>
        <ul class="wallish-counter__sumlist">
          <li v-for="row in monthRows" :key="row.metric.id">
            <span class="wallish-counter__sumdot" :style="{ background: row.metric.color }" />
            <span class="wallish-counter__sumname">{{ row.metric.name || "未命名" }}</span>
            <span class="wallish-counter__sumvalue">{{ fmt(row.total) }} {{ row.metric.unit }}</span>
          </li>
        </ul>
      </div>
    </section>

    <datalist id="wallish-counter-tags">
      <option v-for="tag in tagList" :key="tag" :value="tag" />
    </datalist>
  </main>
</template>
