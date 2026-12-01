# ---------------------------------------------------------------------------
# GENERATED ABOVE THE MARKER — managed by flake-hub (golden-base).
# `nix run .#generate` rewrites everything down to the marker line.
# Your own imports and recipes go below the marker. They are kept.
# To own the whole file, add "justfile" to `unmanaged` in repo.nix.
# ---------------------------------------------------------------------------

# List every recipe this repo has.
default:
    @just --list --unsorted

import? 'just/golden.just'
import? 'just/service.just'
import? 'just/infra.just'

# ===== ADD YOUR OWN IMPORTS AND RECIPES BELOW THIS LINE — preserved across regeneration =====

# Build the browser bundle into dist/.
web:
    nix shell nixpkgs#binaryen nixpkgs#brotli -c scripts/build-web.sh dist

# Build the bundle and serve it on :8080.
serve: web
    STATIC_DIR=dist cargo run -p server --release
