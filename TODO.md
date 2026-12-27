# 项目现状总结与待办事项（TODO）

> 仓库：https://github.com/xujiang843/lumi-win-android
> 本文件用于记录当前进度和下学期要继续做的事情。**下学期直接看本文件即可恢复上下文。**

---

## 一、这个项目现在是什么

Lumi 课光（原项目 Kerxs/Lumi，GPL-3.0，基于 Samueli924/chaoxing）的个人修改版，只保留 **Windows 桌面版 + Android 版**，其余（Linux、官网 `site/`、宣传素材 `promo/`、统计后台 `server/` 等）已删除。

当前仓库包含两部分：

1. **Lumi 应用本体**（`rust/` + `android/`）：
   - 版本 **1.1.4**（Windows `rust/Cargo.toml`、Android `versionName 1.1.4 / versionCode 110104`）
   - 只做 **章节检测（题目）**：视频/音频/课件/直播/阅读/问卷等任务点全部静默跳过；作业/课件/直播/课堂活动默认关闭
   - 新增 `common.chapter_filter`：只处理指定章节，格式 `课程名关键字:章节名关键字;…`（如 `概率论与数理统计:章节测试`）；已完成的章节（如“小结与测试”）里的 workid 题库也会做
   - 修复章节检测 `403`：超星要求「带 `job` 的 task point 必须带 `jobid`+`originJobId`；没有 `job` 的测验卡片不能带」。真实账号验证过两种都 200
   - 版本号 1.1.2 起修复了原项目热更新覆盖本分支改动的问题：热更新/规则包/更新检查地址全部改指本仓库，`hot_update` 默认关
   - 安装程序快捷方式改为读取 Explorer 的 Desktop 壳文件夹（桌面被移到 `D:\User\Desktop` 也能放对）
   - 设置里“看视频”开关已全部移除（代码层面永远不播视频）

2. **油猴（Tampermonkey）小脚本**（`userscript/`）：
   - `userscript/chaoxing-quiz-helper.user.js`（详细说明见 `userscript/README.md`）
   - 只做目标章节的章节测验（默认 `概率论与数理统计:章节测试;复变函数:小结`，可在设置改）
   - 不刷视频、不自动跳其他章节（只按目标规则跳到下一个章节检测）
   - 答题：大模型（OpenAI 兼容，针对 DeepSeek 自动带 `thinking:{type:"enabled"}` + `reasoning_effort:"high"`，max_tokens 8000，失败自动去掉重试）→ 失败题库兜底（free4 / 题库海 / 一之 / 言溪，需 token）
   - 支持识别图片/公式题：从 `.TiMu` 里下载 `<img>` 转 base64 发给识图模型（主模型是 `deepseek-flash`/`deepseek-v4*` 且没填识图模型时自动沿用主模型；V4.1 的 `deepseek-flash` 官方支持图像理解）
   - **攻击式复核**（替代投票，默认开）：第 1 次作答 → 第 2 次专门挑漏洞（`{"has_flaw","flaws","answer"}`）→ 有漏洞才做第 3 次修正
   - **提交前检查**：逐题检查是否真的选上/填上；没做完的自动补答（最多 3 轮）；仍有没答案的题 → **不提交**，顶部橙色提示列出题号/题型/原因，让用户手动完成
   - **及格重做**：提交后读取本次成绩（支持 `本次成绩/总成绩/成绩 N 分` 与 `.scoreNum` 求和）；低于及格分数（默认 60，可设置）自动点「重做」并重做，重做优先使用批改页公布的正确答案；做错题会记住并在下次提示模型换答案；最多 6 次；及格后才自动进入下一个目标章节
   - **「🔍 检查答案」按钮**：核对所有题是否已做、是否与输出答案一致；没点击的按答案补点，点错的改正，填错的改填
   - **暂停/继续**（面板按钮 + `Alt+P`）、**后台保活**（静音音频 + ≥1s 定时器，切标签页/窗口时继续答题）、**反脚本/风控提示**（验证码/切屏/异常等自动暂停并红色提示）
   - 选项点击兼容单选/多选乱序（按显示字母/DOM 顺序，点 `<li>`，不触发时直接调用页面 `addChoice/addMultipleChoice`）
   - 已取消“三次投票”和答案缓存（每题都重新作答+攻击复核）

当前使用环境备忘（用户个人配置，未进仓库）：
- 数据目录 `%APPDATA%\Lumi`，`config.ini` 里 `chapter_filter = 概率论与数理统计:章节测试;复变函数:小结`（当前学期只用概率论）
- 大模型：faroapi 中转 `https://faroapi.com/v1`（脚本会自动补 `/chat/completions`），模型 `deepseek-flash`
- 识图模型：`qwen4-max`（faroapi）
- 用户桌面位置被改到了 `D:\User\Desktop`；Lumi 安装目录 `D:\Lumi`
- 本次学期课程：复变函数（只剩小结测试）、概率论与数理统计（每章 2 个章节测试）

---

## 二、待办事项（下学期继续）

> ⚠️ 下面标了 **不做/下学期再做** 的事项，本学期已经明确暂停，不要现在实施。

### ★ 方案 3（用户最感兴趣，**现在不做，下学期再做**）：把油猴脚本注入 Lumi 的 WebView 自动做网页题

目标：Lumi 遇到核心做不了的题（图片公式、验证码、风控、AI 无答案等）时，不用人工切到浏览器，直接在 Lumi 桌面端的 WebView2 里加载超星章节页面并注入 `userscript/chaoxing-quiz-helper.user.js`，由脚本在真实网页里完成测验。

实现思路（下学期动手前先读一遍）：
- [ ] **登录态**：Lumi 任务核心已有 cookies（`%APPDATA%\Lumi\cookies.txt`，DPAPI 加密，可用 `xxt_core::secret` 解密），通过 WebView2 的 cookie 管理器把 `chaoxing.com` 的 cookies 写入 WebView，直接免登录打开学习页。
- [ ] **打开页面**：桌面端 `xxt-desktop` 已有 `wry`/WebView2 预览窗口（`preview.rs`）。新增一个可隐藏/可显示的 WebView 窗口加载章节学习页 `https://mooc1.chaoxing.com/mooc-ans/mycourse/studentstudy?...&chapterId=...&courseId=...&clazzid=...&cpi=...&mooc2=1`。注意：study 页可能需要 `enc` 参数（可从课程目录页/ `studentcourse` 页面 JS 中取，或直接加载课程目录页让页面自己跳）。
- [ ] **注入脚本**：把 userscript 去掉 `// ==UserScript==` 头，用 WebView2 `AddScriptToExecuteOnDocumentCreated` / `evaluate_script` 注入；需要在页面 DOM 就绪和 AJAX 换章后重复注入（当前脚本自带 1.5s 主循环，天然适应动态页面）。
- [ ] **GM API 适配**：脚本用到 `GM_getValue/GM_setValue/GM_xmlhttpRequest/GM_addStyle`。注入版需要提供 shim：
  - `GM_getValue/GM_setValue` → 桥接到 Rust（或用 `localStorage` 简化，配置从 Lumi 的 `config.ini` 读取）；
  - `GM_xmlhttpRequest` → 直接用页面 `fetch`（同源超星请求）/ WebView2 的请求拦截，或转给 Rust 端代理（注意跨域 faroapi/deepseek 需要 CORS 或走 Rust 的 HTTP 客户端）；
  - `GM_addStyle` → `<style>` 注入即可。
- [ ] **触发时机**：在 Lumi 核心（`scheduler.rs` / `chaoxing.rs` 的 `study_work`）遇到这些情况时不反复重试，发事件给桌面端 → 桌面端打开 WebView 注入脚本接手：
  - 获取题目 403 / `work_error(job,"fetch",…)`
  - AI 没返回答案 / 覆盖率不足（`work_error` / `save only`）
  - 需要用户手动（`NeedsUser`）、验证码重启用完
- [ ] **回收**：脚本在 WebView 里做完提交后，把「成绩」通过 `window.chrome.webview.postMessage` 或页面标题/日志回传给 Lumi；Lumi 关闭 WebView 继续下一章。
- [ ] **安卓端**：安卓没有桌面 WebView 预览，先只做桌面端；安卓仍用 Rust 核心或提示手动。
- [ ] **风险**：WebView2 与超星页面 JS 兼容性、登录 cookie 同步、风控、脚本需随超星改版维护；只在桌面 Windows 实现，做好开关（默认关）。

### 方案 2（可选，增强 Lumi 核心自身）：把用户脚本已验证的能力移植进 Rust `xxt-core`
- [ ] **识图模型**：Lumi 的 `answer.rs` AI 请求支持图片/公式图（`images.rs` 已有部分逻辑），目前需要确认：遇到纯图片选项/题干时用 `deepseek-flash`（支持图像理解）或独立 vision 模型（已有 `tiku.image_mode` 设置）；把题目里的 `<img>` 转 base64 走 `image_url`。
- [ ] **攻击式复核**：移植脚本的三步逻辑（第一次答案 → 第二次找漏洞 → 有漏洞第三次修正），替换/补充现有 `tiku.ai_review` 的多 AI 审题。
- [ ] **及格分数 + 自动重做 + 学习批改页正确答案**：`study_work` 提交后读取成绩（`本次成绩`/`.scoreNum` 等），< 60（或设置值）自动点重做，重做时用批改页的正确答案或错误反馈。
- [ ] **提交前检查**：Rust 端本来就能统计已填题数，目前已有 `cover_rate` 门槛；可进一步确认所有题都作答/选项有效后才提交。
- [ ] **注意**：Lumi 1.1.4 的 `chapter_filter` 与这些改动互相兼容。

### 方案 1（改动小，可作为方案 3 的过渡）：Lumi 做不了时联动油猴
- [ ] `xxt-core` 在章节检测无法完成时（403 / 无答案 / 需手动 / 验证码用尽）：
  - 日志输出明确提示 + 该章节学习页 URL（带 `chapterId/courseId/clazzid/cpi`，enc 可省略让页面自行处理或从目录页取）；
  - 桌面端可通过 `winsys::open(url)` 自动用默认浏览器打开该章节页面，让已安装的油猴脚本接手；
  - 不自动提交半成品、不反复重跑拖住其它章节。
- [ ] 安卓端只提示（手机浏览器难装油猴）。

### 工程/发布遗留事项
- [ ] 本次修复了 `scenario_homework_live.rs` 的 `use common::mock::{self,...}` 未使用导入（clippy `-D warnings` 会失败）；下次确认 `rust/check.ps1` 全绿。
- [ ] Lumi **1.1.4** 的 Windows 安装包已通过 Actions 构建（`Build Windows installer`），但 CI 之前因上述 unused import 失败，修复后需重新 push 并下载确认；确认后同步 Android 安装包（debug APK artifact）。
- [ ] 重新生成/确认 `dist` 产物：`Lumi-Setup-1.1.4.exe`、`Lumi.exe`、`Lumi-Android-debug.apk`。
- [ ] 如果下学期继续用 Lumi 版：确认 “设置 → 自动完成” 里只剩需要的开关、`chapter_filter` 按新课程改（如 `新课程名:章节关键字`），`hot_update` 保持关闭。
- [ ] 如果继续用油猴脚本：在 `userscript/chaoxing-quiz-helper.user.js` 的 ⚙ 设置里按新课程修改 `targets`（`课程名关键字:章节名关键字`），按需更新模型/识图模型/题库 token。
- [ ] 可能新增待办（下学期根据课程再补）：
  - [ ] 其他课程平台（目前只支持超星；Lumi 本身定位就是单平台，脚本也只写超星）
  - [ ] 更多题库接入（TikuAdapter、LIKE、GO 题等，目前脚本只接了 free4/题库海/一之/言溪）
  - [ ] 对 faroapi 等中转站模型列表变化做适配（模型名、thinking 参数兼容、vision 传图）

---

## 三、常用操作备忘

### Lumi（Windows）
```powershell
# 构建（需要 Rust stable/MSVC + .venv 里的 ddddocr 模型）
pwsh -NoProfile -ExecutionPolicy Bypass -File .\build_windows.ps1
# 检查
pwsh rust\check.ps1   # 或 -NoDeny
```
- 产物：`dist\Lumi\Lumi.exe`、`dist\Lumi-Setup-<版本>.exe`
- 安装目录：`D:\Lumi`；数据：`%APPDATA%\Lumi`（`config.ini`、`cookies.txt`、`chaoxing*.log`）
- 配置里关键项：
  - `[common] chapter_filter = 课程名关键字:章节关键字`
  - `[common] hot_update = false`
  - `[common] auto_video` 已删除（视频任务永久跳过）
- 卸载：`D:\Lumi\卸载Lumi.exe`（或 Windows 设置 → 应用）

### 油猴脚本
- 文件：`userscript/chaoxing-quiz-helper.user.js`（说明见 `userscript/README.md`）
- 安装：Tampermonkey 新建/覆盖粘贴，保存后刷新超星章节学习页（`…/mycourse/studentstudy`）
- 面板：`⏸ 暂停/继续`、`⚙ 设置`、`🔍 检查答案`、`隐藏面板`；快捷键 `Alt+P`
- 设置关键项：`targets`（目标章节）、`llmApiUrl/llmApiKey/llmModel`、`visionModel`（如 `deepseek-flash` / `qwen4-max`）、`passScore`（默认 60）、`autoNext`、`attackCheck`、`keepAlive`、`interval`、`minAccuracy`
- 日志面板会显示：模型答案、攻击复核结果、第三次修正、提交前检查、成绩、重做等

### 仓库与自动化
- 仓库：`https://github.com/xujiang843/lumi-win-android`
- Actions：
  - `CI`：fmt / clippy / cargo test / cargo deny + Android debug APK
  - `Build Windows installer`：Windows 安装包 + `Lumi` 文件夹（artifact `Lumi-Windows`）
- 本地源码：`D:\tempproject\extracted\Lumi-1.1.1`；原始包：`D:\tempproject\Lumi-1.1.1.zip`；编译产物曾放在 `D:\tempproject\Lumi-output`
- **不要提交**：`config.ini`、`cookies.txt`、API Key、`.venv`、`dist/`、`target/`、私钥（`.gitignore` 已覆盖）
- 本次学到的经验：改完 Rust 记得 `cargo fmt` + 不要留下未使用的 import（clippy `-D warnings` 会挂 CI）。

---

## 四、已完成清单（截至 2026-12-27）

- [x] 清理非 Windows/Android 内容（site/promo/server/Linux 代码与 xxt-preview 等）
- [x] 彻底不看视频（视频/音频任务点跳过；去掉相关设置）
- [x] 只做章节检测 + `chapter_filter` 按课程/章节筛选 + 已完成章节里的 workid 也做
- [x] 修复章节检测 403（`jobid` 按卡片类型带/不带）
- [x] 版本号 1.1.2（修热更新劫持）→ 1.1.3（403）→ 1.1.4（章节筛选）
- [x] 桌面快捷方式写入真实 Desktop 目录
- [x] 油猴脚本：目标章节识别、大模型+识图+题库兜底、攻击式复核、提交前检查（没答案不提交并提示）、及格自动重做、成绩/正确答案学习、自动下一章、检查答案按钮、暂停/后台保活/反脚本提示、随机选项点击修复、取消投票与缓存
- [x] 本总结与 TODO 文档写入仓库并上传
