# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Two versions live here

- **AlgoFun 2 (Rust, current)**: Cargo workspace in `crates/` and `app/algofun`. New work goes here.
- **AlgoFun 1 (WPF, kept until version 2 replaces it)**: `src/`, `tools/`, `AlgoFun.sln`. Everything below "WPF version" is about it.

### Rust version

```powershell
cargo run -p algofun                 # set ALGOFUN_DATA_DIR to keep test runs away from %APPDATA%\AlgoFun
cargo test --workspace               # the app's tests open every algorithm and paint it
./scripts/publish-local.ps1          # release build to C:\Data\publishes\algofun
./scripts/release.ps1                # publishes to Next Hub; only when the user asks for a release
```

- Same architecture as Next.Calculator: crates without any UI dependency, one GPUI app, colors only from `next-theme` (`Palette`, git tag in `Cargo.toml`). Design and scope: `docs/PLAN.md`.
- Algorithms run to the end and record their steps (`algo_steps::trace::Trace` for cells and bars, `algo_steps::scene::Frame` for nodes); the UI only plays them back. Never put timing or drawing into an algorithm.
- Colors have meanings, not values: algorithms use `algo_steps::Role`, `app/algofun/src/ui/roles.rs` maps them to colors. A test checks their contrast in light and dark.
- To add an algorithm: implement and register it in its crate, then describe it in `algo-catalog` under the same `id`. Tests fail when one of the two is missing.
- Self-update through Next Hub (app key `algofun`): `update.rs` does the work, `updater.rs` holds the state, `ui/update.rs` the dialog, all kept in step with Next.Calculator. A tag `vX.Y.Z` on `master` runs `.github/workflows/release.yml`. To try an update, point `ALGOFUN_UPDATE_URL` of a release build at a local manifest.
- The UI is Chinese. Identifiers, comments and commit messages are English.
- Page keys (play, step, seek) only work while the picture has the focus: ancestors see key events before text inputs.

# WPF version

## What this is

**AlgoFun 1** is a Windows-only **WPF desktop app** (`.NET 11`, `net11.0-windows`) for visualizing algorithms and data structures: animated sorts, interactive tree/heap/skip-list canvases, graph traversal, fractal drawing, and a few games (Puzzle, Maze, Minesweeper). It uses a Material Design shell with reflection-driven side navigation and MVVM.

The single project is `src/AlgoFun/AlgoFun.csproj`. `tools/CycleSortTest` is a throwaway console scratchpad and is **not** part of `AlgoFun.sln` — there is no formal test project.

## Commands

```powershell
dotnet restore
dotnet build
dotnet run --project src/AlgoFun/AlgoFun.csproj    # launches the WPF app (Windows + WPF workload required)
```

Build requires the **.NET 11 SDK with the WPF workload** on Windows. Several packages are prerelease (`Microsoft.Data.Sqlite`, `SkiaSharp.Views.WPF`, MaterialDesign `*-ci*`) — keep versions pinned as in the csproj. **Tools → Cron** additionally needs the WebView2 Runtime.

There is no test runner. To exercise an algorithm in isolation, copy it into the `tools/CycleSortTest` console project (or a new one under `tools/`) and `dotnet run` it.

## Composition & startup

- **DI is ABP + Autofac**, not the host's default container. `App.OnStartup` (`src/AlgoFun/App.xaml.cs`) bootstraps `AbpApplicationFactory.CreateAsync<WpfModule>(...)`, stores the provider in the static `App.ServiceProvider`, shows a splash + tray icon, then resolves and shows `MainWindow`. Serilog (rolling file sink in `Logs/`) and global exception handlers are wired before anything else.
- `WpfModule` (`src/AlgoFun/WpfModule.cs`) is the ABP root module — registers SQLite/Hangfire/theme services, manually registers ViewModels as transient, runs the two assembly scanners (below), and installs a global `FrameworkElement.Loaded` class handler that auto-wires every view's DataContext.

## Two attribute-driven registration systems (the core pattern)

Most features are discovered by reflection at startup via `ServiceCollectionKeyedExtensions` — **adding a feature usually means adding a class with an attribute, not editing a registry.**

1. **`[KeyedService("Key", typeof(IServiceInterface), lifetime)]`** → `AddKeyedServicesFromAssembly`. Used for the algorithm/render implementations (e.g. every sort: `[KeyedService("BubbleSort", typeof(IVisualizationSort))]`). Resolved later with `GetRequiredKeyedService<IVisualizationSort>("BubbleSort")`.

2. **`[NavigationRegister("Group/Name", region, typeof(UserControl), "GroupIcon/ItemIcon", lifetime, DisplayOrder = N)]`** on a **View** class → `AddNavigationServiceFromAssembly` + `AddRouteServiceFromAssembly`. This both registers the view as a keyed `UserControl` (key = `"{Name}.{Region}"`) and builds the navigation tree in `Constants.NavigationItems`.
   - `RegisterGroup` **must** be `"Group/Name"` (exactly one `/`) or startup throws.
   - One View can carry many `[NavigationRegister]` attributes — e.g. `SortVisualizationView` declares ~20, one per sort, all pointing at the same control (see `Views/Algo/SortVisualizationView.xaml.cs`). The route name (`BubbleSort`, etc.) is what the ViewModel uses to pick the keyed algorithm.
   - `DisplayOrder` sorts both top-level groups (by group min) and items; ties fall back to stable scan order.

Route/group string constants live in `Commons/Constants.cs`. **Human-readable (Chinese) menu labels are not in the constants** — they come from `SortAlgorithmNames.GetDisplayName/GetGroupDisplayName` and `FractalDrawing/FractalAlgorithmNames.cs`. The UI is Chinese-facing; algorithm descriptions and complexity write-ups (in `SortStaticAnalysis`) are authored in Chinese.

## Navigation & MVVM wiring

- **`NavigationService`** (`Infrastructures/Navigations/`) holds regions, routes, and current views. `Navigate(routeName)` resolves the keyed `UserControl`, auto-wires its VM, and swaps it into a `ContentControl` or custom `TabControl` region. Views implementing `INavigationAware` get `OnNavigatedTo/From` callbacks.
- **`ViewModelLocator.AutoWireViewModel`** (`Infrastructures/ViewModelLocator.cs`) is convention-based: it maps a view type to its VM by replacing `.Views.` → `.ViewModels.` in the namespace and appending `Model` (if the type ends in `View`) or `ViewModel`. It resolves the VM from a **fresh DI scope** that is disposed on the view's `Unloaded` event. So View↔ViewModel pairing is by namespace/name convention — keep `Views/X/FooView` paired with `ViewModels/X/FooViewModel`.
- ViewModels derive from `Models/ViewModelBase.cs` and use **CommunityToolkit.Mvvm** (`[ObservableProperty]`, `[RelayCommand]`).

## Visualization rendering

Two distinct rendering stacks:

- **Sorts → LiveCharts2.** Implement `IVisualizationSort` by extending `Sorts/Basic/VisualizationSortBase`. The base handles data generation (`GenerationDataType`: Random / NearlyOrdered / Identical), the `ColumnSeries` chart, `Swap`, and `Delay()`. Your `Run()` mutates `Numbers`, recolors `ObservablePoints` (current/sorted/unsorted), and `await Delay()` between steps to animate. `GenerateSortStaticAnalysis()` supplies the complexity/description/example-code panel.
- **Fractals, graph, data structures → SkiaSharp.** Custom `SKElement`-derived controls paint via `PaintSurface(SKSurface, SKImageInfo)`. Fractals implement `INextRender` / extend `NextRenderBase` (`FractalDrawing/Renders/`); setting `ExpectDepth`/`Width`/`Height` fires `RefreshRequested` to trigger a repaint. Data-structure renders live in `DataStructures/DataRenders/` with layout helpers in `DataStructures/Visual/`.
- **L-System fractals** (work in progress on `master`): `LSystemEngine` expands an axiom via `LSystemDefinition.Productions`, then turtle-walks the string into line segments. New renders (`FractalPlantRender`, `GosperCurveRender`, `PeanoCurveRender`) build on it through `LSystemRenderHelper`. When adding an L-System fractal, also register it in `FractalAlgorithmNames` (ordered list + Chinese display name).

## Persistence & background work

- **SQLite** is the single local store, resolved through `Infrastructures/Data/AppSqlitePaths.ResolveDatabaseFile(config)` from `appsettings.json` (`App:SqliteDatabasePath`; empty = default location). It backs both theme preferences (`Services/Theming/AppThemePreferencesSqliteStore`) and Hangfire.
- **Hangfire** runs an embedded Kestrel dashboard (`Services/Hangfire/HangfireLocalDashboardHost`) shown in WebView2 under Tools → Cron, with `SampleCronJobs` as a demo recurring job. `WpfModule.OnApplicationInitialization` starts the dashboard and registers the job; `OnApplicationShutdown` tears it down.
- Theme changes go through `IAppThemeService`; the persisted snapshot is re-applied on startup in `App.OnStartup`.

## No memory leaks, high performance

This applies to every change, small ones included. Check the code against these lists once it is written, fix what
fails, and mention any trade-off in the reply.

### Memory

- [ ] Everything acquired is released on every path, errors and early returns included: files, streams, sockets,
      processes, timers, watchers, bitmaps, native handles.
- [ ] Every subscription to something longer-lived (event, timer, observer, static or singleton) is removed when the
      subscriber goes away.
- [ ] Every cache, history, log, queue and channel has a size limit or an eviction policy.
- [ ] Long-running work can be cancelled, and stops when its window, page, component or request ends.
- [ ] Large files and payloads are streamed or paged, and images are decoded at their display size.

### Performance

- [ ] No I/O, process start or long computation on the UI thread or in a render function; no blocking calls in async code.
- [ ] No repeated expensive work in loops, rendering or frequent events: compute once, batch, debounce or throttle.
- [ ] No N+1 queries. Queries select only the needed columns, are paged, and filter on indexed columns.
- [ ] Long lists are virtualized and updated incrementally.
- [ ] The start-up path stays light; load lazily what is not needed for the first screen.
- [ ] Expensive clients (HTTP, database pools) are reused, never created per call.

### By stack

- **.NET (Avalonia, WPF, ASP.NET Core)**: pair every `+=` on a longer-lived object with `-=`; use `using` /
  `await using`; no `.Result` / `.Wait()`; pass `CancellationToken` through; use `[GeneratedRegex]` and
  `StringBuilder` on hot paths.

### Verify, do not guess

- For a performance fix, measure before and after and report the numbers. If it was not measured, say so.
- For a suspected leak, repeat the action (open and close, start and stop) and confirm that memory, handles or object
  counts settle. Add a regression test where the project already has a way to do it.
- Do not trade correctness or readability for a speed-up that has no measurable effect.
