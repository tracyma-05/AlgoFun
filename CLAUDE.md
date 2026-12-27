# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Cargo workspace: the algorithms are in `crates/`, the desktop app (GPUI, Windows) in `app/algofun`.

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

- **Rust (GPUI, egui)**: break `Rc` / `Arc` cycles with `Weak`, and capture weak entity handles in long-lived
  closures and tasks; close Win32 handles and GDI objects through a `Drop` guard; avoid needless `clone()` and
  allocation per frame; request a repaint only when something changed.
- **Web (TypeScript, JavaScript)**: clean up listeners, timers, observers, subscriptions and in-flight requests on
  unmount; revoke object URLs; avoid needless re-renders and oversized bundles.

### Verify, do not guess

- For a performance fix, measure before and after and report the numbers. If it was not measured, say so.
- For a suspected leak, repeat the action (open and close, start and stop) and confirm that memory, handles or object
  counts settle. Add a regression test where the project already has a way to do it.
- Do not trade correctness or readability for a speed-up that has no measurable effect.
