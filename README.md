# AlgoFun

[中文](README.zh-CN.md)

<div align="center">

![LOGO](docs/logo.png)

</div>

## :rocket: About

**AlgoFun** is a Windows desktop app that draws algorithms and data structures at work. Play, pause, go back or jump to any
step; every step is explained in one sentence. The user interface is in Chinese.

Version 2.0 is a rewrite in **Rust** with [GPUI](https://www.gpui.rs); its look comes from
[Next.Theme](https://github.com/tracyma-05/Next.Theme). The WPF version (1.x) is gone; its last state is in
the git history (`git log -- src/AlgoFun`).

## :sparkles: What is in it

117 algorithms in 10 categories. The full list is in [docs/PLAN.md](docs/PLAN.md) (Chinese).

| Category | Count | Examples |
| --- | --- | --- |
| Sorting | 27 | quick, merge, heap, shell, radix, Timsort, bitonic |
| Searching | 8 | binary, interpolation, exponential, Fibonacci |
| Strings | 6 | KMP, Boyer–Moore, Rabin–Karp, Manacher |
| Dynamic programming | 9 | knapsack, edit distance, longest common subsequence, Floyd–Warshall |
| Backtracking and recursion | 5 | N queens, Sudoku, knight's tour, Tower of Hanoi |
| Number theory | 4 | sieve of Eratosthenes, linear sieve, Euclid, modular power |
| Data structures | 20 | red–black tree, B+ tree, skip list, hash tables, segment tree, union–find |
| Graphs and geometry | 15 | Dijkstra, Kruskal, strongly connected components, max flow, convex hull |
| Fractals | 19 | Mandelbrot, Julia, Koch snowflake, Barnsley fern, Newton |
| Games | 4 | calendar puzzle, maze, Minesweeper, game of life |

## :keyboard: Keys

| Keys | What they do |
| --- | --- |
| Ctrl+0, Ctrl+1 … Ctrl+9 | overview, the first nine categories |
| Ctrl+F | search; Enter opens the first result |
| F1 | show or hide the explanation |
| Space, ← →, Home, End | play or pause, one step, start, end (while the picture has the focus) |
| + − 0 | zoom in, zoom out, reset (fractals and data structures) |

## :memo: Build

Windows and [rustup](https://rustup.rs) are needed; the toolchain is pinned in `rust-toolchain.toml` and installs itself.

```powershell
cargo run -p algofun
cargo test --workspace
./scripts/publish-local.ps1
```

Settings and logs are in `%APPDATA%\AlgoFun`; the environment variable `ALGOFUN_DATA_DIR` moves them.

## :arrows_counterclockwise: Updates

AlgoFun looks for a new version 20 seconds after it starts and every 12 hours, and installs it when you agree. The palette button
in the title bar opens a menu where you can check now or turn this off. How a version is released: [docs/PLAN.md](docs/PLAN.md) (Chinese).

## :ambulance: License

This project is licensed under the MIT License — see [LICENSE.txt](LICENSE.txt) for details.

## :racehorse: Contact

For questions or feedback:

- Email: [zhongbin_ma@outlook.com](mailto:zhongbin_ma@outlook.com)

## :bug: Issues

Report bugs or request features on GitHub: [AlgoFun Issues](https://github.com/tracyma-05/AlgoFun/issues)
