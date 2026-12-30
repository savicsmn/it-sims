# android/

Proyek Gradle tipis untuk IT SIMS (Milestone 1): GameActivity, landscape, minSdk 28,
targetSdk/compileSdk 35, tanpa izin INTERNET. Aset game dibundel dari `../assets`.

## Build APK debug

Dari akar repo:

```bash
bash scripts/build-apk.sh debug
```

Script ini:

1. Menyiapkan JDK 17, `ANDROID_HOME`/`ANDROID_NDK_HOME`.
2. Menjalankan `cargo ndk -t arm64-v8a -P 28 -o android/app/src/main/jniLibs build --lib`
   (API 28 = `minSdk`, dibutuhkan untuk `libaaudio`).
3. Menjalankan `./gradlew assembleDebug`.

Hasil: `android/app/build/outputs/apk/debug/app-debug.apk`.

Catatan:

- `jniLibs/` dan hasil build Gradle di-ignore git.
- Untuk build manual tanpa script, set minimal:
  `JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64`,
  `ANDROID_HOME=/opt/android-sdk`,
  `ANDROID_NDK_HOME=/opt/android-sdk/ndk/27.2.12479018`.
- Izin INTERNET sengaja tidak ada di `AndroidManifest.xml` (game offline penuh).
