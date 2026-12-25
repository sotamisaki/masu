#!/bin/sh
# How many builds to run at once: MASU_JOBS, or one per processor, but no more
# than 8 and no more than one for each GiB of memory (a build takes under 300 MB
# and the rest of the machine needs room too).
if [ -n "${MASU_JOBS:-}" ]; then
    echo "$MASU_JOBS"
    exit
fi
cpus=$(nproc 2>/dev/null || sysctl -n hw.ncpu 2>/dev/null || echo "${NUMBER_OF_PROCESSORS:-2}")
if [ -r /proc/meminfo ]; then
    memory=$(awk '/^MemTotal:/ { print int($2 / 1048576) }' /proc/meminfo)
else
    memory=$(sysctl -n hw.memsize 2>/dev/null | awk '{ print int($1 / 1073741824) }')
fi
[ "$cpus" -gt 8 ] && cpus=8
[ -n "${memory:-}" ] && [ "$memory" -gt 0 ] && [ "$cpus" -gt "$memory" ] && cpus=$memory
echo "$cpus"
