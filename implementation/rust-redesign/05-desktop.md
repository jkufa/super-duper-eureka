# Desktop app and Fidelity sync

## Step 5 · Native plan

The app runs on macOS with GPUI Kit 0.13.0 and its matching GPUI backend. The kit supplies native controls, assets, charts and headless interaction tests. UUID v4 gives accounts and contributions stable identities across edits. The standard library lacks these UI and identifier facilities. The tracing and tracing-subscriber crates write structured app events locally. Existing workspace libraries cover dates and JSON.

The app saves one plan. New plans end on January 1 of the current year plus 30. They start with a 6% annual return, a range of two percentage points either side, monthly compounding and zero salary. These are editable examples. The end date is exclusive. A saved date stays fixed as time passes.

- Choose a 401(k), Roth IRA, traditional IRA, brokerage or HSA preset to fill the name and category and move focus to the balance. Switching presets preserves a custom name. Manual balances default to today. Override the annual return or exclude an account from the portfolio. Excluded accounts keep their own forecast.
- When adding a manual or linked account, a positive monthly contribution creates a fixed month-end rule starting today. A blank or zero amount leaves the schedule empty. The linked balance’s deposit cutoff still applies. A blank return follows future changes to the plan rate.
- Add one-time, monthly or annual deposits. Choose a fixed amount or a percentage of a specified pay basis. Recurring rules can grow from a fixed start date. Pause a rule to keep it for later.
- Compare accounts, growth and return ranges. For more than six accounts the chart groups all but the first five. The breakdown keeps every account. Select an account, expand a year, then open a month to inspect the calculation for the selected return band.
- The [Mosaic view](../../README.md#explore-mosaic) pairs the allocation tiles with the chart. Hover over a tile or legend entry to highlight its series.
- The example plan runs in memory. Exit it to restore the original plan.

The app validates a candidate through core before saving, writes a private temporary file, and renames it over the previous file. A lock prevents concurrent writers. Close the app before backing up or restoring `~/Library/Application Support/Retirement Planner/plan.json`. Treat the copy as sensitive. It contains balances, dates, rules, connection references and salary. The local Keychain stores credentials separately. The app strips its link metadata before calling core. Keep JSON logs free of credentials, portal links and account data.

## Step 6 · Read-only Fidelity balances

Follow [setup](../../README.md#start-a-plan). See the [sync contract](../../crates/sync/README.md) for API sources, field validation and dependency choices. Imports include eligible USD investments. The app suggests an editable category from the account type and display name. Unknown labels fall back to Other. Categories do not affect the calculation. No trading, transaction import or paid refresh request is involved.

- New balances appear under **Ready to add** and in a sidebar count. **Add to plan** accepts the suggested name and category with the plan rate and no deposits. **Customize** opens an unsaved draft with the balance and fetch date locked. Cancel leaves the plan unchanged. Refresh never reclassifies a saved account.
- **Add all** saves multiple new accounts together and opens the portfolio. It requires distinct institution identities and no manual accounts to reconcile. When an identity is missing, check for duplicates across logins and add each account individually.
- Refresh at launch, every six hours while open, or with **Refresh accounts**. Check once when the window regains focus after sign-in. While the portal is pending, retry about once a minute for ten minutes. Account discovery can finish after browser sign-in.
- Keep the last usable balance on missing, invalid or older data. Use the local date of SnapTrade's fetch time as the projection start. Dates before today produce an estimate. At midnight, recheck the date before applying deferred data and again after an asynchronous save.
- The optional core account flag `balanceIncludesDeposits` defaults to false for ordinary files. True skips deposits whose resolved date equals `balanceAsOf`. Later recurrences keep their growth anchor. Linked accounts start each new fetch day with this flag on. The fetch time cannot establish whether a specific deposit posted. **Count separately** changes the assumption for that date. **Already included** restores it.
- **Link existing** replaces the manual balance and date and retains the account's rules, name and return. When the institution supplies a stable account identifier, the app hashes it with the institution ID to detect joint accounts and offer **Relink** across connections. Without it, check for duplicates across logins manually. If two existing links later match, the second included copy is excluded. Review both sets of rules before removing either.
- **Reconnect** repairs the selected disabled login. **Connect Fidelity** starts a new one. **Unlink Fidelity** keeps the balance as a manual account. **Remove key** deletes the local key. Manage remote access separately in the [SnapTrade dashboard](https://dashboard.snaptrade.com/).

## Verification

`just check` covers engine parity fixtures, app interactions, local persistence and a loopback SnapTrade service. `just screens` renders synthetic examples through Metal. Use `cargo run --locked -p retirement-app --features screens -- --screens --compact` for the minimum window size. Both capture paths include a chart hover and use the [shared visual settings](../../crates/app/src/design.rs). The normal tests use neither live brokerage credentials nor a user's Keychain. For a live smoke test, authorize, import one account, compare net value and fetch date, then reopen the app and refresh. A retry must preserve contributions and avoid creating a second copy.

Capture the fixed Mosaic review cases with `cargo run --locked -p retirement-app --features screens -- --screens --mosaic`. Add `--compact` for the minimum window size.
