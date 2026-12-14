import { createApp } from "vue";
import App from "./App.vue";
import "./app.css";

createApp(App).mount("#app");

setTimeout(() => {
  const root = document.documentElement;
  const desk = document.querySelector(".wallish-home__desk");
  const opt = document.querySelector(".wallish-home__opt");
  const data = {
    sw: root.scrollWidth,
    cw: root.clientWidth,
    sh: root.scrollHeight,
    ch: root.clientHeight,
    desk: desk ? { w: desk.scrollWidth, cw: desk.clientWidth, gap: getComputedStyle(desk).gap } : null,
    optW: opt ? opt.getBoundingClientRect().width : null,
    optCount: document.querySelectorAll(".wallish-home__opt").length,
    lastBottom: desk ? Array.from(desk.children).reduce((m, c) => Math.max(m, c.getBoundingClientRect().bottom), 0) : null,
  };
  document.title = "RESULT:" + JSON.stringify(data);
}, 2500);
