# Marble Recovery port

This branch carries the Skyward r30 changes for Redmi Note 12 Turbo / POCO F5 (Marble). It starts from upstream commit **c5e09f6**. Skyward retains the upstream license and author attribution. ZeroArch contributed the Marble adaptation.

- The device profile orders the USB PHY, input and security-service dependencies. Recovery handles the platform's logical partitions, APEX setup, Binder and KeyMint loading, and legacy vold key metadata.
- The port includes the physical button, Fastbootd, OTA staging and logging fixes, Bash support, WLAN setup, haptic feedback and backlight controls.
- The r30 follow-up selects the platform Binder loader independently of the Data mount preference. This prevents mixing system and VNDK Binder libraries when loading KeyMint and related services.

## Build and validation

On Linux with the pinned Rust toolchain, Android NDK r29 and cargo-ndk:

~~~sh
cargo test --workspace --locked --release
cargo ndk -t arm64-v8a --platform 30 build --locked --release -p skyward
~~~

This builds the Recovery executable. A bootable Marble image also requires device-specific, matching kernel modules, ramdisk files and device image inputs. The branch carries the Recovery source changes. Stock images, signing keys and device dumps stay in local archives.

The original r30 device image was used for on-device WLAN and haptic validation, plus KeyMint registration with the corrected loader. This source branch is for review and builds from the pinned base. An upstream PR targeting a newer base should retest installation, USB/Fastbootd, Data unlock, WLAN and haptics after rebasing.
