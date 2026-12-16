# Necrom Android

Bevy 0.20 GameActivity projesi. Oyun `crates/necrom` kütüphanesidir; `crates/necrom-android` onu `libnecrom_android.so` olarak sarar. Glb, wav, shader ve fontlar APK'nın `assets/` klasörüne girer.

## Gerekenler

- rustup ve `aarch64-linux-android` hedefi
- Android SDK (platform 34, build-tools 34) ve NDK
- JDK 17 (Gradle 8.6, JDK 21 ve üstünü desteklemez)
- cargo-ndk: `cargo install cargo-ndk --locked`

## Derleme

```bash
export ANDROID_HOME=~/Android/Sdk
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/<sürüm>
./build-assets.sh            # assets/ yoksa
cargo ndk -t arm64-v8a -P 31 -o android/app/src/main/jniLibs \
  build --profile mobile -p necrom-android
cd android && ./gradlew assembleRelease
```

APK: `android/app/build/outputs/apk/release/app-release.apk`.

İmza ortamdan gelir: `NECROM_KEYSTORE`, `NECROM_KEYSTORE_PASSWORD`, `NECROM_KEY_ALIAS`, `NECROM_KEY_PASSWORD`. Bunlar yoksa APK hata ayıklama anahtarıyla imzalanır; kurulur, ama sonraki sürümler ancak aynı anahtarla üstüne kurulabilir. Kalıcı dağıtım için bir sürüm anahtarı oluşturup GitHub sırlarına koy (`NECROM_KEYSTORE_BASE64` ve diğerleri).

Emülatör için: `cargo ndk -t x86_64 ...` ve `./gradlew -Pabis=arm64-v8a,x86_64 assembleRelease`.
