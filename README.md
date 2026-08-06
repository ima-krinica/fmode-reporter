# fmode-reporter

A small reporter for POSIX permission bits. It accepts an octal literal or a
symbolic clause, normalizes the result to nine bits, and prints it.

    cargo run -- 0755
