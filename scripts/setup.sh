#!/usr/bin/env bash
# Setup idempoten untuk Codespace/CI IT SIMS.
# Default memasang semua kebutuhan (Rust, cargo-ndk, JDK 17, Android SDK 35, NDK 27).
# Set SKIP_ANDROID=1 untuk CI cepat tanpa Android SDK/NDK.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

log() { printf '[setup] %s\n' "$*"; }

SUDO=""
if [ "$(id -u)" -ne 0 ]; then
  if command -v sudo >/dev/null 2>&1; then
    SUDO="sudo"
  else
    echo "[setup] butuh root atau sudo untuk memasang paket sistem" >&2
    exit 1
  fi
fi

install_system_packages() {
  if ! command -v apt-get >/dev/null 2>&1; then
    log "apt-get tidak ada; lewati paket sistem (pastikan dependensi sudah terpasang)"
    return
  fi
  log "memasang paket sistem untuk build Bevy"
  $SUDO apt-get update -qq
  DEBIAN_FRONTEND=noninteractive $SUDO apt-get install -y -qq --no-install-recommends \
    build-essential pkg-config curl ca-certificates git unzip \
    python3 python3-pil \
    libasound2-dev libudev-dev \
    libx11-dev libxcursor-dev libxi-dev libxrandr-dev \
    libxkbcommon-dev libwayland-dev libgl1-mesa-dev
}

# Pillow (PIL) wajib untuk scripts/buat_model_gabungan.py dan
# scripts/optimasi_aset_mobile.py; keduanya gagal keras tanpa Pillow
# (CI pernah merah di langkah Format, clippy, test karena ini).
# Paket sistem python3-pil dipakai agar tidak kena PEP 668
# (externally-managed-environment) di Ubuntu/Codespace.
install_pillow() {
  if python3 -c 'import PIL' >/dev/null 2>&1; then
    log "Pillow sudah ada: $(python3 -c 'import PIL; print(PIL.__version__)')"
    return
  fi
  if command -v apt-get >/dev/null 2>&1; then
    log "memasang Pillow (python3-pil)"
    $SUDO apt-get update -qq
    DEBIAN_FRONTEND=noninteractive $SUDO apt-get install -y -qq --no-install-recommends \
      python3 python3-pil
  elif command -v pip3 >/dev/null 2>&1; then
    log "memasang Pillow lewat pip3"
    pip3 install --user Pillow
  elif python3 -m pip --version >/dev/null 2>&1; then
    log "memasang Pillow lewat python3 -m pip"
    python3 -m pip install --user Pillow
  fi
  if ! python3 -c 'import PIL' >/dev/null 2>&1; then
    echo "[setup] Pillow (PIL) tetap tidak ada; pasang manual: sudo apt-get install -y python3-pil" >&2
    exit 1
  fi
  log "Pillow terpasang: $(python3 -c 'import PIL; print(PIL.__version__)')"
}

install_java17() {
  if command -v apt-get >/dev/null 2>&1; then
    log "memasang JDK 17"
    $SUDO apt-get update -qq
    DEBIAN_FRONTEND=noninteractive $SUDO apt-get install -y -qq --no-install-recommends \
      openjdk-17-jdk-headless
  else
    log "apt-get tidak ada; lewati JDK 17"
  fi
}

install_rust() {
  if [ -f "$HOME/.cargo/env" ]; then
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
  fi
  export PATH="$HOME/.cargo/bin:$PATH"

  if ! command -v rustup >/dev/null 2>&1; then
    log "memasang rustup"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --profile minimal --default-toolchain none
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
  fi

  local channel
  channel="$(sed -n 's/^channel *= *"\([^"]*\)".*/\1/p' rust-toolchain.toml)"
  if [ -z "$channel" ]; then
    echo "[setup] channel tidak ditemukan di rust-toolchain.toml" >&2
    exit 1
  fi

  log "memastikan toolchain Rust $channel + rustfmt + clippy + target Android"
  rustup toolchain install "$channel" --profile minimal \
    --component rustfmt --component clippy \
    --target aarch64-linux-android
  rustup target add aarch64-linux-android --toolchain "$channel"
  rustc --version
  cargo --version
}

install_cargo_ndk() {
  export PATH="$HOME/.cargo/bin:$PATH"
  if command -v cargo-ndk >/dev/null 2>&1; then
    log "cargo-ndk sudah ada: $(cargo ndk --version 2>/dev/null || true)"
    return
  fi
  log "memasang cargo-ndk"
  cargo install cargo-ndk --locked
}

install_android() {
  local sdk_root="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-/opt/android-sdk}}"
  export ANDROID_SDK_ROOT="$sdk_root"
  export ANDROID_HOME="$sdk_root"

  if [ -d /usr/lib/jvm/java-17-openjdk-amd64 ]; then
    export JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64
  elif [ -d /usr/lib/jvm/temurin-17-jdk-amd64 ]; then
    export JAVA_HOME=/usr/lib/jvm/temurin-17-jdk-amd64
  fi
  if [ -n "${JAVA_HOME:-}" ]; then
    export PATH="$JAVA_HOME/bin:$PATH"
  fi

  local sdkmanager="$sdk_root/cmdline-tools/latest/bin/sdkmanager"
  if [ ! -x "$sdkmanager" ]; then
    log "memasang Android command-line tools ke $sdk_root"
    local tmp
    tmp="$(mktemp -d)"
    curl -fsSL -o "$tmp/cmdline-tools.zip" \
      "https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip"
    unzip -q "$tmp/cmdline-tools.zip" -d "$tmp"
    $SUDO mkdir -p "$sdk_root/cmdline-tools"
    $SUDO rm -rf "$sdk_root/cmdline-tools/latest"
    $SUDO mv "$tmp/cmdline-tools" "$sdk_root/cmdline-tools/latest"
    $SUDO chown -R "$(id -u):$(id -g)" "$sdk_root"
    rm -rf "$tmp"
  fi

  local ndk_version="27.2.12479018"
  if [ ! -d "$sdk_root/platforms/android-35" ] \
    || [ ! -d "$sdk_root/build-tools/35.0.0" ] \
    || [ ! -d "$sdk_root/ndk/$ndk_version" ]; then
    log "memasang Android platform 35, build-tools 35.0.0, NDK $ndk_version"
    (yes || true) | "$sdkmanager" --sdk_root="$sdk_root" --licenses >/dev/null || true
    "$sdkmanager" --sdk_root="$sdk_root" \
      "platform-tools" "platforms;android-35" "build-tools;35.0.0" "ndk;$ndk_version"
  fi

  export ANDROID_NDK_HOME="$sdk_root/ndk/$ndk_version"
  log "Android SDK: $sdk_root"
  log "Android NDK: $ANDROID_NDK_HOME"
}

python3 scripts/decode_aset.py || true

install_system_packages
install_pillow
install_rust

if [ "${SKIP_ANDROID:-0}" = "1" ]; then
  log "SKIP_ANDROID=1: lewati JDK 17, Android SDK/NDK, dan cargo-ndk"
else
  install_java17
  install_cargo_ndk
  install_android
fi

log "selesai. Jalankan: bash scripts/test.sh"
