<script setup>
import { ref } from "vue";

const props = defineProps({
  initialKeyword: { type: String, default: "" },
  results: { type: Array, default: () => [] },
  busy: { type: Boolean, default: false },
  error: { type: String, default: "" },
});
const emit = defineEmits(["search", "use", "back"]);

const query = ref(props.initialKeyword || "");

function submit() {
  const text = query.value.trim();
  if (!text || props.busy) return;
  emit("search", text);
}
</script>

<template>
  <main class="wallish-search">
    <header class="wallish-search__bar">
      <button class="wallish-search__back" type="button" @click="emit('back')">‹ 返回</button>
      <h1 class="wallish-search__title">搜索壁纸</h1>
    </header>

    <div class="wallish-search__field">
      <input
        v-model="query"
        class="wallish-search__input"
        type="text"
        placeholder="输入关键词，如 nature、city night、日本…"
        @keyup.enter="submit"
      />
      <button class="wallish-search__go" type="button" :disabled="busy" @click="submit">
        {{ busy ? "搜索中…" : "搜索" }}
      </button>
    </div>
    <p class="wallish-search__hint">关键词走 Wallhaven（需开代理）。点下面的缩略图即可设为桌面壁纸。</p>

    <div v-if="results.length" class="wallish-search__grid">
      <button
        v-for="item in results"
        :key="item.id"
        class="wallish-search__card"
        type="button"
        :disabled="busy"
        @click="emit('use', item)"
      >
        <img v-if="item.thumbUrl" class="wallish-search__thumb" :src="item.thumbUrl" alt="" />
        <span v-else class="wallish-search__thumb wallish-search__thumb--empty">无预览</span>
        <span class="wallish-search__label">{{ item.label }}</span>
      </button>
    </div>
    <p v-else-if="!busy" class="wallish-search__empty">还没有结果，输入关键词搜一下。</p>

    <p v-if="error" class="wallish-home__error">{{ error }}</p>
  </main>
</template>
