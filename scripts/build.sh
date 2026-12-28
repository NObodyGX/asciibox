#!/bin/bash

pwd=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root_dir="${pwd}"

cd "${root_dir}" || exit 0
# cargo run

cargo build --release --target x86_64-unknown-linux-musl
