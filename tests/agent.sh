#!/bin/sh
# A small interactive process. No network, model, or real project required.
test -t 0 && test -t 1 || exit 9
echo "ready ${0##*/} pid=$$"
echo "cwd=$PWD"
while IFS= read -r request; do
    case "$request" in
        burst*)
            i=0
            while [ "$i" -lt 3000 ]; do
                printf '%04d | a synthetic line of compiler output filling a bounded terminal buffer\n' "$i"
                i=$((i+1))
            done
            echo "done $request" ;;
        quit) exit 0 ;;
        *) echo "reply $$ $request" ;;
    esac
done
