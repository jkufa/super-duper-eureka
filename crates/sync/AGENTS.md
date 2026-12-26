# Fidelity sync

Read the [API contract](README.md) and check the linked SnapTrade docs before changing the protocol. Run blocking network and Keychain work off the GPUI thread.

- Use the Personal signature vector and test the path, query and serialized body against a loopback server. Keep production requests on the fixed HTTPS origin. Allow only read-only account access and browser login.
- Never put credentials, portal links, account identifiers, balances or response bodies in diagnostics, fixtures from a live session or command arguments. Use synthetic examples. Validate new credentials before replacing the Keychain item.
- Preserve the fetch timestamp, distinguish failed reads from zero balances and test partial failure. Matching a replacement connection needs a stable institution identity. Keep the original local account ID and rules.
- Use `just test -p retirement-sync` for protocol tests and `just test -p retirement-app` for updates, reconnection and persistence. Keep automated tests independent of live credentials and the user's Keychain.

## Lessons From Review

- Preserve validated institution identity independently of balance availability. Test the same account across two connections when the old connection is disabled and its identity first becomes available.
