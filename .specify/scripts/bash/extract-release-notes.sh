#!/bin/bash
#================================================================
# HEADER
#================================================================
#% SYNOPSIS
#+    extract-release-notes.sh [-hv] <tag> [readme_path]
#%
#% DESCRIPTION
#%    Extract the matching version changelog section from README.md
#%    for GitHub Release notes. Fails if the section is missing.
#%
#% OPTIONS
#%    -h, --help                    Print this help
#%    -v, --version                 Print script version
#%
#% EXAMPLES
#%    bash .specify/scripts/bash/extract-release-notes.sh v2.0.0 README.md
#%
#================================================================
# END_OF_HEADER
#================================================================

set -euo pipefail

SCRIPT_VERSION="1.0.0"

show_help() {
    cat << 'EOF'
Usage: extract-release-notes.sh [-h] [-v] <tag> [readme_path]

Extract the changelog section for <tag> (for example v2.0.0) from README.md.

Options:
  -h, --help     Print this help message and exit.
  -v, --version  Print script version and exit.
EOF
}

case "${1:-}" in
    -h|--help)
        show_help
        exit 0
        ;;
    -v|--version)
        echo "extract-release-notes.sh ${SCRIPT_VERSION}"
        exit 0
        ;;
esac

if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    show_help >&2
    exit 1
fi

TAG="$1"
README_PATH="${2:-README.md}"

if [ ! -f "$README_PATH" ]; then
    echo "Error: README file not found: ${README_PATH}" >&2
    exit 1
fi

NOTES=$(awk -v tag="$TAG" '
    BEGIN { found = 0 }
    $0 ~ ("^### " tag "([[:space:]]|$)") { found = 1; print; next }
    found && ($0 ~ "^### " || $0 ~ "^</details>") { exit }
    found { print }
' "$README_PATH" | sed -e :a -e '/^[[:space:]]*$/{$d;N;ba' -e '}')

if [ -z "$NOTES" ]; then
    echo "Error: Changelog section for '${TAG}' not found in ${README_PATH}" >&2
    exit 1
fi

printf '%s\n' "$NOTES"
