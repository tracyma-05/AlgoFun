# AlgoFun

[English](README.md)

<div align="center">

![LOGO](docs/logo.png)

</div>

## :rocket: 关于

**AlgoFun** 把算法和数据结构画出来，一步步看它们怎么工作：可以播放、暂停、后退、跳到任意一步，每一步都有一句话说明。
有 Windows 桌面版和网页版。

**网页版：<https://www.lemontree.asia/algofun/>**（需要登录）

2.0 用 **Rust** 和 [GPUI](https://www.gpui.rs) 重写，外观来自 [Next.Theme](https://github.com/tracyma-05/Next.Theme)。
网页版用 React 做界面，运行的是同一套算法（编译成 WebAssembly）。
原来的 WPF 版（1.x）已删除，最后的状态在 git 历史里（`git log -- src/AlgoFun`）。

## :sparkles: 内容

共 10 类 123 个，完整清单和新增项见 [docs/PLAN.md](docs/PLAN.md)。

| 类别 | 数量 | 例子 |
| --- | --- | --- |
| 排序 | 27 | 快速、归并、堆、希尔、基数、TimSort、双调 |
| 查找 | 8 | 二分、插值、指数、斐波那契 |
| 字符串 | 6 | KMP、Boyer–Moore、Rabin–Karp、Manacher |
| 动态规划 | 9 | 背包、编辑距离、最长公共子序列、Floyd–Warshall |
| 回溯与递归 | 5 | N 皇后、数独、马踏棋盘、汉诺塔 |
| 数论 | 4 | 埃氏筛、欧拉筛、欧几里得、快速幂 |
| 数据结构 | 20 | 红黑树、B+ 树、跳表、哈希表、线段树、并查集 |
| 图与几何 | 15 | Dijkstra、Kruskal、强连通分量、最大流、凸包 |
| 分形 | 19 | 曼德博、茱莉亚、科赫雪花、巴恩斯利蕨、牛顿分形 |
| 游戏 | 10 | 日历拼图、扫雷、点灯、数独、猜数字、五子棋、象棋、围棋、迷宫、生命游戏 |

## :keyboard: 快捷键

这是桌面版的快捷键；网页版有空格、方向键、Home、End、+ − 0，以及搜索用的 /。

| 按键 | 作用 |
| --- | --- |
| Ctrl+0，Ctrl+1 … Ctrl+9 | 总览，前九个分类 |
| Ctrl+F | 搜索算法，回车打开第一个 |
| F1 | 显示或隐藏说明 |
| 空格、← →、Home、End | 播放或暂停、上一步/下一步、开头、结尾（焦点在图上时） |
| + − 0 | 放大、缩小、复位（分形和数据结构） |

## :memo: 构建

### 桌面版

需要 Windows 和 [rustup](https://rustup.rs)；工具链版本写在 `rust-toolchain.toml` 里，会自动安装。

```powershell
cargo run -p algofun
cargo test --workspace
./scripts/publish-local.ps1
```

设置和日志在 `%APPDATA%\AlgoFun`，可以用环境变量 `ALGOFUN_DATA_DIR` 换到别处。

### 网页版

需要 [Node.js](https://nodejs.org) 22.18 以上和 rustup。先在仓库根目录运行一次：

```powershell
rustup target add wasm32-unknown-unknown
```

然后在 `web/` 里：

```powershell
npm ci
npm run wasm     # 编译算法；改了 crates/ 之后要再运行
npm run dev      # http://localhost:5176
npm test
npm run build    # 全部重新构建，输出到 web/dist
```

`web/dist` 是纯静态网站，没有后端；服务器要把不存在的地址都回到 `index.html`。放在子路径下时，构建前设置 `VITE_BASE`，
例如 `/algofun/`。打开过一次后，断网也能用。部署方法见 [docs/PLAN.md](docs/PLAN.md)。

cargo 在这里也会去取私有仓库 Next.Theme。没有权限时，用不含桌面版的副本编译算法：先在根目录运行 `bash deploy/workspace.sh`，
再运行 `npm run wasm -- --manifest-path target/web-workspace/Cargo.toml`。

## :arrows_counterclockwise: 更新

桌面版启动 20 秒后、之后每 12 小时检查一次新版本，经你同意才安装。点标题栏的调色板按钮，可以立即检查或关掉自动检查。
发布一个版本的步骤见 [docs/PLAN.md](docs/PLAN.md)。

## :ambulance: 许可证

本项目采用 MIT 许可证，详见 [LICENSE.txt](LICENSE.txt)。

## :racehorse: 联系

如有问题或建议，可通过以下方式联系：

- 邮箱：[zhongbin_ma@outlook.com](mailto:zhongbin_ma@outlook.com)

## :bug: 问题反馈

在 GitHub 提交 Issue：[AlgoFun Issues](https://github.com/tracyma-05/AlgoFun/issues)
