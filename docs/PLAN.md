# AlgoFun 2：用 Rust 重写

AlgoFun 2 是原来 WPF 版的 Rust 重写，架构与 [Next.Calculator](https://github.com/tracyma-05/Next.Calculator)
相同：一个 Cargo workspace，算法放在不依赖界面的 crate 里，界面是一个 GPUI 应用，外观来自共享的 `next-theme`。

## 1. 问题与成功标准

WPF 版只有排序、部分数据结构、图遍历、分形和小游戏，算法没有统一的分类；动画直接写在算法里，只能从头播放，不能停下来
回看某一步。

做到以下几点算成功：

1. 每个算法都在一个分类里，能按名字（中文或英文）搜到。
2. 每个算法都能一步步看：播放、暂停、前进、后退、跳到任意一步、调速度，每一步有一句话说明。
3. WPF 版的算法都在，常见但缺少的补上。
4. 外观、主题色、节日主题与其他 Next 应用一致。

### 需求、假设、建议

| 类型 | 内容 |
| --- | --- |
| 需求（已提出） | 用 Rust 重写；对接 Next.Theme；技术架构参考 Next.Calculator；算法分类；缺少的补充进去 |
| 需求（2026-12-27 提出） | 再做一个网页版，参考 Next.Photos；WPF 版不再需要 |
| 假设 | 桌面版只做 Windows；界面中文；Rust 工程放在本仓库里；Hangfire 定时任务页是框架演示，不再需要；日志页换成“打开数据和日志文件夹” |
| 已完成 | WPF 版已删除（2026-12-27），最后的状态在 git 历史里：`git log -- src/AlgoFun` |

## 2. 分类

共 10 类 117 个，其中 66 个是新增的（**粗体**）。

| 类别 | 算法 |
| --- | --- |
| 排序 | 冒泡、冒泡（提前结束）、鸡尾酒、**奇偶**、梳、地精、快速、随机枢轴快速、双路快速、三路快速；插入（交换）、插入（移位）、**二分插入**、希尔；选择、**双向选择**、堆、煎饼、循环；归并、归并（非递归）；计数、基数、桶；**内省**、**TimSort**、**双调** |
| 查找 | **线性**、**二分**、**二分左边界**、**插值**、**跳跃**、**指数**、**斐波那契**、**三分求峰值** |
| 字符串 | **朴素匹配**、**KMP**、**Boyer–Moore**、**Rabin–Karp**、**Z 函数**、**Manacher** |
| 动态规划 | **0/1 背包**、**完全背包**、**找零钱**、**最长公共子序列**、**编辑距离**、**最长上升子序列**、**最大子数组和**、**矩阵链乘法**、**Floyd–Warshall** |
| 回溯与递归 | **N 皇后**、**数独**、**全排列**、**马踏棋盘**、**汉诺塔** |
| 数论 | **埃氏筛**、**欧拉筛**、**欧几里得算法**、**快速幂** |
| 数据结构 | **栈**、**循环队列**、**单链表**、跳表；**哈希表（拉链法）**、**哈希表（线性探测）**；二叉搜索树、AVL、红黑树、伸展树、**树堆**；2-3 树、B 树、B+ 树；最大堆、**最小堆**；前缀树、**线段树**、**树状数组**、**并查集** |
| 图与几何 | 深度优先、广度优先、单源路径、**二分图判定**、**割边与割点**、**强连通分量**、**拓扑排序**；**Dijkstra**、**Bellman–Ford**；**Prim**、**Kruskal**；**最大流**；**凸包（Andrew）**、**凸包（礼品包装）**、**最近点对** |
| 分形 | 分形树、科赫雪花、科赫曲线、康托尔集、谢尔宾斯基三角形、谢尔宾斯基地毯、**毕达哥拉斯树**；希尔伯特、皮亚诺、戈斯珀、龙形、**莱维 C 形**、分形植物；巴恩斯利蕨、**混沌游戏**；曼德博、茱莉亚、**燃烧之船**、**牛顿分形** |
| 游戏 | 日历拼图、扫雷、迷宫（多种形状、5 种生成、3 种寻路）、**生命游戏** |

排序的数据除了随机、近乎有序、全部相等，还补了逆序和大量重复。

## 3. 架构

```
crates/
  algo-steps      步骤的记录与回放、节点图、可重复的随机数
  algo-classic    排序，以及查找、字符串、动态规划、回溯、数论
  algo-structure  数据结构：每个命令返回一组画面
  algo-graph      图算法与平面几何
  algo-fractal    分形：在后台画成一张图
  algo-game       迷宫、扫雷、日历拼图、生命游戏
  algo-catalog    分类、名称、复杂度与说明、搜索
  algo-web        把上面这些编译成 WebAssembly，给网页版用
app/algofun       GPUI 界面（桌面版）
web               React 界面（网页版）
```

- 算法 crate 不依赖界面，都有自己的测试。
- 算法先跑完并把每一步记下来，界面只回放。所以可以后退和跳转，动画速度也不影响算法。
- 记录有上限：排序最多 300 个数，图最多 30 个顶点、90 条边，平面最多 60 个点；输入过大时给出提示。
- 分形在后台线程绘制，移动时先画快速版，停下来再画平滑版；画新图会取消旧图，换下来的图片立即释放。
- 只保留当前打开的页面，换算法时旧页面连同它的后台任务一起释放。

### 加一个算法

1. 在对应的 crate 里实现，并登记到那里的列表（`SORTS`、`METHODS`、`STRUCTURES`、`ALGORITHMS` 或 `FRACTALS`）。
2. 在 `algo-catalog` 对应的分类里加一条说明，`id` 相同。

漏掉其中一步，`algo-catalog` 的测试会失败。除了新的游戏，两个界面都不用改；桌面版和网页版的测试都会把每个算法打开一遍。

### 网页版

技术栈与 Next.Photos 的前端相同：React 19、MUI 9、Vite、可安装的 PWA。没有后端，构建结果是一个静态网站。

- **算法不重写**：`algo-web` 把同一套 crate 编译成 WebAssembly。调用和回答是 JSON，图片是 RGBA 像素；接口只有四个函数，没有用
  wasm-bindgen。
- **内存**：打开的步骤记录、数据结构、迷宫和游戏留在 WebAssembly 里，用编号引用，离开页面时关闭。
- **后台**：分形和日历拼图求解在 Web Worker 里运行，取消就是结束这个 worker；其他算法很快，直接在页面里算。
- **分形**：先画快速版，再画精细版；快速版的分辨率按这台机器的速度调整。
- **颜色**：与桌面版的 `roles.rs` 相同，有测试比较两边。
- **只有桌面版有**：节日主题、主题色、自动更新。网页版跟随系统的浅色或深色，也可以手动切换。

**测得（2026-12-27，本机，无界面 Edge，正式构建）**：首次绘制 156 ms，下载约 730 KB（压缩后）；排序、红黑树、迷宫、生命游戏播放时每秒
60 帧；分形约 0.1 秒出第一张图，0.1–0.6 秒出精细图；同样的六个页面反复打开八轮，JS 堆停在 14.6 MB；117 个算法各打开一次后，没有
留下未关闭的编号。
**没有验证**：真实的手机和平板（只用浏览器模拟了触摸）、Safari 和 Firefox。

## 4. 更新与发布

与 Next.Calculator 相同，应用在 Next Hub 里的名字是 `algofun`。

- **检查**：启动 20 秒后、之后每 12 小时，向 Next Hub 问一次最新版本。有新版本才提示，可以「稍后」（一天内不再提示）或「忽略此版本」。
  在「外观与更新」菜单里可以关掉自动检查，也可以手动检查。这是应用唯一的网络访问。
- **安装**：下载 zip，核对 SHA-256，把旧文件移到 `.algofun-update\backup`，放入新文件，启动新版本。任何一步失败都恢复旧版本。
  安装目录不可写或安装包没有 SHA-256 时，改为在浏览器里下载。
- **代码**：`update.rs` 做下载和替换，`updater.rs` 管时间和状态，`ui/update.rs` 是对话框和设置。开发版不自动检查，也不替换自己。

### 发布一个版本

第一次发布前要准备：

1. 在 Next Hub 里建桌面应用 `algofun`，为它建一个发布令牌。
2. 用 GitHub 发布时，在仓库的 Actions 设置里加密钥 `NEXT_THEME_DEPLOY_KEY`、`NEXT_HUB_TOKEN` 和变量 `NEXT_HUB_URL`、`NEXT_HUB_APP`
   （说明在 `.github/workflows/release.yml` 开头）。Next.Theme 是私有仓库，没有第一个密钥就编译不了。

之后每次：改 `Cargo.toml` 里的版本号，运行 `cargo check` 更新 `Cargo.lock`，提交「Release x.y.z」，然后二选一：

- 推送标签 `vx.y.z`（必须在 `master` 上）：GitHub Actions 测试、打包，发布到 GitHub Release 和 Next Hub。
- 在本机运行 `./scripts/release.ps1`：打包并直接发布到 Next Hub。

**验证情况（2026-12-27）**：用本地服务器走通了发布脚本上传 2.0.0、窗口里从 1.9.0 更新到 2.0.0、取消下载、下载中关窗。
**没有验证**：真实的 Next Hub、GitHub 工作流、只读安装目录、win-arm64。

### 网页版登录

用 Next.SSO 的公开客户端 `algofun_web` 登录（授权码加 PKCE），代码在 `web/src/auth`。没有登录时只显示登录页，不载入算法。

| 项目 | 值 |
| --- | --- |
| Scopes | `openid profile`，允许 offline access |
| Redirect URI | `https://www.lemontree.asia/algofun/signin-callback`、`http://localhost:5176/signin-callback` |
| Post logout redirect URI | `https://www.lemontree.asia/algofun/`、`http://localhost:5176/` |
| CORS origin | `https://www.lemontree.asia`、`http://localhost:5176` |

- 客户端定义在 Next.SSO 的 `identityserverdata.json`。它要先上线，再发布网页；`deploy/deploy.sh` 会先检查。
- 任何 Next.SSO 账号都能登录，没有按角色或权限限制。
- 登录状态存在浏览器里，令牌过期后在后台续期。断网时仍能打开；SSO 拒绝续期时退出。
- **登录是在页面里检查的**：静态文件本身没有保护，知道文件地址的人仍能下载。源码本来就是公开的，所以没有为此加服务。
- 本地开发默认也用线上的 SSO，可以用 `VITE_OIDC_AUTHORITY` 换掉。

**验证情况（2026-12-27）**：用模拟的 SSO 在浏览器里走通了登录后回到原来的页面、续期、过期后断网打开、续期被拒绝、退出、伪造的回调。
已上线，用真实账号登录正常。

### 发布网页版

在本机构建和测试，再用 SSH 传到服务器安装，地址是 `https://www.lemontree.asia/algofun/`。它只有静态文件，没有服务和数据库，
要用 Next.SSO 登录才能查看。算法在构建时编译成 WebAssembly，所以本机要有 Rust 和 Node.js，服务器不用。**2026-12-27 上线。**

```powershell
& 'C:\Program Files\Git\bin\bash.exe' deploy/deploy.sh <用户@服务器>
```

- 这条命令会直接上线。它构建的是当前文件夹里的内容，包括没有提交的修改。
- PowerShell 里直接写 `bash` 用的是 WSL，那里没有本机的 Rust 和 Node.js。
- 仓库是公开的，服务器地址只在运行时传入，不要写进文件。
- 服务器要有 nginx（网站配置里包含 `/etc/nginx/applications.d/*.conf`）、curl、免密码的 sudo，本机要能用密钥登录。
- 任何一步失败都不会影响线上的版本：测试不通过就不上传，上传中断就不安装，安装后检查不通过就恢复。

| 文件 | 作用 |
| --- | --- |
| `deploy/deploy.sh` | 检查服务器，构建，测试，上传，安装 |
| `deploy/workspace.sh` | 复制一份不含桌面版的 workspace。桌面版依赖私有仓库 Next.Theme，cargo 编译别的 crate 时也会去取它；用副本就不需要它的权限 |
| `deploy/build.sh` | 编译算法、构建页面，放到一个文件夹里 |
| `deploy/install.sh` | 换上新版本和 nginx 配置，逐个地址检查；任何一步失败都恢复上一个版本和它的配置 |
| `deploy/nginx-algofun.conf` | 静态文件的地址、类型、缓存和压缩 |
| `Jenkinsfile` | 备用的流水线，没有启用 |

页面放在 `/opt/algofun-web`，上一个版本在 `/opt/algofun-web.prev`。

以后想改成推送后自动构建，可以启用 `Jenkinsfile`，那时服务器才需要 Rust：

1. 给 `jenkins` 用户装 [rustup](https://rustup.rs)，并确认有 C 编译器（Ubuntu 是 `build-essential`）和 Node.js 22.18 以上。
   再装好 `rust-toolchain.toml` 里的 Rust 版本和 `wasm32-unknown-unknown`：流水线也会装，但网速慢时会超过它 30 分钟的限时。
2. 建流水线任务 `algofun-web`：Pipeline script from SCM，分支 `master`。仓库是公开的，不要让它构建别人的 Pull Request。
   要新建空白任务，不要复制 `next-photos`：Jenkins 会把那边的 `DEPLOY=true` 和轮询一起复制过来，新任务可能自己就上线了。
3. 先不勾 `DEPLOY` 运行一次，只测试和构建；没有问题再勾上运行。想让提交自动上线，把 `DEPLOY` 的默认值改成 `true`。

**验证情况（2026-12-27）**：在 Windows 上用 `deploy/deploy.sh` 发布到服务器，再用浏览器从外网打开：首页、直接打开算法页、分形、断网打开和
手机尺寸都正常。用容器代替服务器验证了连不上服务器、测试不通过、上传中断、安装时断线、外网打不开，以及 nginx 配置出错和检查不通过时的恢复。
第一次发布的页面打不开：Git Bash 把 `VITE_BASE` 改成了 Windows 路径。现在构建时不再转换，安装时也会逐个检查页面引用的文件。
**没有验证**：真实手机、Safari 和 Firefox、Jenkins 本身。

## 5. 没有做的

- 其他语言的界面。
- WPF 版的 Hangfire 定时任务页（框架演示）。
