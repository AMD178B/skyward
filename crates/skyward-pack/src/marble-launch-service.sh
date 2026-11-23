#!/system/bin/sh
# Init applies the service's SELinux domain to the shell first. The shell
# then sets the installed runtime paths and execs in that same domain.
case "$1" in
    /mnt/system/system/bin/servicemanager|/mnt/system_ext/bin/hwservicemanager) ;;
    *) exit 64 ;;
esac

if [ -w /dev/kmsg ]; then
    exec 2>/dev/kmsg
fi
echo "<6>skyward-service: using installed libraries for $1" >&2
export LD_LIBRARY_PATH=/apex/com.android.runtime/lib64/bionic:/mnt/system/system/lib64:/mnt/system_ext/lib64
exec /apex/com.android.runtime/bin/linker64 "$@"
