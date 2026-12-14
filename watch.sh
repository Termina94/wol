#!/bin/sh
set -eu

cargo watch \
    --watch src \
    --watch style \
    --watch Cargo.toml \
    --watch dev.sh \
    --shell './dev.sh'
