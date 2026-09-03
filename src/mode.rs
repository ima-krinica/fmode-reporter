//! Parsing and normalization of POSIX permission bits.
//!
//! Two spellings are supported: octal literals such as `0755`, and symbolic
//! clauses such as `u=rwx,go=rx`. Both are normalized to the low nine bits.

use std::collections::HashMap;

/// Bits retained after normalization.
pub const MASK: u32 = 0o777;

/// A normalized permission triple.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    bits: u32,
}

/// Parse failure with the offending input preserved for reporting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeError {
    pub input: String,
    pub reason: &'static str,
}

impl ModeError {
    fn new(input: &str, reason: &'static str) -> ModeError {
        ModeError {
            input: input.to_string(),
            reason,
        }
    }
}

fn class_shifts() -> HashMap<char, u32> {
    HashMap::from([('u', 6u32), ('g', 3), ('o', 0)])
}

fn permission_bits() -> HashMap<char, u32> {
    HashMap::from([('r', 0o4u32), ('w', 0o2), ('x', 0o1)])
}

impl Mode {
    /// Build a mode from raw bits, masking anything above the low nine.
    pub fn new(bits: u32) -> Mode {
        Mode { bits: bits & MASK }
    }

    /// The normalized bit pattern.
    pub fn bits(&self) -> u32 {
        self.bits
    }

    /// Parse an octal literal, with an optional `0` or `0o` prefix.
    pub fn parse_octal(input: &str) -> Result<Mode, ModeError> {
        let trimmed = input.trim();
        let body = if let Some(rest) = trimmed.strip_prefix("0o") {
            rest
        } else if trimmed.len() > 1 && trimmed.starts_with('0') {
            &trimmed[1..]
        } else {
            trimmed
        };
        if body.is_empty() || body.len() > 4 {
            return Err(ModeError::new(input, "expected one to four octal digits"));
        }
        if !body.chars().all(|c| ('0'..='7').contains(&c)) {
            return Err(ModeError::new(input, "digit outside the octal range"));
        }
        let value = u32::from_str_radix(body, 8)
            .map_err(|_| ModeError::new(input, "octal overflow"))?;
        Ok(Mode::new(value))
    }

    /// Parse a comma separated list of symbolic clauses starting from zero.
    pub fn parse_symbolic(input: &str) -> Result<Mode, ModeError> {
        let shifts = class_shifts();
        let permissions = permission_bits();
        let mut mode = Mode::new(0);
        for clause in input.split(',') {
            let clause = clause.trim();
            if clause.is_empty() {
                return Err(ModeError::new(input, "empty clause"));
            }
            let mut chars = clause.chars().peekable();
            let mut classes: Vec<char> = Vec::new();
            while let Some(&c) = chars.peek() {
                if "ugoa".contains(c) {
                    classes.push(c);
                    chars.next();
                } else {
                    break;
                }
            }
            if classes.is_empty() {
                classes.push('a');
            }
            let op = match chars.next() {
                Some(c @ ('+' | '-' | '=')) => c,
                _ => return Err(ModeError::new(input, "clause needs +, - or =")),
            };
            let mut mask = 0u32;
            let mut letters = 0usize;
            while let Some(&c) = chars.peek() {
                match permissions.get(&c) {
                    Some(bit) => {
                        mask |= bit;
                        letters += 1;
                        chars.next();
                    }
                    None => return Err(ModeError::new(input, "unknown permission letter")),
                }
            }
            if letters == 0 && op != '=' {
                return Err(ModeError::new(input, "clause has no permission letters"));
            }
            let targets: Vec<char> = if classes.contains(&'a') {
                vec!['u', 'g', 'o']
            } else {
                classes
            };
            for class in targets {
                let shift = match shifts.get(&class) {
                    Some(shift) => *shift,
                    None => return Err(ModeError::new(input, "unknown class letter")),
                };
                let field = mask << shift;
                match op {
                    '+' => mode.bits |= field,
                    '-' => mode.bits &= !field,
                    _ => {
                        mode.bits &= !(0o7 << shift);
                        mode.bits |= field;
                    }
                }
            }
        }
        Ok(Mode::new(mode.bits))
    }

    /// Four-digit octal rendering, for example `0755`.
    pub fn to_octal(&self) -> String {
        format!("{:04o}", self.bits)
    }

    /// Nine character rendering, for example `rwxr-xr-x`.
    pub fn to_symbolic(&self) -> String {
        let mut out = String::with_capacity(9);
        for shift in [6u32, 3, 0] {
            let field = (self.bits >> shift) & 0o7;
            out.push(if field & 0o4 != 0 { 'r' } else { '-' });
            out.push(if field & 0o2 != 0 { 'w' } else { '-' });
            out.push(if field & 0o1 != 0 { 'x' } else { '-' });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_octal() {
        assert_eq!(Mode::parse_octal("755").unwrap().bits(), 0o755);
    }

    #[test]
    fn parses_prefixed_octal() {
        assert_eq!(Mode::parse_octal("0755").unwrap().bits(), 0o755);
        assert_eq!(Mode::parse_octal("0o644").unwrap().bits(), 0o644);
    }

    #[test]
    fn rejects_digit_outside_octal() {
        assert!(Mode::parse_octal("0899").is_err());
    }

    #[test]
    fn applies_symbolic_add() {
        assert_eq!(Mode::parse_symbolic("a+r").unwrap().bits(), 0o444);
    }

    #[test]
    fn symbolic_equals_resets_field() {
        assert_eq!(Mode::parse_symbolic("u=rwx,g=rx,o=").unwrap().bits(), 0o750);
    }

    #[test]
    fn rejects_empty_clause() {
        assert!(Mode::parse_symbolic("u+r,").is_err());
    }

    #[test]
    fn renders_symbolic() {
        assert_eq!(Mode::new(0o754).to_symbolic(), "rwxr-xr--");
    }

    #[test]
    fn masks_high_bits() {
        assert_eq!(Mode::new(0o4755).bits(), 0o755);
    }
}
