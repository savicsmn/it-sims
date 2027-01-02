#!/usr/bin/env bash
# Build APK Android (cargo-ndk + Gradle).
# Script menyiapkan lingkungan NDK, memanggil cargo-ndk untuk arm64-v8a,
# lalu Gradle untuk merakit APK debug/release.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"
# Build dir Rust di folder temp agar tidak memenuhi disk /workspaces (build Bevy ~26 GB).
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/opencode/it-sims-target}"
mkdir -p "$CARGO_TARGET_DIR"

# Gradle 8.6/AGP 8.4 butuh JDK 17; sistem bisa saja memakai JDK lebih baru.
if [ -d /usr/lib/jvm/java-17-openjdk-amd64 ]; then
  export JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64
  export PATH="$JAVA_HOME/bin:$PATH"
fi

ANDROID_SDK_ROOT="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-/opt/android-sdk}}"
NDK_VERSION="${NDK_VERSION:-27.2.12479018}"
ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_SDK_ROOT/ndk/$NDK_VERSION}"
export ANDROID_SDK_ROOT ANDROID_NDK_HOME

if ! command -v cargo-ndk >/dev/null 2>&1; then
  echo "[build-apk] cargo-ndk belum ada; jalankan dulu: bash scripts/setup.sh" >&2
  exit 1
fi
if [ ! -d "$ANDROID_NDK_HOME" ]; then
  echo "[build-apk] NDK tidak ditemukan di $ANDROID_NDK_HOME; jalankan dulu: bash scripts/setup.sh" >&2
  exit 1
fi

if [ ! -x "$ROOT/android/gradlew" ]; then
  echo "[build-apk] proyek Gradle android/ tidak ditemukan." >&2
  echo "[build-apk] Lingkungan NDK siap di: $ANDROID_NDK_HOME" >&2
  exit 1
fi

python3 scripts/decode_aset.py
python3 scripts/optimasi_aset_mobile.py
# Mesh gabungan waktu-build untuk preset Rendah/Sedang: runtime
# tidak memuat scene glTF asli sama sekali di preset ringan
# (panic descriptor Vulkan Mali-G52).
python3 scripts/buat_model_gabungan.py

MODE="${1:-debug}"
if [ "$MODE" = "release" ]; then
  PROFILE_ARGS=(--release)
  GRADLE_TASK="assembleRelease"
else
  # APK debug untuk dites di HP harus tetap dioptimalkan:
  # profile dev mentah (opt-level 1 + debug-assertions) membuat
  # game Bevy berjalan ~8 FPS dan rawan force close di HP kelas
  # Helio G85. Tanda tangan tetap debug, kode dioptimalkan penuh.
  PROFILE_ARGS=(
    --config 'profile.dev.strip="symbols"'
    --config 'profile.dev.opt-level=3'
    --config 'profile.dev.debug=false'
    --config 'profile.dev.debug-assertions=false'
    --config 'profile.dev.overflow-checks=false'
    --config 'profile.dev.incremental=false'
  )
  GRADLE_TASK="assembleDebug"
fi

mkdir -p android/app/src/main/jniLibs
# Platform (API level) harus sama dengan minSdk di android/app/build.gradle (28);
# default cargo-ndk 21 tidak punya libaaudio untuk audio Bevy.
cargo ndk -t arm64-v8a -P 28 -o android/app/src/main/jniLibs build --lib "${PROFILE_ARGS[@]}"
# APK lama dihapus agar Gradle menulis ulang dari nol (menghindari APK korup/menggembung).
rm -f android/app/build/outputs/apk/debug/*.apk android/app/build/outputs/apk/release/*.apk
(cd android && ./gradlew "$GRADLE_TASK")

echo "[build-apk] APK dibuat di bawah android/app/build/outputs/apk/"
find android/app/build/outputs/apk -name '*.apk' -print 2>/dev/null || true
