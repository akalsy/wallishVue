# 前端 CI/CD 与 Nginx 面试题详解

> 面向中高级前端岗位，覆盖 **CI/CD 流水线设计、常用工具、部署发布策略** 以及 **Nginx 反向代理、静态托管、路由/跨域/缓存/负载均衡** 等工程化高频面试题。每题按「核心结论 → 原理解析 → 配置/代码示例 → 追问」组织，文末附完整实战配置与速答清单。

---

## 目录

- [第一部分：CI/CD](#第一部分cicd)
  - [1. 什么是 CI / CD？三者区别](#1-什么是-ci--cd三者区别)
  - [2. 一条标准的前端 CI/CD 流水线包含哪些环节](#2-一条标准的前端-cicd-流水线包含哪些环节)
  - [3. 常用 CI/CD 工具有哪些](#3-常用-cicd-工具有哪些)
  - [4. GitHub Actions 怎么写前端流水线](#4-github-actions-怎么写前端流水线)
  - [5. GitLab CI 怎么写前端流水线](#5-gitlab-ci-怎么写前端流水线)
  - [6. Jenkins 前端流水线怎么做](#6-jenkins-前端流水线怎么做)
  - [7. 前端质量门禁如何设计](#7-前端质量门禁如何设计)
  - [8. 前端常见的部署方式](#8-前端常见的部署方式)
  - [9. 多环境与配置管理](#9-多环境与配置管理)
  - [10. 发布策略：蓝绿 / 灰度 / 滚动 / 金丝雀](#10-发布策略蓝绿--灰度--滚动--金丝雀)
  - [11. 构建缓存与制品管理](#11-构建缓存与制品管理)
  - [12. 版本回滚怎么做](#12-版本回滚怎么做)
  - [13. 前端安全与密钥管理](#13-前端安全与密钥管理)
- [第二部分：Nginx](#第二部分nginx)
  - [14. Nginx 是什么？有哪些作用](#14-nginx-是什么有哪些作用)
  - [15. 正向代理与反向代理的区别](#15-正向代理与反向代理的区别)
  - [16. Nginx 为什么高并发能力强](#16-nginx-为什么高并发能力强)
  - [17. location 匹配规则与优先级](#17-location-匹配规则与优先级)
  - [18. 前端 history 路由刷新 404 怎么解决](#18-前端-history-路由刷新-404-怎么解决)
  - [19. 用 Nginx 反向代理解决跨域](#19-用-nginx-反向代理解决跨域)
  - [20. Nginx 静态资源缓存与 gzip 配置](#20-nginx-静态资源缓存与-gzip-配置)
  - [21. rewrite 与 if 的用法](#21-rewrite-与-if-的用法)
  - [22. Nginx 负载均衡策略](#22-nginx-负载均衡策略)
  - [23. HTTPS / SSL 配置](#23-https--ssl-配置)
  - [24. 限流与性能优化](#24-限流与性能优化)
  - [25. Nginx 常见部署坑](#25-nginx-常见部署坑)
- [第三部分：实战配置](#第三部分实战配置)
- [第四部分：面试速答清单](#第四部分面试速答清单)

---

# 第一部分：CI/CD

## 1. 什么是 CI / CD？三者区别

**核心结论**：

- **CI（Continuous Integration，持续集成）**：开发者频繁（如每次 push）把代码合并到主干，并**自动**执行安装依赖、lint、单元测试、构建，尽早发现集成问题。
- **CD（Continuous Delivery，持续交付）**：在 CI 基础上，自动把构建产物准备好并可一键发布到类生产环境，**部署动作仍需人工点一下**。
- **CD（Continuous Deployment，持续部署）**：在持续交付之上，**自动**把通过测试的产物直接部署到生产，全程无需人工干预。

| 维度 | CI | 持续交付 | 持续部署 |
|------|----|---------|---------|
| 自动化程度 | 集成自动化 | 构建/测试自动化，**发布需人工** | **全自动到生产** |
| 代码始终可发布 | ✅ | ✅ | ✅ |
| 人工审批 | 无（开发阶段） | 生产发布需审批 | 无 |
| 风险 | 低 | 中 | 较高（依赖强测试保护） |

**一句话**：CI 是「保证代码能合、能过测试」，CD 是「保证能快速、可靠地发布上线」，持续交付到持续部署的差别是「生产发布那一步是否需要人工确认」。

**追问：为什么前端也需要 CI/CD？**
前端虽不像后端打包成可执行服务，但同样有构建、产物、部署、多环境、CDN 缓存等问题；CI/CD 能保证「每次提交都经过统一构建与校验、产出一致、可快速回滚」，减少「本地能跑线上炸」「手动发布易出错」的问题。

---

## 2. 一条标准的前端 CI/CD 流水线包含哪些环节

```text
代码提交 (git push / merge request)
   │
   ▼
① 触发（push / tag / MR / 定时）
   ▼
② 环境准备（检出代码、安装 Node、缓存依赖）
   ▼
③ 安装依赖（npm ci / pnpm install）
   ▼
④ 代码检查（ESLint / Stylelint / TypeScript 类型检查）
   ▼
⑤ 单元测试（Jest / Vitest）+ 覆盖率
   ▼
⑥ 构建（vite build / vue-cli-service build / webpack build）
   ▼
⑦ 产物处理（上传制品 / Docker 镜像 / 推送 CDN）
   ▼
⑧ 部署（测试环境自动、生产环境审批后）
   ▼
⑨ 通知（企微 / 钉钉 / 邮件）
```

关键原则：

- **依赖用锁文件锁定**，`npm ci` 严格按 `package-lock.json` 安装，保证产物确定性。
- **质量门禁前置**：lint/类型/测试不通过直接 fail，不产出产物、不部署。
- **同一份产物多环境复用**（通过环境变量或运行时配置区分），而非「不同环境各构建一次」，避免差异。

---

## 3. 常用 CI/CD 工具有哪些

| 工具 | 类型 | 特点 |
|------|------|------|
| **GitHub Actions** | SaaS | 与 GitHub 深度集成、Marketplace 生态丰富、YAML 配置、免费额度 |
| **GitLab CI/CD** | SaaS / 自建 | `.gitlab-ci.yml`、内置 Registry/Runner、一体化 DevOps |
| **Jenkins** | 自建 | 最老牌、插件生态最强、灵活但需自行维护、Jenkinsfile Pipeline |
| **CircleCI** | SaaS | 云原生、配置简洁、缓存快 |
| **Travis CI** | SaaS | 老牌，开源项目友好，近年使用下降 |
| **Drone** | 自建（容器原生） | 基于 Docker 的轻量流水线 |
| **Argo CD / Flux** | K8s（GitOps） | 面向 Kubernetes 的声明式持续部署 |

**追问：GitHub Actions 和 Jenkins 怎么选？**
- 代码托管在 GitHub、追求开箱即用 → **GitHub Actions**（无需维护 runner，生态好）。
- 内网、需要极强定制/复杂门禁、已有 Jenkins 沉淀 → **Jenkins**。
- 代码在 GitLab、想要一体化 DevOps（代码+CI+Registry）→ **GitLab CI**。

---

## 4. GitHub Actions 怎么写前端流水线

核心概念：**Workflow（`.github/workflows/*.yml`）→ Job → Step（run / uses action）**，由事件（`on`）触发，可跨 Job 传递 artifacts。

`.github/workflows/deploy.yml`：

```yaml
name: Build & Deploy

# 触发时机：push 到 main，或打 tag
on:
  push:
    branches: [main]
  workflow_dispatch: {}   # 支持手动触发

jobs:
  build-and-deploy:
    runs-on: ubuntu-latest

    steps:
      - name: Checkout
        uses: actions/checkout@v4

      - name: Setup Node
        uses: actions/setup-node@v4
        with:
          node-version: 20
          cache: npm          # 自动缓存 npm 依赖

      - name: Install
        run: npm ci           # 严格按 lock 文件安装

      - name: Lint
        run: npm run lint

      - name: Type Check
        run: npm run type-check

      - name: Unit Test
        run: npm run test:unit -- --ci

      - name: Build
        run: npm run build
        env:
          VITE_API_BASE: /api

      - name: Upload Artifact
        uses: actions/upload-artifact@v4
        with:
          name: dist
          path: dist

      # 部署到服务器（示例：通过 rsync + ssh）
      - name: Deploy via Rsync
        if: github.ref == 'refs/heads/main'
        env:
          SSH_KEY: ${{ secrets.SSH_PRIVATE_KEY }}
        run: |
          mkdir -p ~/.ssh
          echo "$SSH_KEY" > ~/.ssh/id_rsa
          chmod 600 ~/.ssh/id_rsa
          ssh-keyscan -H ${{ secrets.HOST }} >> ~/.ssh/known_hosts
          rsync -avz --delete dist/ ${{ secrets.USER }}@${{ secrets.HOST }}:/var/www/app/
```

**要点**

- `secrets.*` 存放密钥（SSH、Token），不入库。
- `actions/setup-node` 的 `cache: npm` 自动做依赖缓存，显著加速。
- `if:` 控制「仅 main 分支才部署生产」。
- 多 Job 用 `needs` 编排依赖，用 `upload-artifact` / `download-artifact` 传递产物。

---

## 5. GitLab CI 怎么写前端流水线

`.gitlab-ci.yml`：

```yaml
stages:
  - install
  - test
  - build
  - deploy

# 缓存 node_modules 加速后续阶段
cache:
  key:
    files:
      - package-lock.json
  paths:
    - node_modules/

install:
  stage: install
  image: node:20
  script:
    - npm ci

lint:
  stage: test
  image: node:20
  script:
    - npm run lint
    - npm run type-check

test:
  stage: test
  image: node:20
  script:
    - npm run test:unit

build:
  stage: build
  image: node:20
  script:
    - npm run build
  artifacts:
    paths:
      - dist/

deploy_prod:
  stage: deploy
  image: alpine
  script:
    - apk add rsync openssh-client
    - rsync -avz --delete dist/ $DEPLOY_USER@$DEPLOY_HOST:$DEPLOY_PATH
  only:
    - main
  when: manual        # 生产部署手动触发（持续交付）
  environment:
    name: production
```

**要点**：`cache` 用 `package-lock.json` 的 hash 作 key，依赖变更才失效；`artifacts` 在阶段间传递 `dist/`；`when: manual` 实现生产「一键发布」。

---

## 6. Jenkins 前端流水线怎么做

用 **Jenkinsfile（Declarative Pipeline）** 描述：

```groovy
pipeline {
  agent any

  environment {
    NODE_VERSION = '20'
  }

  stages {
    stage('Checkout') {
      steps { checkout scm }
    }
    stage('Install') {
      steps {
        sh 'node -v'
        sh 'npm ci'
      }
    }
    stage('Lint & Test') {
      steps {
        sh 'npm run lint'
        sh 'npm run test:unit'
      }
    }
    stage('Build') {
      steps {
        sh 'npm run build'
      }
    }
    stage('Deploy') {
      when { branch 'main' }
      steps {
        sh '''
          rsync -avz --delete dist/ deploy@host:/var/www/app/
        '''
      }
    }
  }

  post {
    success { echo 'Pipeline succeeded' }
    failure { echo 'Pipeline failed' }
    always  { cleanWs() }
  }
}
```

**要点**：Jenkins 需自行安装/维护 Runner（Agent），插件装 Node 环境；`post` 做收尾；生产部署可加 `input` 步骤做人工审批。

---

## 7. 前端质量门禁如何设计

**核心结论**：门禁（Quality Gate）是流水线里「不达标就拦截」的检查点，保证进入构建/部署的代码是合格的。

| 门禁项 | 工具 | 通过标准 |
|--------|------|----------|
| 代码规范 | ESLint / Stylelint | 0 error |
| 类型检查 | `tsc --noEmit` / `vue-tsc` | 0 type error |
| 单元测试 | Vitest / Jest | 全绿 + 覆盖率阈值 |
| 提交规范 | commitlint / husky | commit message 合规 |
| 构建成功 | build | 产物生成无报错 |
| 体积限制 | size-limit / bundlesize | 不超预算 |
| 安全审计 | `npm audit` / Snyk | 无高危漏洞 |

**分层落地**：

- **本地（pre-commit / pre-push）**：husky + lint-staged，只检查改动文件，快。
- **CI 阶段**：全量 lint + 类型 + 单测 + 构建，是「最后一道防线」，本地可绕过但 CI 不可绕过。

追问：`lint-staged` 的作用？
只对 `git add` 的暂存文件跑 lint/格式化，避免每次全量检查拖慢提交。

---

## 8. 前端常见的部署方式

| 方式 | 说明 | 适用 |
|------|------|------|
| **静态托管** | Vercel / Netlify / GitHub Pages / 对象存储（OSS/COS）+ CDN | 纯静态 SPA |
| **Nginx 托管** | 把 `dist/` 放服务器，Nginx 提供静态服务 + 反向代理后端 | 自建、需精细控制 |
| **Docker + Nginx** | 构建产物打进 Nginx 镜像，容器化部署 | 标准化、易扩容 |
| **K8s** | 容器编排，滚动/灰度发布、弹性伸缩 | 中大型、多服务 |
| **CDN 全量** | 产物推送到 CDN，源站仅做兜底 | 高并发静态资源 |

**追问：为什么常见「Docker + Nginx」部署前端？**
把「Nginx 配置 + 构建产物」打成镜像，环境一致、可版本化、可水平扩容；配合 K8s 做滚动更新与回滚，标准化程度高。

```dockerfile
# 多阶段构建：node 构建 → nginx 托管
FROM node:20-alpine AS build
WORKDIR /app
COPY package*.json ./
RUN npm ci
COPY . .
RUN npm run build

FROM nginx:alpine
COPY --from=build /app/dist /usr/share/nginx/html
COPY nginx.conf /etc/nginx/conf.d/default.conf
EXPOSE 80
CMD ["nginx", "-g", "daemon off;"]
```

---

## 9. 多环境与配置管理

**核心结论**：通常分为 **开发（dev）/ 测试（test/staging）/ 生产（prod）** 多套环境，配置随环境不同。

两种主流做法：

1. **构建时注入（环境变量）**：`import.meta.env.VITE_API_BASE`（Vite）/ `process.env.VUE_APP_*`（Vue CLI），按 `.env.dev` / `.env.prod` 构建出不同产物。
2. **运行时配置（推荐用于多环境同产物）**：构建产物不含环境信息，部署后用 `config.js` / 接口动态读取，实现「一份产物跑多环境」。

```html
<!-- public/config.js：部署后可改，无需重新构建 -->
<script src="/config.js"></script>
```

```js
// 运行时读取
window.__APP_CONFIG__ = { apiBase: '/api', env: 'prod' }
```

追问：构建时注入 vs 运行时配置的取舍？
构建时注入简单直观，但每个环境都要单独构建、产物不一致；运行时配置可「一次构建、多处部署」，更适合容器化/多环境，但需注意 config 的缓存与加载时机。

---

## 10. 发布策略：蓝绿 / 灰度 / 滚动 / 金丝雀

| 策略 | 原理 | 优点 | 缺点 |
|------|------|------|------|
| **蓝绿部署** | 两套环境（蓝=旧、绿=新），切换流量到绿；出问题切回蓝 | 切换快、回滚秒级 | 需要双倍资源 |
| **灰度/金丝雀** | 先让一小部分用户（如 5%）走新版本，观察无异常再逐步放量 | 风险可控 | 需流量路由（按用户/IP/比例） |
| **滚动发布** | 分批替换实例（一批批更新） | 资源占用少、平滑 | 发布期间新旧共存，需兼容 |
| **AB 测试** | 按用户分组走不同版本，比较业务指标 | 数据驱动决策 | 偏业务实验，非纯发布 |

**追问：前端怎么做灰度？**
- **Nginx / 网关层**按 cookie、IP、header、随机比例分流到不同目录/集群。
- **CDN 层**按地域/比例下发不同版本。
- **JS 层**：入口加载不同 bundle（如通过开关决定加载 `app.v1.js` / `app.v2.js`）。
- **功能开关（Feature Flag）**：代码一次性上线，通过配置动态开启/关闭功能，最灵活。

---

## 11. 构建缓存与制品管理

**构建缓存**（加速 CI）：

- 缓存 `node_modules` / 包管理器缓存目录（npm/pnpm/yarn store）。
- 缓存构建中间产物（如 Webpack 5 `cache: { type: 'filesystem' }`、Vite 的 `node_modules/.vite`）。
- 缓存 key 用锁文件 hash，依赖不变则命中。

**制品管理**（Artifact）：

- 构建产物（`dist` 压缩包、Docker 镜像）作为**不可变制品**存储，带版本号/tag。
- 部署时**只部署制品、不重新构建**，保证「测试过的产物 = 上线的产物」。
- 常见仓库：Nexus、Harbor（镜像）、对象存储、GitHub/GitLab Packages。

追问：为什么强调「制品不可变 + 只部署不重建」？
避免「构建环境差异」导致线上产物与测试不一致（经典的「测试通过线上出错」）；同时回滚只需切换到旧制品，快速可靠。

---

## 12. 版本回滚怎么做

**核心结论**：回滚要**快、可靠、可追溯**，依赖「制品版本化 + 部署脚本/平台能力」。

常见方式：

1. **制品回滚**：保留历史制品（如 `app-1.2.0.tar.gz` / 镜像 tag），回滚 = 重新部署上一版制品。
2. **软链切换**（Nginx 常用）：`current -> releases/2024xxxx`，回滚 = 把软链指回上一个 release 目录，秒级生效。
3. **蓝绿切换**：流量切回旧环境。
4. **Git 回滚 + 重新部署**：切回上一个小版本 tag 重新构建部署（较慢，非首选）。
5. **K8s**：`kubectl rollout undo` 一条命令回滚到上一个 ReplicaSet。

```bash
# 软链方式的典型目录结构
/var/www/app/
  releases/
    20240101120000/
    20240102180000/   # 当前
  current -> releases/20240102180000
# 回滚只需：ln -sfn releases/20240101120000 current
```

追问：前端回滚要注意什么？
**CDN/浏览器缓存**：产物用 contenthash，`index.html` 不缓存（或短缓存），这样回滚后用户能立即拿到旧版 HTML 和对应旧 hash 资源，不会被缓存卡住。

---

## 13. 前端安全与密钥管理

- **密钥不入库**：CI 中用平台密钥管理（GitHub `secrets`、GitLab CI/CD Variables、Jenkins Credentials）注入。
- **前端无秘密**：任何打包进前端代码的变量都会暴露，敏感信息必须留在后端；前端 `env` 只放公开配置。
- **最小权限**：部署账号只授予目标目录/仓库权限，用 SSH key 而非密码。
- **依赖安全**：`npm audit` / Snyk / Dependabot 定期扫描漏洞。
- **CSP**：配置 Content-Security-Policy 防止 XSS 注入脚本。
- **审计与追溯**：每次部署记录「谁、何时、哪个 commit/制品」，支持溯源。

---

# 第二部分：Nginx

## 14. Nginx 是什么？有哪些作用

**核心结论**：Nginx 是高性能的 **HTTP 服务器 / 反向代理服务器**，以「事件驱动 + 异步非阻塞 + 多进程」著称，特点是**高并发、低内存、稳定**。

主要作用：

1. **静态资源服务**：托管 HTML/CSS/JS/图片，配合缓存与 gzip。
2. **反向代理**：把请求转发给后端服务（Node/Java/Go），隐藏真实服务器。
3. **负载均衡**：把流量分发到多个后端实例。
4. **API 网关 / 统一入口**：路由、跨域、鉴权、限流、SSL 终结。
5. **HTTPS 终结**：集中处理 SSL 证书。
6. **动静分离**：静态走 Nginx/CDN，动态走后端。

对前端而言，Nginx 几乎是「部署必备」：托管 SPA、解决 history 路由、跨域代理、静态缓存、gzip 压缩都靠它。

---

## 15. 正向代理与反向代理的区别

| 维度 | 正向代理 | 反向代理 |
|------|----------|----------|
| 代理对象 | **客户端**（代表客户端发请求） | **服务端**（代表服务端接收请求） |
| 客户端是否知情 | 知情（需配置代理） | 不知情（以为直接连服务器） |
| 典型场景 | 科学上网、内网访问外网、缓存客户端请求 | Nginx 转发到后端集群、负载均衡、隐藏真实服务器 |
| 谁受益 | 客户端 | 服务端 |

**一句话**：正向代理「客户端把请求交给代理去访问目标」；反向代理「客户端访问代理，代理替他请求后端并返回」，客户端感知不到后端的存在。

```
正向代理：Client ──► Proxy ──► Server（Client 知道 Proxy）
反向代理：Client ──► Proxy(Nginx) ──► Backend Server（Client 以为 Proxy 就是 Server）
```

---

## 16. Nginx 为什么高并发能力强

**核心结论**：**事件驱动的异步非阻塞 I/O + 多进程（master/worker）+ epoll**。

- **master/worker 模型**：master 负责管理配置、拉起 worker；多个 worker 独立处理请求，充分利用多核，worker 崩溃不影响整体。
- **异步非阻塞 + epoll**：一个 worker 用事件循环处理海量连接，不会因某个连接阻塞而卡住其它连接（对比 Apache 早期「一个连接一个进程/线程」的阻塞模型）。
- **内存占用低**：每个连接占用很少内存，单机可撑几万并发。
- **sendfile / 零拷贝**：静态文件传输避免用户态与内核态多次拷贝。

追问：epoll 相比 select/poll 的优势？
epoll 用事件就绪通知，无需遍历所有连接（select/poll 需 O(n) 轮询），在大量连接场景下性能优势明显。

---

## 17. location 匹配规则与优先级

**核心结论**：location 有多种匹配方式，优先级从高到低大致为：

```
=        精确匹配（最高）
^~       前缀匹配，命中后停止正则
~        正则匹配（区分大小写）
~*       正则匹配（不区分大小写）
/xxx     普通前缀匹配（最长匹配优先）
/        默认匹配（最低）
```

规则细节：

1. 先找 **`=` 精确匹配**，命中即返回。
2. 再找**前缀匹配**，记录最长匹配项：
   - 若最长前缀带 `^~`，**直接用**，不再试正则。
   - 否则若配置了正则，**按顺序试正则**，命中即用。
3. 正则都不命中，用**最长的普通前缀**匹配。
4. 都没有则用 `/`。

```nginx
location = /login { ... }          # 只匹配 /login
location ^~ /static/ { ... }       # /static/ 开头，且优先于正则
location ~ \.(js|css)$ { ... }     # 正则匹配 js/css
location ~* \.PNG$ { ... }         # 忽略大小写匹配 .png
location /api/ { ... }             # 前缀匹配（最长优先）
location / { ... }                 # 兜底
```

追问：`location /api` 和 `location /api/` 区别？
带斜杠表示 `/api/` 开头的路径；`/api` 则会匹配 `/api`、`/api/xxx`、`/apixxx`（前缀），更宽。精确语义建议用 `^~ /api/`。

---

## 18. 前端 history 路由刷新 404 怎么解决

**核心结论**：SPA 用 history 模式后，前端路由（如 `/user/123`）在服务器上并不存在对应文件，刷新时 Nginx 找不到文件就 404。解决是**把「找不到的请求」全部 fallback 到 `index.html`**，交给前端路由处理。

```nginx
server {
  listen 80;
  server_name example.com;
  root /var/www/app;
  index index.html;

  location / {
    try_files $uri $uri/ /index.html;   # 关键：找不到就回退到 index.html
  }
}
```

**原理解析**：

- `try_files $uri $uri/ /index.html`：依次尝试「原文件 → 目录 → 最后兜底 index.html」。
- 只要找到实体文件就直接返回（静态资源正常加载），只有「真实不存在的路径」才交给 `index.html`，由 Vue Router / React Router 接管渲染。

追问：hash 模式为什么不需要？
hash 模式的路由片段（`#/user`）不会发送到服务器，服务器始终只收到 `/`，所以天然不会 404；history 模式用的是真实 path，才会 404。

---

## 19. 用 Nginx 反向代理解决跨域

**核心结论**：前端请求同源路径（如 `/api`），Nginx 把 `/api` 反向代理到后端真实地址，对浏览器而言始终是「同源」，从而绕过跨域。

```nginx
server {
  listen 80;
  server_name example.com;
  root /var/www/app;
  index index.html;

  # 前端页面
  location / {
    try_files $uri $uri/ /index.html;
  }

  # 接口：同源 /api 转发到真实后端
  location /api/ {
    proxy_pass http://backend:8080/;   # 注意末尾斜杠
    proxy_set_header Host $host;
    proxy_set_header X-Real-IP $remote_addr;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    proxy_set_header X-Forwarded-Proto $scheme;
  }
}
```

**要点**

- 浏览器只看到 `example.com/api/xxx`（同源），后端跨域问题在服务器之间不存在，故无跨域。
- `proxy_pass http://backend:8080/` 末尾带 `/`：会把 `location /api/` 前缀替换掉（`/api/user` → `/user`）；**不带斜杠**则保留全路径（`/api/user` → `/api/user`）。这是最容易踩的坑。
- 若必须在响应里加 CORS 头，可用 `add_header Access-Control-Allow-Origin ...`，但更推荐反向代理方案。

追问：开发环境（Vite/vue-cli）的 `proxy` 和 Nginx 反向代理是什么关系？
原理相同：开发时由 dev-server 做代理转发绕过浏览器跨域；生产由 Nginx 做代理。都是「让浏览器请求同源，服务器再转发」。

---

## 20. Nginx 静态资源缓存与 gzip 配置

**缓存（让浏览器复用静态资源）**：

```nginx
# 带指纹（contenthash）的静态资源：长缓存
location ~* \.(js|css|png|jpg|jpeg|gif|ico|svg|woff2?)$ {
  expires 1y;
  add_header Cache-Control "public, max-age=31536000, immutable";
  access_log off;
}

# index.html 不缓存（保证发版后能拿到新 HTML）
location = /index.html {
  add_header Cache-Control "no-cache, no-store, must-revalidate";
}
```

**gzip 压缩**：

```nginx
gzip on;
gzip_comp_level 5;                 # 压缩级别 1~9，5 左右性价比高
gzip_min_length 1k;                # 小于 1KB 不压缩
gzip_types text/plain text/css application/javascript application/json image/svg+xml;
gzip_vary on;                      # 输出 Vary: Accept-Encoding
gzip_static on;                    # 若存在 .gz 预压缩文件直接用（需模块支持）
```

**核心原理**：构建产物用 **contenthash** 命名 → 内容变 hash 变 → 可设「一年不可变缓存」；而 `index.html` 引用最新 hash、自身不缓存，从而实现「**发版即更新，静态资源永不重复下载**」。gzip/brotli 压缩减少传输体积。

追问：`no-cache` 和 `no-store` 区别？
`no-cache` 允许缓存但每次用前必须向服务器校验（协商缓存）；`no-store` 完全禁止缓存。`index.html` 一般用 `no-cache` 即可（每次校验、命中 304 也很快）。

---

## 21. rewrite 与 if 的用法

**rewrite**：基于正则改写 URL，常用于重定向、协议/域名跳转。

```nginx
# 强制 HTTPS
server {
  listen 80;
  server_name example.com;
  return 301 https://$host$request_uri;   # 推荐用 return 而非 rewrite
}

# rewrite 语法：rewrite 正则 替换 [flag]
rewrite ^/old/(.*)$ /new/$1 permanent;   # 301 永久重定向
```

**if**：条件判断（如判断文件/变量），**滥用 if 是 Nginx 反模式**，很多场景应改用 `map`、`try_files`、`return`。

```nginx
# 按 UA 判断
if ($http_user_agent ~* "mobile") {
  rewrite ^/$ /mobile/ redirect;
}
```

追问：为什么说「慎用 if」？
Nginx `if` 在 `location` 内的行为有坑（尤其和 `proxy_pass` 搭配时可能产生意外结果），官方也建议尽量用 `try_files`、`map`、`return` 替代。`return` 做跳转比 `rewrite` 更高效（不需正则匹配）。

---

## 22. Nginx 负载均衡策略

**核心结论**：通过 `upstream` 定义后端集群，按策略分发。

```nginx
upstream backend {
  # ① 轮询（默认）：按顺序分发
  server 10.0.0.1:8080;
  server 10.0.0.2:8080;

  # ② 加权轮询：性能强的多分
  # server 10.0.0.1:8080 weight=3;
  # server 10.0.0.2:8080 weight=1;

  # ③ ip_hash：同一 IP 固定到同一后端（解决会话保持）
  # ip_hash;

  # ④ least_conn：分给当前连接最少的后端
  # least_conn;

  # 健康检查与失败重试
  # server 10.0.0.3:8080 max_fails=3 fail_timeout=30s;
}

server {
  location /api/ {
    proxy_pass http://backend/;
  }
}
```

| 策略 | 指令 | 特点 |
|------|------|------|
| 轮询 | 默认 | 均匀分发，简单 |
| 加权轮询 | `weight=n` | 按性能分配 |
| IP 哈希 | `ip_hash` | 同一客户端固定后端，会话保持 |
| 最少连接 | `least_conn` | 动态按负载分配 |
| 一致性哈希 | `hash $key consistent` | 缓存友好、扩缩容影响小 |

追问：负载均衡如何做「会话保持」？
`ip_hash`（按客户端 IP 粘滞）、`sticky cookie`（商业版/第三方模块）、或把 session 存到 Redis 等集中存储（推荐，无状态更好扩容）。

---

## 23. HTTPS / SSL 配置

```nginx
server {
  listen 443 ssl http2;
  server_name example.com;

  ssl_certificate     /etc/nginx/ssl/example.com.pem;
  ssl_certificate_key /etc/nginx/ssl/example.com.key;

  ssl_protocols       TLSv1.2 TLSv1.3;
  ssl_ciphers         HIGH:!aNULL:!MD5;
  ssl_session_cache   shared:SSL:10m;
  ssl_session_timeout 10m;

  # HSTS：强制浏览器后续都用 HTTPS
  add_header Strict-Transport-Security "max-age=31536000" always;

  location / {
    try_files $uri $uri/ /index.html;
  }
}

# HTTP 跳 HTTPS
server {
  listen 80;
  server_name example.com;
  return 301 https://$host$request_uri;
}
```

追问：SSL 证书类型？
DV（域名验证，免费如 Let's Encrypt）、OV（企业验证）、EV（扩展验证）；Let's Encrypt 用 certbot 自动续期，适合个人/中小项目。Nginx 做「SSL 终结」，后端内部可走 HTTP，减少后端加解密压力。

---

## 24. 限流与性能优化

**限流**（保护后端）：

```nginx
# 定义限流区：按 IP，10r/s
limit_req_zone $binary_remote_addr zone=req_limit:10m rate=10r/s;

server {
  location /api/ {
    limit_req zone=req_limit burst=20 nodelay;   # 允许突发 20 个
    limit_conn perip 10;                         # 单 IP 并发连接上限
    proxy_pass http://backend/;
  }
}
```

**性能优化要点**：

| 项 | 作用 |
|----|------|
| `worker_processes auto` | 按 CPU 核数开 worker |
| `worker_connections 10240` | 单 worker 最大连接数 |
| `sendfile on` | 零拷贝传静态文件 |
| `keepalive_timeout` | 长连接复用，减少握手 |
| `gzip/brotli on` | 压缩传输 |
| `open_file_cache` | 缓存文件句柄 |
| 开启 `http2` | 多路复用 |
| 静态资源走 CDN | 减轻源站 |

---

## 25. Nginx 常见部署坑

1. **`proxy_pass` 末尾斜杠**：带 `/` 会替换 location 前缀，不带则保留全路径，务必确认。
2. **history 路由 404**：忘记 `try_files ... /index.html`。
3. **`index.html` 被长缓存**：用户发版后仍是旧页面 → 对 `index.html` 设 `no-cache`，静态资源设长缓存。
4. **gzip 没生效**：`gzip_types` 没包含对应 MIME 类型（如 `application/javascript`）。
5. **跨域配了却无效**：预检请求 `OPTIONS` 未处理，或 `add_header` 在错误层级。
6. **大文件上传 413**：`client_max_body_size` 太小，需调大。
7. **静态资源权限**：Nginx worker 用户（如 `nginx`）对目录无读权限。
8. **location 优先级误判**：正则抢先匹配，导致静态资源被代理走。
9. **`if` 嵌套 proxy_pass 的坑**：行为不符合预期，改用 `map`/`try_files`。

---

# 第三部分：实战配置

一份「SPA 托管 + API 代理 + 缓存 + gzip + HTTPS + history」的完整 Nginx 生产配置模板：

```nginx
# 后端集群
upstream api_backend {
  least_conn;
  server 127.0.0.1:8080 weight=1 max_fails=3 fail_timeout=30s;
  server 127.0.0.1:8081 weight=1 max_fails=3 fail_timeout=30s;
  keepalive 32;
}

# HTTP → HTTPS
server {
  listen 80;
  server_name example.com;
  return 301 https://$host$request_uri;
}

server {
  listen 443 ssl http2;
  server_name example.com;
  root /var/www/app;
  index index.html;

  ssl_certificate     /etc/nginx/ssl/example.com.pem;
  ssl_certificate_key /etc/nginx/ssl/example.com.key;
  ssl_protocols       TLSv1.2 TLSv1.3;

  # gzip
  gzip on;
  gzip_comp_level 5;
  gzip_min_length 1k;
  gzip_types text/plain text/css application/javascript application/json image/svg+xml;
  gzip_vary on;

  add_header X-Frame-Options SAMEORIGIN always;
  add_header X-Content-Type-Options nosniff always;

  client_max_body_size 20m;

  # 带 hash 静态资源：长缓存
  location ^~ /assets/ {
    expires 1y;
    add_header Cache-Control "public, max-age=31536000, immutable";
    access_log off;
  }

  # index.html 不缓存
  location = /index.html {
    add_header Cache-Control "no-cache, no-store, must-revalidate";
  }

  # 接口反向代理
  location /api/ {
    proxy_pass http://api_backend/;
    proxy_http_version 1.1;
    proxy_set_header Connection "";
    proxy_set_header Host $host;
    proxy_set_header X-Real-IP $remote_addr;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    proxy_set_header X-Forwarded-Proto $scheme;
    proxy_connect_timeout 5s;
    proxy_read_timeout 30s;
  }

  # SPA history 路由兜底
  location / {
    try_files $uri $uri/ /index.html;
  }
}
```

对应 GitHub Actions 部署片段（配合 rsync + 软链回滚）：

```yaml
- name: Deploy (release + symlink)
  run: |
    TS=$(date +%Y%m%d%H%M%S)
    ssh $USER@$HOST "mkdir -p /var/www/app/releases/$TS"
    rsync -avz --delete dist/ $USER@$HOST:/var/www/app/releases/$TS/
    ssh $USER@$HOST "ln -sfn /var/www/app/releases/$TS /var/www/app/current && nginx -s reload"
```

---

# 第四部分：面试速答清单

**CI/CD**

1. **CI/CD 区别**：CI 持续集成（自动构建+测试，保证能合）；CD 持续交付（可一键发布，需人工）/ 持续部署（全自动到生产）。
2. **前端流水线环节**：触发 → 装依赖 → lint/类型/单测 → 构建 → 制品 → 部署 → 通知。
3. **常用工具**：GitHub Actions、GitLab CI、Jenkins，另有 CircleCI/Drone/Argo CD。
4. **GitHub Actions 核心概念**：Workflow/Job/Step，`on` 触发，`secrets` 存密钥，`actions/setup-node cache` 加速。
5. **质量门禁**：ESLint + 类型检查 + 单测覆盖率 + commitlint + 体积限制 + 安全审计，本地 husky + CI 双层。
6. **部署方式**：静态托管 / Nginx / Docker+Nginx / K8s / CDN。
7. **多环境**：构建时注入 env vs 运行时 config.js（推荐一次构建多处部署）。
8. **发布策略**：蓝绿（双环境切换）、灰度/金丝雀（小比例放量）、滚动（分批替换）。
9. **制品与回滚**：制品不可变、只部署不重建；回滚靠软链切换/镜像 tag/蓝绿/K8s rollout undo。
10. **安全**：密钥用平台 secrets、前端无秘密、最小权限、依赖扫描、CSP。

**Nginx**

11. **Nginx 是什么**：高性能 HTTP 服务器/反向代理，高并发低内存，做静态托管、反向代理、负载均衡、网关。
12. **正/反向代理**：正向代客户端访问目标；反向代服务端接收请求，客户端无感。
13. **为何高并发**：事件驱动异步非阻塞 + master/worker + epoll + sendfile 零拷贝。
14. **location 优先级**：`=` > `^~` > `~`/`~*` > 前缀（最长）> `/`。
15. **history 刷新 404**：`try_files $uri $uri/ /index.html`。
16. **反代跨域**：前端请求同源 `/api`，Nginx 转发后端，浏览器始终同源。
17. **缓存策略**：hash 静态资源长缓存 immutable，`index.html` no-cache；配合 gzip/brotli。
18. **负载均衡**：轮询/加权/ip_hash/least_conn/一致性哈希；会话保持用 ip_hash 或集中 session。
19. **限流**：`limit_req_zone` + `limit_req`（按速率）、`limit_conn`（按并发）。
20. **常见坑**：proxy_pass 斜杠、history 404、index 缓存、gzip_types、OPTIONS 预检、body 大小、权限、location 优先级。

---

> 配套阅读：`vue-optimization.md`（部署与构建优化）、`vue2-reactivity.md` / `vue3-reactivity.md`（原理）。可结合本仓库前端工程化文档一起复习「部署 + 性能 + 原理」面试专题。