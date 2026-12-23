
#!/bin/sh
set -eu

cd "$(dirname "$0")/app"

RUST_LOG=app=debug prime-run cargo run
