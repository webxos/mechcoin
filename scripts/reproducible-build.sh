#!/usr/bin/env bash
# Reproducible build helper for Mechcoin
# Copyright (c) 2026 webxos — MIT
set -euo pipefail

echo "Building Mechcoin with Docker (reproducible)..."
docker build --no-cache -t mechcoin-builder .
mkdir -p dist
docker run --rm -v "$(pwd)/dist:/out" mechcoin-builder || true
echo "If the binary was produced, check:"
echo "  sha256sum dist/mechcoind"
