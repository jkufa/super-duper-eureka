# Retirement Planner

A native macOS app for projecting savings across accounts. Compare returns, inspect individual deposits and interest, and update balances from Fidelity through SnapTrade Personal.

![Portfolio forecast with example accounts](implementation/rust-redesign/portfolio.png)

## Start a plan

Open Retirement Planner and choose **Connect Fidelity**, **Add manually** or **Open example**. The example uses fictional accounts and discards edits when you exit.

For a manual account, choose a preset such as **Roth IRA**, type your balance and press Return. You can enter a monthly contribution or override the plan return before saving.

1. For Fidelity, create a [SnapTrade Personal API key](https://docs.snaptrade.com/docs/personal-api-key) with two-factor authentication enabled. Enter the client ID and consumer key in the app and choose **Verify and save key**. macOS Keychain stores the pair.
2. If your accounts are already visible, skip sign-in. Otherwise choose **Connect Fidelity** and authorize read-only access in the browser. The app checks for accounts when you return. If discovery takes longer, it keeps checking for up to ten minutes.
3. Review the suggested account types and balances. Choose **Add to plan** to use the plan return, or **Customize** to rename an account, change its type, set a return or enter a monthly contribution. **Add all** is available when the app can distinguish the accounts and there are no manual balances to match.
4. For a balance you already entered manually, choose **Link existing** to keep your settings and avoid counting it twice. Select an account to edit its contribution schedule. Use **Edit assumptions** to adjust salary, returns and the end date.

The app checks for new balances on launch, every six hours while open and on demand. [Fidelity data can lag by 24 hours](https://support.snaptrade.com/brokerages?p=ad8feaa69a1c83eca04301cfac6e5071&pm=s). NetBenefits requires a retail Fidelity account. Check the displayed fetch date. Linked balances assume deposits dated that day have posted. Use **Count separately** if they haven't.

One local plan is saved automatically in `~/Library/Application Support/Retirement Planner/plan.json`. It contains personal financial data in plain JSON. See the [desktop guide](implementation/rust-redesign/05-desktop.md) for defaults, backup and reconnection.

## Switch designs

The planner opens in **Index** (⌘0). Press **⌘2** for **Mosaic**, or choose either view from the **Design** menu. Switching keeps the current plan, account and chart mode. Close any open editor or confirmation first.

In Mosaic, open the example to explore a sample plan. Hover over a tile or its legend entry to highlight the same account in the chart. Growth shows starting balance, deposits and interest. Return range shows independent scenarios.

Run `cargo run --locked -p retirement-app --features mosaic-preview` for an offline session with fixed example accounts and temporary edits. This build skips saved plans, Keychain and Fidelity connections.

## Show the app without your balances

Open **Settings** (⌘,) and turn on **Obfuscate mode** to replace every dollar amount with dots. Account names, percentages, dates and chart shapes stay visible. The choice persists until you turn it off.

## Build on macOS

Install Xcode, CMake, the pinned Rust toolchain and the tools in the [justfile](justfile). If Xcode lacks the Metal compiler, run `xcodebuild -downloadComponent MetalToolchain`.

```sh
just check
./packaging/macos/package.sh --install
open "$HOME/Applications/Retirement Planner.app"
```

Use `just app` to run from source, `just package` to build a local bundle without installing it and `just screens` to render example screens in `target/screens`. See [packaging](packaging/macos/README.md) for signing and installation details.

## Workspace

- [Desktop](crates/app) owns the native UI, plan and refresh schedule.
- [Sync](crates/sync/README.md) handles read-only SnapTrade requests and Keychain access.
- [Core](crates/core) validates and projects scenarios without access to files, networks or the system clock.
- [CLI](crates/cli) runs scenarios from JSON. The examples below project a portfolio and trace one account.

```sh
cargo run -p retirement-cli -- --scenario crates/cli/examples/basic.json --today 2026-01-01
cargo run -p retirement-cli -- --scenario crates/cli/examples/daily.json --today 2026-02-01 --trace brokerage
```
