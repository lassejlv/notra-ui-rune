# Common development and visual-QA tasks for notra-ui-rune.

# Run the full local verification suite.
check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

# Launch the interactive component gallery.
gallery *args:
    cargo run --example gallery -- {{args}}

# Launch the interactive Workbench example app.
workbench *args:
    cargo run --example workbench -- {{args}}

# Render every scene of the Workbench example (theme: dark | light, extra: e.g. --neutral).
snap-workbench theme="dark" *extra:
    #!/usr/bin/env bash
    set -euo pipefail
    out="out/workbench-{{theme}}"
    mkdir -p "$out"
    cargo build --example workbench
    for scene in $(cargo run --quiet --example workbench -- --list-scenes); do
        cargo run --quiet --example workbench -- --snap "$out/$scene.png" --scene "$scene" --theme "{{theme}}" --scale 2 {{extra}}
    done
    echo "Wrote snapshots to $out"

# Render gallery scenes matching an optional prefix (theme: dark | light, extra: e.g. --neutral).
snap-gallery theme="dark" prefix="" *extra:
    #!/usr/bin/env bash
    set -euo pipefail
    out="out/gallery-{{theme}}"
    mkdir -p "$out"
    cargo build --example gallery
    for scene in $(cargo run --quiet --example gallery -- --list-scenes); do
        if [[ -n "{{prefix}}" && "$scene" != "{{prefix}}"* ]]; then
            continue
        fi
        cargo run --quiet --example gallery -- --snap "$out/$scene.png" --scene "$scene" --theme "{{theme}}" --scale 2 {{extra}}
    done
    echo "Wrote snapshots to $out"

# Report changed, added, or missing PNGs between two snapshot directories.
diff-snaps dir_a dir_b:
    #!/usr/bin/env bash
    set -euo pipefail
    diff_count=0
    for f in "{{dir_a}}"/*.png; do
        name="$(basename "$f")"
        other="{{dir_b}}/$name"
        if [[ ! -f "$other" ]]; then
            echo "REMOVED  $name"
            diff_count=$((diff_count + 1))
        elif ! cmp -s "$f" "$other"; then
            echo "CHANGED  $name"
            diff_count=$((diff_count + 1))
        fi
    done
    for f in "{{dir_b}}"/*.png; do
        name="$(basename "$f")"
        if [[ ! -f "{{dir_a}}/$name" ]]; then
            echo "ADDED    $name"
            diff_count=$((diff_count + 1))
        fi
    done
    if [[ "$diff_count" -eq 0 ]]; then
        echo "No snapshot differences between {{dir_a}} and {{dir_b}}."
    else
        echo "$diff_count snapshot difference(s) found."
        exit 1
    fi
