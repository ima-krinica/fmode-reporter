# fmode-reporter

A small command-line reporter for POSIX permission bits. It accepts either an
octal literal (`0755`) or a symbolic clause (`u=rwx,go=rx`) and prints the
normalized result. The `--check` mode compares two spellings of the same mode
and exits non-zero when they disagree, which is handy when test fixtures assert
on mode columns exported from CSV directory listings.

## Behaviour

- Octal input takes one to four digits with an optional `0` or `0o` prefix; the
  high bits are masked off, so only the low nine bits survive normalization.
- Symbolic input is parsed clause by clause: class letters (`u`, `g`, `o`, `a`),
  then `+`, `-` or `=`, then any of `r`, `w`, `x`.
- `=` clears the target field before setting it; `+` and `-` are relative to the
  bits accumulated so far in the same expression.
- `--format` selects `table` (default), `octal` or `symbolic`.
- `--check` prints one comparison line and sets the exit code: 0 on agreement,
  1 on mismatch, 2 on a usage or parse error.

## Usage

    cargo run -- 0755
    cargo run -- u=rwx,go=rx --format symbolic
    cargo run -- 0644 --check 644

Table output for `fmode 0754`:

    octal    0754
    symbolic rwxr-xr--
    user   7 rwx
    group  5 r-x
    other  4 r--

## Limits

Symbolic parsing ignores the `s`, `t` and `X` extensions; set-id and sticky bits
are masked out rather than reported. The tool never touches the filesystem, so
it cannot read a mode from a path and does not follow symlinks.

## Tests

    cargo test
