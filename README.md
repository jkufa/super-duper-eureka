# Retirement Planner

A native macOS app for projecting savings across accounts. Compare returns, inspect individual deposits and interest, and update balances from Fidelity through SnapTrade Personal.

![Portfolio forecast with example accounts](implementation/rust-redesign/portfolio.png)

## Start a plan

Open Retirement Planner and choose **Connect Fidelity**, **Add manually** or **Open example**. The example uses fictional accounts and discards edits when you exit.

1. For Fidelity, create a [SnapTrade Personal API key](https://docs.snaptrade.com/docs/personal-api-key) with two-factor authentication enabled. Enter the client ID and consumer key in the app and choose **Verify and save key**. macOS Keychain stores the pair.
2. If your accounts are already visible, skip sign-in. Otherwise choose **Connect Fidelity** and authorize read-only access in the browser. Return to the app and choose **Refresh accounts**.
3. Choose **Add to plan** for each account or **Link existing** for a balance you entered manually. Select an account to add contributions and set its type. Use **Edit assumptions** to adjust salary, returns and the end date.

The app checks for new balances on launch, every six hours while open and on demand. [Fidelity data can lag by 24 hours](https://support.snaptrade.com/brokerages?p=ad8feaa69a1c83eca04301cfac6e5071&pm=s). NetBenefits requires a retail Fidelity account. Check the displayed fetch date. Linked balances assume deposits dated that day have posted. Use **Count separately** if they haven't.

One local plan is saved automatically in `~/Library/Application Support/Retirement Planner/plan.json`. It contains personal financial data in plain JSON. See the [desktop guide](implementation/rust-redesign/05-desktop.md) for defaults, backup and reconnection.

## Try the designs

Choose **Open example**, then use **Design** at the bottom of the sidebar. The arrows cycle through the designs. The macOS Design menu and shortcuts select one directly.

| ⌘0 | ⌘1 | ⌘2 | ⌘3 | ⌘4 | ⌘5 | ⌘6 |
| --- | --- | --- | --- | --- | --- | --- |
| Index | Contour | Mosaic | Type | Timeline | Cadence | Assembly |

Hover a Mosaic tile to highlight its series, or drag Timeline’s ruler to inspect a year. The chart mode, selected account and expanded calculations stay in place as you switch. The app opens with Index each time. Choosing a design leaves your saved plan untouched.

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
