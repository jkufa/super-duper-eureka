# macOS app

Read the GPUI Kit and GPUI sources matching `Cargo.lock` before using an API. Check Zed's issues before adding a workaround. Use `just test -p retirement-app` for focused tests and `cargo run --release -p retirement-app` for a native check.

## State and rendering

- Give each piece of mutable state one owner. Keep input drafts separate from validated scenarios. Pass an explicit date to core and derive displayed figures from its projections. Keep financial calculations in core.
- Use an `Entity<T>` for state that outlives a frame and `RenderOnce` for stateless components built from values. Keep render methods limited to composing elements. Start work from actions or state transitions. Never open files, run a projection or register subscriptions on every render.
- Use the callback's inner `cx`. Avoid re-entering an entity update. Call `cx.notify()` when a change affects rendering. Use typed actions for commands shared by buttons and shortcuts.
- Name views for their role, actions with verbs and handlers for the operation. Follow GPUI's `window, cx` argument order, then callbacks. Give interactive elements meaningful accessible names and stable IDs scoped by account or rule ID. Never key a list by position or editable text.
- Keep focus and scroll handles across frames. Use one scroll owner per region. Virtualise long lists and request detailed traces only when needed. Measure performance in release builds using representative scenarios.

## Visual system

- Use the shared palette and initializer in `src/design.rs` for the app, test fixtures and Metal captures. Update the Kit theme with `Theme::update` so scrollbars, inputs and overlays share its tokens.
- Keep app surfaces, focus borders, controls and chart swatches square. Preserve keyboard focus indicators and the chart crosshair. Check the 1000 × 650 minimum with `cargo run --locked -p retirement-app --features screens -- --screens --compact` and inspect `target/screens/compact`.

## Lifetimes and background work

- Store subscriptions and cancellable tasks with their owner. Dropping the handle ends the subscription or cancels the task. Await work or retain its handle. Detach only work that must outlive the view, with explicit error handling.
- Use weak handles for back-references and callbacks that may outlive a view. Keep entity and window access on the foreground thread. Move owned inputs to background work and release borrows before awaiting.
- Before applying a result, check the target still exists and the request still matches the current scenario and inputs. Ignore stale completions. Show actionable failures without exposing credentials or financial data in logs.

## Verification

- Unit test draft conversion and state transitions with fixed dates and local fixtures. Exercise asynchronous failure, cancellation and stale responses without real accounts, secrets or network calls.
- Use `#[gpui_kit::test]` with `TestAppContext` for headless interaction tests. Drive real clicks, keyboard and focus changes through stable IDs. Assert user-visible state or layout after the interaction. Re-query snapshots after a change.
- Use GPUI's executor timers or the test harness's `wait_for` for deferred effects. Avoid wall-clock sleeps. Run `just screens` to inspect native Metal output in `target/screens` with example data. Check the installed build separately and report anything unverified.

## Lessons From Review

- Exercise native application termination with a write queued, as well as keyboard quit and window close. Verify the persisted result after shutdown returns.
- Preserve a deposit cutoff chosen for a fetch day across refresh, restart and relink. Exercise both same-day and next-day updates.
- During portal discovery, test a transient request failure followed by success within the original retry window.
- Compare displayed period flows with the engine’s segment totals at rounding boundaries. Subtracting two cumulative floats can change the displayed dollar.
