#!/usr/bin/env bash
# Build cho hệ đang chạy
set -e
cd "$(dirname "$0")"
cargo build --release -p rustkey-gui -p rustkey-ime -p rustkey-cli
echo
echo "Xong:"
echo "  target/release/rustkey          (app có giao diện: icon khay + bảng cài đặt)"
echo "  target/release/rustkey-console  (bản console)"
echo "  target/release/rustkey-cli      (CLI)"
