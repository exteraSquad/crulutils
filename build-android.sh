#!/usr/bin/env bash
set -euo pipefail

ANDROID_SDK="${ANDROID_SDK:-$HOME/Android/Sdk}"
NDK_VERSION="${1:-}"
ANDROID_API="${2:-24}"

if [ -z "$NDK_VERSION" ]; then
    NDK_VERSION=$(ls "$ANDROID_SDK/ndk" | sort -V | tail -n 1)
fi

export NDK_HOME="$ANDROID_SDK/ndk/$NDK_VERSION/toolchains/llvm/prebuilt/linux-x86_64"
export ANDROID_API

if [ ! -d "$NDK_HOME" ]; then
    echo "NDK not found at $NDK_HOME" >&2
    exit 1
fi

echo "using NDK $NDK_VERSION, api level $ANDROID_API"

TARGETS=(aarch64-linux-android armv7-linux-androideabi)

for target in "${TARGETS[@]}"; do
    rustup target add "$target" >/dev/null

    underscore_target=$(echo "$target" | tr '-' '_')

    case "$target" in
        aarch64-linux-android)
            clang="$NDK_HOME/bin/aarch64-linux-android${ANDROID_API}-clang"
            ;;
        armv7-linux-androideabi)
            clang="$NDK_HOME/bin/armv7a-linux-androideabi${ANDROID_API}-clang"
            ;;
    esac

    export "CC_${underscore_target}=$clang"
    export "AR_${underscore_target}=$NDK_HOME/bin/llvm-ar"
    export TARGET_CC="$clang"
    export TARGET_AR="$NDK_HOME/bin/llvm-ar"

    cargo_linker_var="CARGO_TARGET_$(echo "$underscore_target" | tr '[:lower:]' '[:upper:]')_LINKER"
    export "${cargo_linker_var}=$clang"

    echo "building rcruel for $target"
    echo "  linker var: ${cargo_linker_var}=${!cargo_linker_var}"
    cargo build --release --target "$target"
done

echo
echo "output libraries:"
for target in "${TARGETS[@]}"; do
    echo "  target/$target/release/libcrulutils.so"
done
