# Install the tools once with Homebrew:
#   brew install rust just cargo-nextest cargo-deny cargo-shear
# To match CI, use rustup with rust-toolchain.toml and the exact versions in
# .github/workflows/rust.yml: cargo install --locked <tool>@<version>

set shell := ["bash", "-euo", "pipefail", "-c"]

# Run the same workspace checks as CI
check: fmt-check clippy (test "--workspace") deny shear

fmt-check:
    cargo fmt --all --check

clippy:
    cargo clippy --locked --workspace --all-targets --all-features -- -D warnings

# Forward filters to nextest, e.g. just test -p retirement-core
[positional-arguments]
test *args:
    cargo nextest run --locked "$@"

deny:
    cargo deny --locked check
    cargo deny --locked --manifest-path crates/core/Cargo.toml --config crates/core/deny.toml check bans

shear:
    cargo shear --locked

fix:
    cargo fmt --all
    cargo clippy --fix --workspace --all-targets --all-features --allow-dirty

# Replace the golden set from the release CLI. Read crates/cli/AGENTS.md first.
golden:
    cargo test --release -p retirement-cli --test golden -- --ignored --exact publish_the_golden_set

# Run the native app on macOS
app:
    cargo run --locked --release -p retirement-app

# Render example screens in target/screens without using personal data
screens:
    cargo run --locked -p retirement-app --features screens -- --screens

# Build the signed release bundle in target/release
package:
    ./packaging/macos/package.sh
