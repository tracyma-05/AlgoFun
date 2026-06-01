# AlgoFun

[中文](README.zh-CN.md)

<div align="center">

![LOGO](src/AlgoFun/Assets/Images/logo.png)

</div>

## :rocket: About

**AlgoFun** is a Windows desktop application built with **WPF** for learning algorithms and data structures through interactive visualization. It brings together animated **sorting algorithms**, interactive **data structure** demos, **graph** exploration, **fractal** drawing, and casual **games** in a single Material Design shell with side navigation.

The project continues the spirit of [Lemon Platform](https://github.com/tracyma-05/LemonPlatform) — focused on making computer science concepts tangible on the desktop — with a streamlined codebase on **.NET 11**.

## :sparkles: Features

### Main shell

A single main window with grouped navigation (Algorithms, Data Structures, Graph, Fractal, Games, Tools, Settings, Logs). Pages are discovered at runtime via `[NavigationRegister]` attributes and wired with MVVM.

### Sorting algorithms

Step-through bar-chart visualization for many classic and modern sorts. Adjust array size, speed, and replay the animation.

### Data structures

Interactive canvases for trees, heaps, and skip lists. Insert, delete, and rebalance where applicable and watch structure changes in real time.

### Graph traversal

Build a graph from text input, drag vertices on the canvas, set source/target, and run traversal with visual highlighting and pre/post-order output.

### Fractal drawing

Explore classic fractals (Koch snowflake, Hilbert curve, Mandelbrot set, Julia set, and more) rendered with **SkiaSharp**.

### Games

- **A Puzzle A Day** — calendar-style sliding puzzle
- **Maze** — maze generation and play
- **Minesweeper** — classic mine-sweeper

### Settings → Theme

Light/dark base theme, primary and secondary colors, and Material swatches. Preferences are persisted in a local **SQLite** database.

### Tools → Cron

Embedded **Hangfire** dashboard (WebView2) backed by the same SQLite store, with a sample recurring job for demonstration.

### Logs → Local-Logs

Tail **Serilog** rolling file logs from the application `Logs` folder.

## :star: Modules

- **Sorting algorithms**
  - [x] Bubble Sort
  - [x] Bubble Sort (variant B)
  - [x] Cocktail Sort
  - [x] Selection Sort
  - [x] Insertion Sort
  - [x] Insertion Sort (variant B)
  - [x] Shell Sort
  - [x] Heap Sort
  - [x] Merge Sort (recursive)
  - [x] Merge Sort (iterative)
  - [x] Quick Sort
  - [x] Quick Sort (random pivot)
  - [x] Quick Sort (two-way partition)
  - [x] Quick Sort (three-way partition)
  - [x] Counting Sort
  - [x] Radix Sort
  - [x] Comb Sort
  - [x] Gnome Sort
  - [x] Pancake Sort
  - [x] Bucket Sort
  - [x] Cycle Sort

- **Data structures**
  - [x] Max Heap
  - [x] Binary Search Tree
  - [x] AVL Tree
  - [x] Red-Black Tree
  - [x] Skip List
  - [x] 2-3 Tree
  - [x] B+ Tree
  - [x] Trie
  - [x] B-Tree
  - [x] Splay Tree

- **Graph**
  - [x] Graph traversal visualization

- **Fractal**
  - [x] Fractal tree
  - [x] Koch snowflake
  - [x] Koch curve
  - [x] Dragon curve
  - [x] Cantor set
  - [x] Hilbert curve
  - [x] Sierpiński triangle
  - [x] Sierpiński carpet
  - [x] Barnsley fern
  - [x] Mandelbrot set
  - [x] Julia set

- **Games**
  - [x] A Puzzle A Day
  - [x] Maze
  - [x] Minesweeper

## :hammer_and_wrench: Tech stack

| Layer | Libraries / runtime |
|-------|---------------------|
| **UI** | WPF, [MaterialDesignThemes](https://github.com/MaterialDesignInXAML/MaterialDesignInXamlToolkit) |
| **MVVM** | [CommunityToolkit.Mvvm](https://github.com/CommunityToolkit/dotnet) |
| **Composition** | [Volo.Abp](https://github.com/abpframework/abp), Autofac-backed DI |
| **Charts / drawing** | [LiveCharts2](https://livecharts.dev/), [SkiaSharp](https://github.com/mono/SkiaSharp) |
| **Background jobs** | [Hangfire](https://www.hangfire.io/) + SQLite storage, embedded Kestrel dashboard |
| **Data** | [Microsoft.Data.Sqlite](https://learn.microsoft.com/dotnet/standard/data/sqlite/) |
| **Logging** | [Serilog](https://serilog.net/) (rolling file sink) |
| **Target** | `net11.0-windows` |

## :memo: Installation

### :zap: .NET developer

1. Install the [.NET 11 SDK](https://dotnet.microsoft.com/download/dotnet/11.0) (Windows, with WPF workload).
2. Install [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) if you plan to use **Tools → Cron** (usually already present on recent Windows builds).
3. Open `AlgoFun.sln` in **Visual Studio 2022** (or build from the command line):

    ```bash
    git clone https://github.com/tracyma-05/AlgoFun.git

    cd AlgoFun

    dotnet restore
    dotnet build
    dotnet run --project src/AlgoFun/AlgoFun.csproj
    ```

## :file_folder: Repository layout

```
AlgoFun/
├── AlgoFun.sln
├── src/AlgoFun/           # Main WPF application
│   ├── Algo/              # Sorting visualizations
│   ├── DataStructures/    # Tree & heap demos
│   ├── Graph/             # Graph models & Skia renderers
│   ├── FractalDrawing/    # Fractal Skia renderers
│   ├── Games/             # Puzzle, maze, minesweeper
│   ├── Views/ / ViewModels/
│   └── appsettings.json
└── LICENSE.txt
```

## :ambulance: License

This project is licensed under the MIT License — see [LICENSE.txt](LICENSE.txt) for details.

## :racehorse: Contact

For questions or feedback:

- Email: [zhongbin_ma@outlook.com](mailto:zhongbin_ma@outlook.com)

## :bug: Issues

Report bugs or request features on GitHub: [AlgoFun Issues](https://github.com/tracyma-05/AlgoFun/issues)
