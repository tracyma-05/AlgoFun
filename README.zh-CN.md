# AlgoFun

[English](README.md)

<div align="center">

![LOGO](src/AlgoFun/Assets/Images/logo.png)

</div>

## :rocket: 关于

**AlgoFun** 是一个 Windows 桌面应用，把算法和数据结构画出来，一步步看它们怎么工作：可以播放、暂停、后退、跳到任意一步，
每一步都有一句话说明。

2.0 用 **Rust** 和 [GPUI](https://www.gpui.rs) 重写，外观来自 [Next.Theme](https://github.com/tracyma-05/Next.Theme)。
原来的 WPF 版仍在 `src/`，说明见[下文](#wpf-版1x)。

## :sparkles: 内容

共 10 类 117 个，完整清单和新增项见 [docs/PLAN.md](docs/PLAN.md)。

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
| 游戏 | 4 | 日历拼图、迷宫、扫雷、生命游戏 |

## :keyboard: 快捷键

| 按键 | 作用 |
| --- | --- |
| Ctrl+0，Ctrl+1 … Ctrl+9 | 总览，前九个分类 |
| Ctrl+F | 搜索算法，回车打开第一个 |
| F1 | 显示或隐藏说明 |
| 空格、← →、Home、End | 播放或暂停、上一步/下一步、开头、结尾（焦点在图上时） |
| + − 0 | 放大、缩小、复位（分形和数据结构） |

## :memo: 构建

需要 Windows 和 [rustup](https://rustup.rs)；工具链版本写在 `rust-toolchain.toml` 里，会自动安装。

```powershell
cargo run -p algofun
cargo test --workspace
./scripts/publish-local.ps1
```

设置和日志在 `%APPDATA%\AlgoFun`，可以用环境变量 `ALGOFUN_DATA_DIR` 换到别处。

## :arrows_counterclockwise: 更新

启动 20 秒后、之后每 12 小时检查一次新版本，经你同意才安装。点标题栏的调色板按钮，可以立即检查或关掉自动检查。
发布一个版本的步骤见 [docs/PLAN.md](docs/PLAN.md)。

---

# WPF 版（1.x）

**AlgoFun 1** 是一款基于 **WPF** 的 Windows 桌面应用，通过交互式可视化帮助学习算法与数据结构。它将动画 **排序算法**、可操作的 **数据结构** 演示、**图** 探索、**分形** 绘制以及休闲 **小游戏** 整合在同一套 Material Design 侧边导航界面中。

本项目延续了 [Lemon Platform](https://github.com/tracyma-05/LemonPlatform) 的理念——在桌面上直观呈现计算机科学概念——并在 **.NET 11** 技术栈上进行了精简与扩展。

## :sparkles: 功能

### 主界面

单一主窗口，按分组展示导航菜单（排序算法、数据结构、图、分形、游戏、工具、设置、日志）。页面通过 `[NavigationRegister]` 特性在运行时自动发现，并配合 MVVM 绑定。

### 排序算法

多种经典与现代排序算法的柱状图逐步演示。可调节数组规模、动画速度并重复播放。

### 数据结构

树、堆、跳表等结构的交互画布。支持插入、删除及（在适用时）重平衡，实时观察结构变化。

### 图遍历

通过文本输入构建图，在画布上拖动顶点，设置起点/终点，运行遍历算法并高亮显示路径，同时输出前序/后序等信息。

### 分形绘制

使用 **SkiaSharp** 绘制科赫雪花、希尔伯特曲线、曼德博集合、茱莉亚集合等经典分形。

### 游戏

- **日历拼图（A Puzzle A Day）** — 滑动拼图
- **迷宫** — 迷宫生成与游玩
- **扫雷** — 经典扫雷

### 设置 → 主题外观

浅色/深色基础主题、主色/辅色及 Material 色板，偏好保存在本地 **SQLite** 数据库中。

### 工具 → 定时任务

内嵌 **Hangfire** 控制台（WebView2），与同一 SQLite 存储共用，并包含示例周期性任务。

### 日志 → 本地日志

查看应用 `Logs` 目录下 **Serilog** 滚动日志文件的尾部内容。

## :star: 模块

- **排序算法**
  - [x] 冒泡排序
  - [x] 冒泡排序 B
  - [x] 鸡尾酒排序
  - [x] 选择排序
  - [x] 插入排序
  - [x] 插入排序 B
  - [x] 希尔排序
  - [x] 堆排序
  - [x] 归并排序（递归）
  - [x] 归并排序（非递归）
  - [x] 快速排序
  - [x] 快速排序（随机枢轴）
  - [x] 双路快速排序
  - [x] 三路快速排序
  - [x] 计数排序
  - [x] 基数排序
  - [x] 梳排序
  - [x] 地精排序
  - [x] 煎饼排序
  - [x] 桶排序
  - [x] 循环排序

- **数据结构**
  - [x] 最大堆
  - [x] 二叉搜索树
  - [x] AVL 树
  - [x] 红黑树
  - [x] 跳表
  - [x] 2-3 树
  - [x] B+ 树
  - [x] 字典树
  - [x] B 树
  - [x] 伸展树

- **图算法**
  - [x] 图遍历可视化

- **分形**
  - [x] 分形树
  - [x] 科赫雪花
  - [x] 科赫曲线
  - [x] 龙曲线
  - [x] 康托尔集
  - [x] 希尔伯特曲线
  - [x] 谢尔宾斯基三角形
  - [x] 谢尔宾斯基地毯
  - [x] 巴恩斯利蕨
  - [x] 曼德博集合
  - [x] 茱莉亚集合

- **游戏**
  - [x] 日历拼图
  - [x] 迷宫
  - [x] 扫雷

## :hammer_and_wrench: 技术栈

| 层级 | 库 / 运行时 |
|------|-------------|
| **界面** | WPF、[MaterialDesignThemes](https://github.com/MaterialDesignInXAML/MaterialDesignInXamlToolkit) |
| **MVVM** | [CommunityToolkit.Mvvm](https://github.com/CommunityToolkit/dotnet) |
| **组合根** | [Volo.Abp](https://github.com/abpframework/abp)，Autofac DI |
| **图表 / 绘制** | [LiveCharts2](https://livecharts.dev/)、[SkiaSharp](https://github.com/mono/SkiaSharp) |
| **后台任务** | [Hangfire](https://www.hangfire.io/) + SQLite 存储，内嵌 Kestrel 控制台 |
| **数据** | [Microsoft.Data.Sqlite](https://learn.microsoft.com/zh-cn/dotnet/standard/data/sqlite/) |
| **日志** | [Serilog](https://serilog.net/)（按日滚动文件） |
| **目标框架** | `net11.0-windows` |

## :memo: 安装

### :zap: .NET 开发者

1. 安装 [.NET 11 SDK](https://dotnet.microsoft.com/zh-cn/download/dotnet/11.0)（Windows，含 WPF 工作负载）。
2. 若需使用 **工具 → 定时任务**，请安装 [WebView2 运行时](https://developer.microsoft.com/microsoft-edge/webview2/)（较新的 Windows 通常已预装）。
3. 使用 **Visual Studio 2022** 打开 `AlgoFun.sln`，或在命令行构建运行：

    ```bash
    git clone https://github.com/tracyma-05/AlgoFun.git

    cd AlgoFun

    dotnet restore
    dotnet build
    dotnet run --project src/AlgoFun/AlgoFun.csproj
    ```

## :file_folder: 仓库结构

```
AlgoFun/
├── AlgoFun.sln
├── src/AlgoFun/           # 主 WPF 应用
│   ├── Algo/              # 排序可视化
│   ├── DataStructures/    # 树与堆演示
│   ├── Graph/             # 图模型与 Skia 渲染
│   ├── FractalDrawing/    # 分形 Skia 渲染
│   ├── Games/             # 拼图、迷宫、扫雷
│   ├── Views/ / ViewModels/
│   └── appsettings.json
└── LICENSE.txt
```

## :ambulance: 许可证

本项目采用 MIT 许可证，详见 [LICENSE.txt](LICENSE.txt)。

## :racehorse: 联系

如有问题或建议，可通过以下方式联系：

- 邮箱：[zhongbin_ma@outlook.com](mailto:zhongbin_ma@outlook.com)

## :bug: 问题反馈

在 GitHub 提交 Issue：[AlgoFun Issues](https://github.com/tracyma-05/AlgoFun/issues)
