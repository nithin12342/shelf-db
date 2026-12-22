#!/usr/bin/env bash
set -e
cd /tmp
if [ ! -x /opt/zig-0.17.1/zig ]; then
  curl -fL https://ziglang.org/download/0.17.1/zig-x86_64-linux-0.17.1.tar.xz -o /tmp/zig.tar.xz
  mkdir -p /opt
  tar -xf /tmp/zig.tar.xz -C /opt
  mv /opt/zig-x86_64-linux-0.17.1 /opt/zig-0.17.1
fi
export PATH="/opt/zig-0.17.1:$PATH"
zig version
