#!/usr/bin/env bash
# vendor-verify.sh — 校验 vendor/ 与「原始 crate 源 + .vendor 补丁」一致。
#
# 判据（任一不满足即非零退出）：
#   1. 每个 crate 的基线目录存在，且其中的文件与 registry 原始源逐字节相同；
#   2. .vendor/<crate>-<ver>.patch-apply 到基线后，与 vendor/<crate> 中
#      被补丁覆盖的文件逐字节相同。
# 该脚本同时被 cargo test（crates/dsh-gpui/tests/vendor_baseline.rs）的
# 前提说明引用：CI/本地跑测试前建议先跑一次。
#
# 用法: scripts/vendor-verify.sh
set -uo pipefail
cd "$(dirname "$0")/.."

# registry src 根自动定位：cargo 可能把 crates.io 替换成镜像（rsproxy/ustc…），
# 解包目录随之变化；硬编码 index.crates.io-… 会在镜像机上把「找不到文件」
# 误报成 BASELINE DRIFT（#146 即此假警报）。按 crate-版本目录逐个 registry 找。
# 仍可用 REGISTRY=<路径> 覆盖。
registry_for() { # registry_for <crate>-<version>
  if [ -n "${REGISTRY:-}" ]; then echo "$REGISTRY"; return 0; fi
  local d
  for d in "$HOME"/.cargo/registry/src/*/; do
    if [ -d "${d}$1" ]; then echo "${d%/}"; return 0; fi
  done
  echo "registry source for $1 not found under ~/.cargo/registry/src/*/ (set REGISTRY=)" >&2
  return 1
}
FAIL=0
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

verify() { # verify <crate>
  local crate="$1"
  local base patch ver tmp
  base=$(ls -d .vendor/"$crate"-* 2>/dev/null | grep -v '\.patch$' | sort -V | tail -1)
  if [ -z "$base" ]; then
    echo "MISSING baseline for $crate in .vendor/" >&2
    FAIL=1
    return
  fi
  ver="${base##*-}"
  patch=".vendor/$crate-$ver.patch"
  if [ ! -f "$patch" ]; then
    echo "MISSING patch $patch" >&2
    FAIL=1
    return
  fi
  local reg
  if ! reg=$(registry_for "$crate-$ver"); then
    FAIL=1
    return
  fi
  # 1) 基线 == registry 原始源
  while IFS= read -r f; do
    local rel="${f#$base/}"
    if ! cmp -s "$f" "$reg/$crate-$ver/$rel"; then
      echo "BASELINE DRIFT $crate: $rel differs from registry $ver" >&2
      FAIL=1
    fi
  done < <(find "$base" -type f)
  # 2) 基线 + 补丁 == vendor 补丁文件
  tmp="$WORK/$crate"
  cp -r "$base" "$tmp"
  if ! patch -p1 -s --forward -i "$OLDPWD/$patch" -d "$tmp" >/dev/null 2>&1; then
    echo "PATCH FAILED to apply: $patch" >&2
    FAIL=1
    return
  fi
  while IFS= read -r f; do
    local rel="${f#"$tmp"/}"
    if ! cmp -s "$f" "vendor/$crate/$rel"; then
      echo "VENDOR DRIFT $crate: $rel != baseline+patch" >&2
      FAIL=1
    fi
  done < <(find "$tmp" -type f)
}

verify gpui-base
verify gpui-component

if [ "$FAIL" -eq 0 ]; then
  echo "VENDOR-BASELINE: OK (baseline + patches reproduce vendor/)"
else
  echo "VENDOR-BASELINE: FAILED" >&2
fi
exit "$FAIL"
