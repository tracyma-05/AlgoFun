# AlgoFun

[中文](README.zh-CN.md)

<div align="center">

![LOGO](docs/logo.png)

</div>

## :rocket: About

**AlgoFun** draws algorithms and data structures at work, as a Windows desktop app and as a web page. Play, pause, go back or jump to any
step; every step is explained in one sentence. The user interface is in Chinese.

**In the browser: <https://www.lemontree.asia/algofun/>** (sign-in required)

Version 2.0 is a rewrite in **Rust** with [GPUI](https://www.gpui.rs); its look comes from
[Next.Theme](https://github.com/tracyma-05/Next.Theme). The web page is made with React and runs the same algorithms, compiled
to WebAssembly. The WPF version (1.x) is gone; its last state is in
the git history (`git log -- src/AlgoFun`).

## :sparkles: What is in it

123 algorithms in 10 categories. The full list is in [docs/PLAN.md](docs/PLAN.md) (Chinese).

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
| Games | 10 | calendar puzzle, Minesweeper, lights out, sudoku, bulls and cows, five in a row, Chinese chess, Go, maze, game of life |

## :keyboard: Keys

In the desktop app; the web page has Space, the arrows, Home, End, + − 0, and / for the search.

| Keys | What they do |
| --- | --- |
| Ctrl+0, Ctrl+1 … Ctrl+9 | overview, the first nine categories |
| Ctrl+F | search; Enter opens the first result |
| F1 | show or hide the explanation |
| Space, ← →, Home, End | play or pause, one step, start, end (while the picture has the focus) |
| + − 0 | zoom in, zoom out, reset (fractals and data structures) |

## :memo: Build

### Desktop

Windows and [rustup](https://rustup.rs) are needed; the toolchain is pinned in `rust-toolchain.toml` and installs itself.

```powershell
cargo run -p algofun
cargo test --workspace
./scripts/publish-local.ps1
```

Settings and logs are in `%APPDATA%\AlgoFun`; the environment variable `ALGOFUN_DATA_DIR` moves them.

### Web

[Node.js](https://nodejs.org) 22.18 or later and rustup are needed. Once, in the root of the repository:

```powershell
rustup target add wasm32-unknown-unknown
```

Then, in `web/`:

```powershell
npm ci
npm run wasm     # compiles the algorithms; again after every change in crates/
npm run dev      # http://localhost:5176
npm test
npm run build    # everything, into web/dist
```

`web/dist` is a static site without a server part: every unknown address has to answer with `index.html`. For a sub-path set
`VITE_BASE`, for example to `/algofun/`, before the build. Once opened, the page also works offline.
How it is deployed: [docs/PLAN.md](docs/PLAN.md) (Chinese).

Cargo asks for the private repository Next.Theme even here. Without access to it, compile the algorithms from a copy without the
desktop app: run `bash deploy/workspace.sh` in the root, then `npm run wasm -- --manifest-path target/web-workspace/Cargo.toml`.

## :arrows_counterclockwise: Updates

The desktop app looks for a new version 20 seconds after it starts and every 12 hours, and installs it when you agree. The palette button
in the title bar opens a menu where you can check now or turn this off. How a version is released: [docs/PLAN.md](docs/PLAN.md) (Chinese).

## :ambulance: License

This project is licensed under the MIT License — see [LICENSE.txt](LICENSE.txt) for details.

## :racehorse: Contact

For questions or feedback:

- Email: [zhongbin_ma@outlook.com](mailto:zhongbin_ma@outlook.com)

## :bug: Issues

Report bugs or request features on GitHub: [AlgoFun Issues](https://github.com/tracyma-05/AlgoFun/issues)
