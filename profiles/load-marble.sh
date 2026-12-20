#!/system/bin/sh
# Executed once, before class_start default. No payload is ever written to disk.
set -eu
export PATH=/system/bin
umask 077
slot=$(getprop ro.boot.slot_suffix)
case "$slot" in _a|_b) ;; *) exit 2 ;; esac
release=$(uname -r)
case "$release" in *[!A-Za-z0-9._+-]*) exit 3 ;; 5.10.*|6.6.*) ;; *) exit 3 ;; esac
cache=/tmp/vendor_modules
image=/dev/block/by-name/vendor_boot$slot
if [ ! -b "$image" ]; then image=/dev/block/bootdevice/by-name/vendor_boot$slot; fi
[ -b "$image" ] || exit 4
# Publish only a complete index. Early init sometimes races by-name links
# or block readiness; an incomplete directory would suppress the later retry.
[ ! -e "$cache" ] && [ ! -L "$cache" ] || exit 5
base=$(mktemp -d /tmp/marble-modules.XXXXXXXX)
trap 'rm -rf "$base"' EXIT
mkdir -p "$base/lib/modules/$release"
unpackbootimg "$image" "$base/lib/modules/$release"
depmod -b "$base" "$release"
printf '%s %s\n' "$slot" "$release" > "$base/ready"
mv "$base" "$cache"
trap - EXIT
