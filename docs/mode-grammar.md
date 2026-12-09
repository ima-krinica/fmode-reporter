# Mode grammar

Octal form:

    [0 | 0o] digit{1,4}

Digits must be in `0..=7`. Values above the low nine bits are masked away.

Symbolic form, comma separated clauses:

    clause  := classes op permissions
    classes := [ugoa]+
    op      := '+' | '-' | '='
    perms   := [rwx]*

A missing class list means `a`. `=` clears the field first, `+` and `-` are
relative to the bits accumulated earlier in the same expression.
