#!/bin/bash

pwd=$(cd "$(dirname "$0")" || exit;pwd)
root_dir="${pwd}/.."

cd "${root_dir}" || exit 0
cargo build --release --target x86_64-unknown-linux-musl
