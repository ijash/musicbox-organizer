# Exported File Naming

## Contract

Use this name for each exported MP3 file:

```text
^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$
```

Example: `mbx_aaaa_my_song.mp3`

- `mbx` identifies MusicBox Organizer exports.
- The 4-letter code gives the final playlist order.
- The suffix gives the track name.
- Use lowercase letters, digits, and `_` only.
- Use base-26 order codes: `aaaa`, `aaab`, ..., `zzzz`.
- Keep the code width fixed. Do not mix widths in one export.
- The 4-letter code supports 456,976 tracks.

## Name Generation

1. Use the final playlist order to make the code.
2. Use the ID3 title as the suffix source.
3. If the title is empty, use the source filename stem.
4. Convert spaces and unsafe characters to `_`.
5. Convert uppercase letters to lowercase.
6. Collapse repeated `_` characters.
7. Remove leading and trailing `_` characters.
8. Use `track` if the suffix is empty.
9. Limit the suffix length for FAT32 and other file systems.
10. Keep the prefix, code, and `.mp3` extension.

## Import

- Detect an exported name with the complete contract.
- Remove one `mbx_<code>_` prefix from the source name.
- Use the remaining suffix with `.mp3` as the source name.
- Do not add another prefix.
- Do not trust `mbx_` without the complete contract.

## Export Safety

- Make all destination names before copying files.
- Find existing `mbx_*.mp3` files in the destination.
- Show one notice for the whole export.
- Ask the user to overwrite, skip, or cancel.
- Do not ask once per file.
- Do not overwrite files before the user confirms.
- Keep the source-directory overlap guard.
- Do not use the destination as a source.

## Precautions

- Use lowercase names. This prevents case differences between file systems.
- Use `_` only. This prevents sanitizer and contract differences.
- Generate codes from the final order. Random codes break sorting.
- Keep one code width. Mixed widths break sorting.
- Do not trust a code outside the valid range.
- Do not use the title alone for duplicate detection. The order code separates equal titles.
- Do not use Unicode in the suffix. Primitive players may not sort it correctly.
- Do not exceed the file name length limit of the target file system.
- Do not change the contract after release. Add a new version if it must change.

## Future Use

- Keep the prefix as the app marker.
- Keep the order code separate from the track name.
- Keep the suffix optional for future metadata fields.
- Add a new contract for a new format. Do not change this contract silently.
