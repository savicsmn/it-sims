#!/usr/bin/env bash
# Build APK Android (cargo-ndk + Gradle).
# Catatan Milestone 0: proyek Gradle di android/ baru dibuat pada Milestone 1.
# Script ini sudah menyiapkan lingkungan NDK dan memanggil cargo-ndk; bila
# proyek Gradle belum ada, ia berhenti dengan pesan jelas.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"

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
  echo "[build-apk] proyek Gradle android/ belum ada (baru dibuat di Milestone 1)." >&2
  echo "[build-apk] Lingkungan NDK siap di: $ANDROID_NDK_HOME" >&2
  exit 1
fi

MODE="${1:-debug}"
if [ "$MODE" = "release" ]; then
  PROFILE_FLAG="--release"
  GRADLE_TASK="assembleRelease"
else
  PROFILE_FLAG=""
  GRADLE_TASK="assembleDebug"
fi

mkdir -p android/app/src/main/jniLibs
# shellcheck disable=SC2086
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --lib $PROFILE_FLAG
(cd android && ./gradlew "$GRADLE_TASK")

echo "[build-apk] APK dibuat di bawah android/app/build/outputs/apk/"
find android/app/build/outputs/apk -name '*.apk' -print 2>/dev/null || true
