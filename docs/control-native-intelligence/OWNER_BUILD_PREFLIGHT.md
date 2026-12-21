# Private owner Android release: prerequisite check only

Run this on the local, authorized NDK/Gradle host using **Python 3.11+** and the exact reviewed Control checkout. This tool sends nothing and never invokes Gradle, `sdkmanager`, a build, signing, or any device command:

```text
python -B scripts/preflight_control_owner_release.py --revision <approved-40-digit-git-commit>
```

Optional `--builds-dir` checks an existing local output directory for a 1 GiB emergency reserve, not for enough space to complete a build. Exit 2 means at least one prerequisite is missing or invalid. Exit 0 means the listed local checks passed. It does **not** release the hold, prove the private signer is accessible on another host, verify a package, or grant permission to build, sign or install.

- Use an installed **Android SDK Platform 37.2** and **Build Tools 36.0.0**, the default for [Android Gradle Plugin 9.4.0](https://developer.android.com/build/releases/agp-9-4-0-release-notes#compatibility). `ANDROID_HOME` (or `ANDROID_SDK_ROOT`) points to this installation. The public AOSP API stub from the [source-only job](../../.github/workflows/control-integrated-build-acceptance.yml) is not an installed SDK. Let the authorized software owner review the SDK terms and provision packages using the [official SDK Manager](https://developer.android.com/tools/sdkmanager); this preflight neither accepts nor attests to license terms.
- `JAVA_HOME` points to a full **JDK 25**. The app still targets Java 17; the pinned Tor dependency has Java 24 class files that JDK 17 cannot read. `GRADLE_HOME` points to the installed, [official Gradle 9.6.0 distribution](https://gradle.org/releases/).
- `ANDROID_NDK_HOME` points to the existing host NDK, `QNN_SDK_ROOT` to the owner's licensed QAIRT 2.50.40.260831, and `PATH` to Cargo/Rust with the Android arm64 target already installed. Use the existing official cooperative Vulkan headers and shader compiler (override with `ASTERION_VULKAN_HEADERS`, `ASTERION_GLSLANG` or `GLSLC` only as the native build already supports). No QAIRT extraction, license acceptance or build fixture substitution is done. The preflight only reads the already-existing license acknowledgement flag and verifies a local file inventory, not vendor rights or exact native runtime bytes.
- `ASTERION_OWNER_KEYSTORE_PATH` points to the original **local** signing identity; the existing alias is checked using `keytool -list`, matching the leaf against the release verifier's pinned certificate. `ASTERION_CONTROL_PRIVATE_CELLULAR_ASSET` points to the existing private `control-cellular-endpoint.json` passed to the production native stage's `--cellular-endpoint`. Do not copy the keystore or private endpoint into Git or include their paths/content in a support reply. A redacted JSON receipt contains check names and booleans only for these inputs.

Only after separately authorized: verify the staged native payload and original signer, build the exact candidate, and verify in-place installation and rollback on the paired device. The phone-native WP09 build remains separate; an NDK-host prerequisite check does not imply phone execution.
