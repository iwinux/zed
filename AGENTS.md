# This fork

This is `iwinux/zed`, a fork of `zed-industries/zed` that aims to be a lean, capable code editor. The goals, decisions and progress live in `docs/fork/`. Start with `docs/fork/plans/2026-12-14.roadmap.md`: it lists every goal of the fork, its state and the plan that covers it. A plan covers one goal, so a finished plan is not a finished fork; report progress against the roadmap, and update it when a goal's state changes.

* Remotes: `origin` is the fork, `upstream` is Zed. Never push to `upstream` or open PRs/issues against `zed-industries/zed`; `upstream` has its push URL disabled on purpose.
* Removed, and out of scope: all AI features except edit prediction (agent, assistant, chat/model providers, MCP/context servers, skills), all collaboration (calls, channels, sharing, LiveKit/WebRTC/audio), and `settings_ui` (settings are edited as JSON). Edit prediction stays, along with the crates it needs (listed in the removal-analysis note). Never add a new dependency on a removed crate, and don't add features or UI the user didn't ask for.
* All work happens on `main`. There are no working branches: `slim` and `cleanup` were folded into `main` on 2026-12-14 and deleted, and nobody else uses the repository, so pushing unfinished work there is fine. `archive/upstream-main-2026-12-12` is a reference point, not a base.
* Keep upstream merges cheap: every line touched in code that stays is a future merge conflict. Prefer deleting whole crates/files and small, surgical edits; don't reformat, rename or reorganize upstream code you don't need to change.
* After removing an action or a setting, search `assets/keymaps/` and `assets/settings/default.json` for its name. The compiler doesn't see those files, and a key binding to a missing action makes Zed panic at startup (`load_default_keymap`). Both have happened: `skill_creator::*` and `git::ReviewDiff` bindings outlived their actions, and `default.json` kept the agent font keys.
* The fork tracks Zed's stable releases, not `upstream/main`. Sync by merging the newest stable tag (`vX.Y.Z`, never `-pre`) into `main`, then run `script/fork/check-removed-crates` to catch new dependencies on removed crates. Never rebase or force-push `main`.
* When resolving a merge conflict, never use `git checkout --ours`/`--theirs` on a file that also has upstream changes outside the conflict: it replaces the whole file and silently drops them (the `v1.33.0` merge lost the terminal's new menu entries this way, three files in one merge). Resolve the conflict hunks only; `git checkout -m <file>` brings the conflict back.

## Fork docs

* Plans go in `docs/fork/plans/`, findings and reference material in `docs/fork/notes/`. Name files `{YYYY-MM-DD}.{slug}.md`, using the creation date and a short kebab-case slug.
* A plan starts with a `Status:` line (`draft`, `accepted`, `in progress`, `done`, `superseded by …`). Update its status and checklist as work lands instead of writing a new plan; write a new plan when the approach changes.
* Notes are dated snapshots: record the commit they were measured at, and add a new note rather than rewriting an old one (fixing errors is fine).

## Dev environment traps

* The dev host is headless Linux, using the repo's Nix dev shell through a local, gitignored `.envrc`. The GUI can't run here; the user does GUI checks on a macOS host.
* Rust links through gcc even though the stdenv is clang. Crates that add clang-only flags when `CC` is exactly `clang` then fail to link (e.g. `alloca`: `undefined symbol: c_with_alloca`), so the dev shell's `shellHook` sets `CC` to clang's full path. If this error comes back, check `CC` first.
* The dev shell (`nix/modules/devshells.nix`) is trimmed so loading it never compiles Zed or its dependencies. Don't add anything built from this repo's sources (crane packages): those depend on the commit and get rebuilt on every commit.
* Every command runs through direnv. After editing `.envrc`, run `direnv allow <repo>` from outside the repo, because direnv blocks every command inside it until then. The local `.envrc` loads nix-direnv explicitly (Zellij panes lack `DIRENV_CONFIG`, which otherwise drops to direnv's uncached `use flake`) and sets `TMPDIR` to disk, because `/tmp` is RAM-backed.
* Run long builds and test runs (anything on the whole workspace; a full rebuild takes about 45 minutes) in a Zellij pane instead of a blocking command, using the `zellij` skill. Start a script with `direnv exec <repo>`, because the pane doesn't have the dev shell, and have it write each step's output and exit code to files, so the result can be read after the pane is gone. Zellij commands need `ZELLIJ_SOCKET_DIR=/tmp/zellij-$(id -u)`: the `.envrc` moves `TMPDIR`, which is where zellij looks for its sessions, so without it zellij reports "No active zellij sessions found".
* Never use `git worktree` in this repo. Each worktree needs its own `target/` (100+ GB), and the global `worktree.useRelativePaths` sets `extensions.relativeworktrees`, which Nix 2.24 can't read, so the dev shell stops loading. If that happens, run `git config --unset extensions.relativeworktrees`. Use branches or `git show <rev>:<path>` instead.
* Never run a full Nix garbage collection on this host. Delete specific store paths after showing the user the list.
* Cargo 1.100 uses a new `target/` layout: build-script output is in `target/debug/build/<crate>/<hash>/`, not `target/debug/build/<crate>-<hash>/`. Old-layout directories are stale.
* Not available on this host, so their tests are expected to fail: FHS paths such as `/bin/cat` and `/bin/sleep` (`remote`, `remote_server`, `node_runtime`), wasi-sdk (extension builds; `script/download-wasi-sdk` fetches it). The newest test note in `docs/fork/notes/` lists the failures that are expected.

# Rust coding guidelines

* Prioritize code correctness and clarity. Speed and efficiency are secondary priorities unless otherwise specified.
* Do not write organizational or comments that summarize the code. Comments should only be written in order to explain "why" the code is written in some way in the case there is a reason that is tricky / non-obvious.
* Prefer implementing functionality in existing files unless it is a new logical component. Avoid creating many small files.
* Avoid using functions that panic like `unwrap()`, instead use mechanisms like `?` to propagate errors.
* Be careful with operations like indexing which may panic if the indexes are out of bounds.
* Never silently discard errors with `let _ =` on fallible operations. Always handle errors appropriately:
  - Propagate errors with `?` when the calling function should handle them
  - Use `.log_err()` or similar when you need to ignore errors but want visibility
  - Use explicit error handling with `match` or `if let Err(...)` when you need custom logic
  - Example: avoid `let _ = client.request(...).await?;` - use `client.request(...).await?;` instead
* When implementing async operations that may fail, ensure errors propagate to the UI layer so users get meaningful feedback.
* Never create files with `mod.rs` paths - prefer `src/some_module.rs` instead of `src/some_module/mod.rs`.
* When creating new crates, prefer specifying the library root path in `Cargo.toml` using `[lib] path = "...rs"` instead of the default `lib.rs`, to maintain consistent and descriptive naming (e.g., `gpui.rs` or `main.rs`).
* Avoid creative additions unless explicitly requested
* Use full words for variable names (no abbreviations like "q" for "queue")
* Use variable shadowing to scope clones in async contexts for clarity, minimizing the lifetime of borrowed references.
  Example:
  ```rust
  executor.spawn({
      let task_ran = task_ran.clone();
      async move {
          *task_ran.borrow_mut() = true;
      }
  });
  ```

# Timers in tests

* In GPUI tests, prefer GPUI executor timers over `smol::Timer::after(...)` when you need timeouts, delays, or to drive `run_until_parked()`:
  - Use `cx.background_executor().timer(duration).await` (or `cx.background_executor.timer(duration).await` in `TestAppContext`) so the work is scheduled on GPUI's dispatcher.
  - Avoid `smol::Timer::after(...)` for test timeouts when you rely on `run_until_parked()`, because it may not be tracked by GPUI's scheduler and can lead to "nothing left to run" when pumping.

# GPUI

GPUI is a UI framework which also provides primitives for state and concurrency management.

## Context

Context types allow interaction with global state, windows, entities, and system services. They are typically passed to functions as the argument named `cx`. When a function takes callbacks they come after the `cx` parameter.

* `App` is the root context type, providing access to global state and read and update of entities.
* `Context<T>` is provided when updating an `Entity<T>`. This context dereferences into `App`, so functions which take `&App` can also take `&Context<T>`.
* `AsyncApp` and `AsyncWindowContext` are provided by `cx.spawn` and `cx.spawn_in`. These can be held across await points.

## `Window`

`Window` provides access to the state of an application window. It is passed to functions as an argument named `window` and comes before `cx` when present. It is used for managing focus, dispatching actions, directly drawing, getting user input state, etc.

## Entities

An `Entity<T>` is a handle to state of type `T`. With `thing: Entity<T>`:

* `thing.entity_id()` returns `EntityId`
* `thing.downgrade()` returns `WeakEntity<T>`
* `thing.read(cx: &App)` returns `&T`.
* `thing.read_with(cx, |thing: &T, cx: &App| ...)` returns the closure's return value.
* `thing.update(cx, |thing: &mut T, cx: &mut Context<T>| ...)` allows the closure to mutate the state, and provides a `Context<T>` for interacting with the entity. It returns the closure's return value.
* `thing.update_in(cx, |thing: &mut T, window: &mut Window, cx: &mut Context<T>| ...)` takes a `AsyncWindowContext` or `VisualTestContext`. It's the same as `update` while also providing the `Window`.

Within the closures, the inner `cx` provided to the closure must be used instead of the outer `cx` to avoid issues with multiple borrows.

Trying to update an entity while it's already being updated must be avoided as this will cause a panic.

`WeakEntity<T>` is a weak handle. It has `read_with`, `update`, and `update_in` methods that work the same, but always return an `anyhow::Result` so that they can fail if the entity no longer exists. This can be useful to avoid memory leaks - if entities have mutually recursive handles to each other they will never be dropped.

## Concurrency

All use of entities and UI rendering occurs on a single foreground thread.

`cx.spawn(async move |cx| ...)` runs an async closure on the foreground thread. Within the closure, `cx` is `&mut AsyncApp`.

When the outer cx is a `Context<T>`, the use of `spawn` instead looks like `cx.spawn(async move |this, cx| ...)`, where `this: WeakEntity<T>` and `cx: &mut AsyncApp`.

To do work on other threads, `cx.background_spawn(async move { ... })` is used. Often this background task is awaited on by a foreground task which uses the results to update state.

Both `cx.spawn` and `cx.background_spawn` return a `Task<R>`, which is a future that can be awaited upon. If this task is dropped, then its work is cancelled. To prevent this one of the following must be done:

* Awaiting the task in some other async context.
* Detaching the task via `task.detach()` or `task.detach_and_log_err(cx)`, allowing it to run indefinitely.
* Storing the task in a field, if the work should be halted when the struct is dropped.

A task which doesn't do anything but provide a value can be created with `Task::ready(value)`.

## Elements

The `Render` trait is used to render some state into an element tree that is laid out using flexbox layout. An `Entity<T>` where `T` implements `Render` is sometimes called a "view".

Example:

```
struct TextWithBorder(SharedString);

impl Render for TextWithBorder {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().border_1().child(self.0.clone())
    }
}
```

Since `impl IntoElement for SharedString` exists, it can be used as an argument to `child`. `SharedString` is used to avoid copying strings, and is either an `&'static str` or `Arc<str>`.

UI components that are constructed just to be turned into elements can instead implement the `RenderOnce` trait, which is similar to `Render`, but its `render` method takes ownership of `self` and receives `&mut App` instead of `&mut Context<Self>`. Types that implement this trait can use `#[derive(IntoElement)]` to use them directly as children.

The style methods on elements are similar to those used by Tailwind CSS.

If some attributes or children of an element tree are conditional, `.when(condition, |this| ...)` can be used to run the closure only when `condition` is true. Similarly, `.when_some(option, |this, value| ...)` runs the closure when the `Option` has a value.

## Input events

Input event handlers can be registered on an element via methods like `.on_click(|event, window, cx: &mut App| ...)`.

Often event handlers will want to update the entity that's in the current `Context<T>`. The `cx.listener` method provides this - its use looks like `.on_click(cx.listener(|this: &mut T, event, window, cx: &mut Context<T>| ...)`.

## Actions

Actions are dispatched via user keyboard interaction or in code via `window.dispatch_action(SomeAction.boxed_clone(), cx)` or `focus_handle.dispatch_action(&SomeAction, window, cx)`.

Actions with no data are defined with the `actions!(some_namespace, [SomeAction, AnotherAction])` macro call. Otherwise the `Action` derive macro is used. Doc comments on actions are displayed to the user.

Action handlers can be registered on an element via the event handler `.on_action(|action, window, cx| ...)`. Like other event handlers, this is often used with `cx.listener`.

## Notify

When a view's state has changed in a way that may affect its rendering, it should call `cx.notify()`. This will cause the view to be rerendered. It will also cause any observe callbacks registered for the entity with `cx.observe` to be called.

## Entity events

While updating an entity (`cx: Context<T>`), it can emit an event using `cx.emit(event)`. Entities register which events they can emit by declaring `impl EventEmitter<EventType> for EntityType {}`.

Other entities can then register a callback to handle these events by doing `cx.subscribe(other_entity, |this, other_entity, event, cx| ...)`. This will return a `Subscription` which deregisters the callback when dropped.  Typically `cx.subscribe` happens when creating a new entity and the subscriptions are stored in a `_subscriptions: Vec<Subscription>` field.

## Build guidelines

- Use `./script/clippy` instead of `cargo clippy`

# Commit hygiene

- Use a clear, correctly capitalized, imperative title (for example, `Fix crash in project panel`), with no conventional-commit prefix (`fix:`, `feat:`, …) and no trailing punctuation.
- Optionally prefix the title with a crate name when one crate is the clear scope (for example, `git_ui: Remove commit message generation`). Use `fork:` for fork-only infrastructure and docs.
- Keep removals and behavior changes in separate commits, so each one can be reverted or re-applied after an upstream merge on its own.

# Rules Hygiene

These `AGENTS.md` files are read by every agent session. Keep them high-signal.

## After any agentic session
If you discover a non-obvious pattern that would help future sessions, list it under **"Suggested AGENTS.md additions"** in your final report to the user. Do **not** edit `AGENTS.md` inline during normal feature/fix work. The user decides what gets merged.

## High bar for new rules
Editing or clarifying existing rules is always welcome. New rules must meet **all three** criteria:
1. **Non-obvious** — someone familiar with the codebase would still get it wrong without the rule.
2. **Repeatedly encountered** — it came up more than once (multiple hits in one session counts).
3. **Specific enough to act on** — a concrete instruction, not a vague principle.

Rules that apply to a single crate belong in that crate's own `AGENTS.md` file, not the repo root.

## What NOT to put in `AGENTS.md`
Avoid architectural descriptions of a crate (module layout, data flow, key types). These go stale fast and the agent can gather them by reading the code. Rules should be **traps to avoid**, not **maps to follow**.

## No drive-by additions
Rules emerge from validated patterns, not one-off observations. The workflow is:
1. Agent notes a pattern during a session.
2. The user validates the pattern.
3. A dedicated commit adds the rule with context on *why* it exists.
