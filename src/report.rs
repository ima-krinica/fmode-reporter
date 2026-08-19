//! Human readable rendering of normalized permission bits.

use crate::mode::Mode;
use std::collections::HashMap;

/// Class names in the order they are printed.
pub const CLASSES: [&str; 3] = ["user", "group", "other"];

/// Right shift applied to the field for each class.
pub const SHIFTS: [u32; 3] = [6, 3, 0];

fn letters() -> HashMap<u32, char> {
    HashMap::from([(0o4u32, 'r'), (0o2, 'w'), (0o1, 'x')])
}

/// One line per class, showing the octal field and its letters.
pub fn describe(mode: Mode) -> Vec<String> {
    let map = letters();
    let mut lines = Vec::new();
    for (name, shift) in CLASSES.iter().zip(SHIFTS.iter()) {
        let field = (mode.bits() >> shift) & 0o7;
        let mut chars = String::new();
        for bit in [0o4u32, 0o2, 0o1] {
            chars.push(if field & bit != 0 { map[&bit] } else { '-' });
        }
        lines.push(format!("{:<6} {} {}", name, field, chars));
    }
    lines
}

/// Full table for a mode, terminated by a newline.
pub fn render(mode: Mode) -> String {
    let mut out = String::new();
    out.push_str(&format!("octal    {}\n", mode.to_octal()));
    out.push_str(&format!("symbolic {}\n", mode.to_symbolic()));
    for line in describe(mode) {
        out.push_str(&line);
        out.push('\n');
    }
    out
}
