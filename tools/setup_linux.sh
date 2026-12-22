#!/bin/sh
# Installs the Linux packages that builds and headless captures need on a fresh Ubuntu or Debian container:
# ALSA and udev headers (the alsa-sys and libudev crates), pkg-config, the X11 and xkbcommon libraries (winit and
# egui), Mesa's Vulkan driver, Xvfb for headless captures, and xdotool to click in a headless launcher capture. Safe to run twice. Run from the repo root:
#
#   sh tools/setup_linux.sh
#
# Needs apt and sudo (or root). Mac and Windows do not need it.
set -e

if [ "$(id -u)" -ne 0 ]; then
  SUDO="sudo"
else
  SUDO=""
fi

$SUDO apt-get update -q
$SUDO apt-get install -y -q \
  pkg-config \
  libasound2-dev \
  libudev-dev \
  libx11-dev \
  libxcursor-dev \
  libxrandr-dev \
  libxi-dev \
  libxkbcommon-dev \
  libxkbcommon-x11-dev \
  libwayland-dev \
  libgl1-mesa-dev \
  mesa-vulkan-drivers \
  xvfb \
  python3-pil \
  xdotool

echo "setup_linux: done. Build with: cargo build --release -p orvale_game -p orvale_launcher --locked"
