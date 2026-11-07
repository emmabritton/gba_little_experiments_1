#!/usr/bin/env bash
# convert.sh — converts .wav files in place to 10512 Hz, unsigned 8-bit PCM
# (the format validate_sfx.sh expects)
#
# Usage: ./convert.sh file.wav [more.wav ...]
#
# For each file: rename it to a temp name, run ffmpeg from the temp file back
# to the original name, then delete the temp file. On ffmpeg failure the
# original is restored.

set -euo pipefail

TARGET_RATE=10512

if [[ $# -eq 0 ]]; then
    echo "Usage: $0 file.wav [more.wav ...]" >&2
    exit 1
fi

if ! command -v ffmpeg >/dev/null 2>&1; then
    echo "Error: ffmpeg not found in PATH" >&2
    exit 1
fi

fail=0

for original in "$@"; do
    if [[ ! -f "$original" ]]; then
        echo " BAD  $original — not a file" >&2
        (( fail++ )) || true
        continue
    fi

    dir="$(dirname "$original")"
    name="$(basename "$original")"
    temp="$dir/.${name%.*}.convert_tmp.wav"

    mv "$original" "$temp"

    if ffmpeg -v error -y -i "$temp" \
            -ar "$TARGET_RATE" -sample_fmt u8 -c:a pcm_u8 \
            "$original"; then
        rm -f "$temp"
        echo "  OK  $name"
    else
        rm -f "$original"
        mv "$temp" "$original"
        echo " BAD  $name — ffmpeg failed, original restored" >&2
        (( fail++ )) || true
    fi
done

[[ $fail -eq 0 ]]
