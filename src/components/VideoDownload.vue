<script setup>
import { invoke } from "@tauri-apps/api/core";
import { ref } from "vue";
import { errorText } from "../api.js";

const emit = defineEmits(["back"]);

const link = ref("");
const info = ref(null);
const busy = ref(false);
const error = ref("");
const saved = ref("");
const downloadingUrl = ref("");

async function resolve() {
  const target = link.value.trim();
  if (!target) {
    error.value = "先粘贴一条视频链接（X/Twitter 或 Instagram）";
    return;
  }
  busy.value = true;
  error.value = "";
  info.value = null;
  saved.value = "";
  try {
    info.value = await invoke("video_info", { link: target });
  } catch (err) {
    error.value = errorText(err, "这个链接没有解析出视频，可能是纯图片/文字贴子，或需要开着代理");
  } finally {
    busy.value = false;
  }
}

function suggestedName() {
  const rawHandle =
    (info.value && info.value.handle) ||
    (info.value && info.value.author
      ? String(info.value.author).replace(/\s+/g, "")
      : "video");
  const handle = String(rawHandle).replace(/[^A-Za-z0-9_-]/g, "");
  const m =
    link.value.match(
      /(?:instagram\.com\/(?:reel|reels|p|tv)\/([A-Za-z0-9_-]+)|status\/(\d+))/
    ) || [];
  const id = m[1] || m[2] || String(Date.now());
  return `${handle}-${id}`;
}

async function download(variant) {
  downloadingUrl.value = variant.url;
  error.value = "";
  saved.value = "";
  try {
    const path = await invoke("video_download", {
      url: variant.url,
      fileName: suggestedName(),
    });
    saved.value = path;
  } catch (err) {
    error.value = errorText(err, "没有下载成功");
  } finally {
    downloadingUrl.value = "";
  }
}
</script>

<template>
  <main class="wallish-video">
    <div class="wallish-video__bar">
      <button class="wallish-video__back" type="button" @click="emit('back')">‹ 返回</button>
      <h1 class="wallish-video__title">下载视频</h1>
    </div>
    <div class="wallish-video__panel">
      <form class="wallish-video__search" @submit.prevent="resolve()">
        <input
          v-model="link"
          class="wallish-video__field"
          type="text"
          placeholder="粘贴 X/Twitter 或 Instagram 视频链接"
          autocomplete="off"
          spellcheck="false"
        />
        <button class="wallish-video__go" type="submit" :disabled="busy">
          {{ busy ? "解析中…" : "解析" }}
        </button>
      </form>

      <p v-if="error" class="wallish-home__error">{{ error }}</p>

      <article v-if="info" class="wallish-video__card">
        <img
          v-if="info.thumbnail"
          class="wallish-video__thumb"
          :src="info.thumbnail"
          :alt="info.text"
        />
        <div class="wallish-video__meta">
          <h2 class="wallish-video__author">{{ info.author }} @{{ info.handle }}</h2>
          <p class="wallish-video__text">{{ info.text || "（没有文字）" }}</p>
        </div>
        <div class="wallish-video__variants">
          <p class="wallish-video__label">画质</p>
          <button
            v-for="(variant, index) in info.variants"
            :key="index"
            class="wallish-video__variant"
            :class="{ 'wallish-video__variant--busy': downloadingUrl === variant.url }"
            type="button"
            @click="download(variant)"
          >
            {{ variant.label }}
            <span v-if="downloadingUrl === variant.url">下载中…</span>
          </button>
        </div>
        <p v-if="saved" class="wallish-video__saved">已保存：{{ saved }}</p>
      </article>
    </div>
    <p v-if="!info && !error" class="wallish-video__hint">
      把链接粘贴进来点“解析”，再选画质下载。X 需开着代理；Instagram 需本机已装 yt-dlp。
    </p>
  </main>
</template>
