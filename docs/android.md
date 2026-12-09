# Android

The APK is a GameActivity (`android/app`, Java) that loads `libadn_android.so`, built from the
`android` crate: `android_main` starts the same lab as the desktop program (`adn::run`).

`android/build.sh` builds it: `cargo ndk` for arm64-v8a (Android 8.0, API 26, and later) with the
`android` profile, then Gradle's `assembleRelease`, writing `target/android/adn-android.apk`. It
needs the `aarch64-linux-android` target, `cargo-ndk`, an Android SDK with an NDK, Java 17 and
Gradle 8.14. The CI's Build Android job does all of it.

## Signing

With the `ANDROID_KEYSTORE_BASE64` secret (a keystore, base64) and `ANDROID_KEYSTORE_PASSWORD`,
every APK is signed with the same key (alias `adn`) and installs over the previous one. Without
them each run signs with a debug key of its own: the APK works, but a new one must replace the old
by uninstalling it first.

```sh
keytool -genkeypair -v -keystore adn.keystore -alias adn -keyalg RSA -keysize 4096 -validity 36500
base64 -w0 adn.keystore | gh secret set ANDROID_KEYSTORE_BASE64
gh secret set ANDROID_KEYSTORE_PASSWORD
```
