#!/usr/bin/env bash
# Builds the Android app (docs/android.md): the lab's native library for 64-bit ARM phones with
# cargo-ndk, then the APK with Gradle. Writes target/android/adn-android.apk.
#
# Needs: the aarch64-linux-android Rust target, cargo-ndk, an Android SDK in $ANDROID_HOME with
# the NDK (found in $ANDROID_NDK_HOME, else the newest under $ANDROID_HOME/ndk), Java 17 or later
# and Gradle 8.14 (`gradle` on the PATH). Signed with $ANDROID_KEYSTORE if set, else the debug key.
set -euo pipefail
cd "$(dirname "$0")/.."

: "${ANDROID_HOME:?set ANDROID_HOME to the Android SDK}"
if [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
    ANDROID_NDK_HOME=$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)
    export ANDROID_NDK_HOME
fi

cargo ndk -t arm64-v8a -P 26 -o android/app/src/main/jniLibs \
    build --locked --profile android -p adn-android

(cd android && gradle --no-daemon :app:assembleRelease)

mkdir -p target/android
cp android/app/build/outputs/apk/release/app-release.apk target/android/adn-android.apk
ls -l target/android/adn-android.apk
