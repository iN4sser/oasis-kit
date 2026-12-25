#!/bin/sh
# What Linux needs to build Oasis Kit. Extra package names can follow.
set -e
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential pkg-config patchelf file libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev \
  libayatana-appindicator3-dev libxdo-dev libasound2-dev libpipewire-0.3-dev libgbm-dev \
  libegl-dev libclang-dev libdbus-1-dev libxcb1-dev libxrandr-dev libwayland-dev "$@"
