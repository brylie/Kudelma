#!/bin/sh
# Cargo's RUSTC_WORKSPACE_WRAPPER for the coverage builds. `cargo llvm-cov` counts the
# lines of every workspace crate that it builds. This leaves out the crates that
# KUDELMA_COVERAGE_PLAIN names (by crate name, with underscores, between spaces), so
# their code runs at full speed.
#
# Why: counting makes code that plays sound 10 to 20 times slower. The app's tests play
# sound through the engine, whose lines the shards of the engine's own tests count.
#
# Usage: coverage-rustc.sh RUSTC ARGUMENTS...
rustc="$1"
shift

name=""
last=""
for arg in "$@"; do
  [ "$last" = "--crate-name" ] && name="$arg"
  last="$arg"
done

case " $KUDELMA_COVERAGE_PLAIN " in
  *" $name "*) ;;
  *) exec "$rustc" "$@" ;;
esac

# Takes `-C instrument-coverage` out, in either spelling, and keeps the other arguments
# in order: each goes from the front of the list to its end.
count=$#
while [ "$count" -gt 0 ]; do
  arg="$1"
  shift
  count=$((count - 1))
  if [ "$arg" = "-C" ] && [ "$count" -gt 0 ] && [ "$1" = "instrument-coverage" ]; then
    shift
    count=$((count - 1))
  elif [ "$arg" != "-Cinstrument-coverage" ]; then
    set -- "$@" "$arg"
  fi
done
exec "$rustc" "$@"
