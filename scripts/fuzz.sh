#!/bin/sh
# Runs one fuzz target for a while, gently (docs/dev/fuzzing.md).
#
#   scripts/fuzz.sh <target> [minutes] [jobs]
#
# The first run of a target seeds its corpus from the repository: the example
# patches, the FLAC test files, and three small WAV files. The corpus is in
# fuzz/corpus/<target>, and each input that breaks a rule is saved in
# fuzz/artifacts/<target>. Both folders are ignored by Git.
#
# It runs at low priority, with `jobs` processes (2 by default), so other
# builds and tests on the machine keep their cores. It goes on after a crash,
# so one bug does not stop the search for the next.
set -eu

if [ "$#" -lt 1 ] || [ "$#" -gt 3 ]; then
    echo "Usage: $0 target [minutes] [jobs]" >&2
    exit 2
fi
target=$1
minutes=${2:-10}
jobs=${3:-2}
root=$(cd "$(dirname "$0")/.." && pwd -P)
corpus="$root/fuzz/corpus/$target"

# Seeds a new corpus, so the fuzzer starts from real files.
if [ ! -d "$corpus" ]; then
    mkdir -p "$corpus"
    case $target in
        patch_loader)
            cp "$root"/patch-library/patches/*.ron "$corpus"/
            cp "$root"/crates/loom-patch/tests/malformed/* "$corpus"/
            ;;
        flac_read)
            cp "$root"/crates/loom-codecs/tests/files/*.flac "$corpus"/
            ;;
        wav_read)
            python3 "$root/scripts/fuzz_wav_seeds.py" "$corpus"
            ;;
    esac
fi

# Target-specific options. A patch fuzzer learns the format faster from its
# words. Readers of audio must stay small whatever a file claims.
case $target in
    patch_loader) extra="-dict=$root/fuzz/patch.dict -max_len=16384" ;;
    flac_read | wav_read) extra="-max_len=65536 -malloc_limit_mb=256" ;;
    *) extra="" ;;
esac

cd "$root/fuzz"
# shellcheck disable=SC2086 # $extra holds several options.
exec nice -n 15 cargo +nightly fuzz run "$target" "$corpus" -- \
    -fork="$jobs" -ignore_crashes=1 -ignore_timeouts=1 -ignore_ooms=1 \
    -timeout=10 -rss_limit_mb=2048 -max_total_time=$((minutes * 60)) $extra
