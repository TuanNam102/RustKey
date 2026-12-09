#!/usr/bin/env bash
# Cross-compile ra .exe (cần: rustup target add x86_64-pc-windows-gnu + mingw-w64)
set -e
cd "$(dirname "$0")"
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu -p rustkey-gui -p rustkey-ime -p rustkey-cli
mkdir -p bin
cp target/x86_64-pc-windows-gnu/release/rustkey.exe bin/rustkey.exe
cp target/x86_64-pc-windows-gnu/release/rustkey-console.exe bin/rustkey-windows-x64.exe
cp target/x86_64-pc-windows-gnu/release/rustkey-cli.exe bin/rustkey-cli-windows-x64.exe
echo "Xong: bin/rustkey.exe (bản có giao diện)"
