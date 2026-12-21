// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/regex_bounded.rs - bounded regular-expression match for G08. The
// matcher supports literals, '.', '^', '$', character classes [a-z0-9], and
// the postfix operators '*', '+', and '?'. It counts every match step and
// returns an error when the budget runs out, so no pattern can run unbounded.

#[derive(Clone, Debug)]
enum Atom {
    Literal(char),
    Any,
    Class(Vec<(char, char)>),
    AnchorStart,
    AnchorEnd,
}

#[derive(Clone, Copy, Debug)]
enum Quant {
    One,
    ZeroOrMore,
    OneOrMore,
    Optional,
}

fn parse(pattern: &str) -> Result<Vec<(Atom, Quant)>, String> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        let atom = match chars[index] {
            '^' => {
                index += 1;
                Atom::AnchorStart
            }
            '$' => {
                index += 1;
                Atom::AnchorEnd
            }
            '.' => {
                index += 1;
                Atom::Any
            }
            '[' => {
                let end = pattern_find_char(&chars, index + 1, ']')
                    .ok_or_else(|| "unterminated character class".to_owned())?;
                let mut ranges = Vec::new();
                let mut cursor = index + 1;
                while cursor < end {
                    let lo = chars[cursor];
                    if cursor + 2 < end && chars[cursor + 1] == '-' {
                        ranges.push((lo, chars[cursor + 2]));
                        cursor += 3;
                    } else {
                        ranges.push((lo, lo));
                        cursor += 1;
                    }
                }
                index = end + 1;
                Atom::Class(ranges)
            }
            '\\' => {
                if index + 1 >= chars.len() {
                    return Err("trailing backslash in pattern".into());
                }
                index += 1;
                Atom::Literal(chars[index])
            }
            other => {
                index += 1;
                Atom::Literal(other)
            }
        };
        let quant = if index < chars.len() {
            match chars[index] {
                '*' => {
                    index += 1;
                    Quant::ZeroOrMore
                }
                '+' => {
                    index += 1;
                    Quant::OneOrMore
                }
                '?' => {
                    index += 1;
                    Quant::Optional
                }
                _ => Quant::One,
            }
        } else {
            Quant::One
        };
        out.push((atom, quant));
    }
    Ok(out)
}

fn pattern_find_char(chars: &[char], start: usize, target: char) -> Option<usize> {
    (start..chars.len()).find(|index| chars[*index] == target)
}

fn atom_matches(atom: &Atom, text: &[char], position: usize) -> bool {
    if position >= text.len() {
        return false;
    }
    match atom {
        Atom::Literal(expected) => text[position] == *expected,
        Atom::Any => text[position] != '\n',
        Atom::Class(ranges) => ranges
            .iter()
            .any(|(lo, hi)| text[position] >= *lo && text[position] <= *hi),
        Atom::AnchorStart => position == 0,
        Atom::AnchorEnd => position == text.len(),
    }
}

fn step(
    atoms: &[(Atom, Quant)],
    atom_index: usize,
    text: &[char],
    position: usize,
    steps: &mut usize,
    budget: usize,
) -> Result<bool, String> {
    *steps += 1;
    if *steps > budget {
        return Err(format!("regex step budget {budget} exceeded"));
    }
    if atom_index == atoms.len() {
        return Ok(position == text.len());
    }
    let (atom, quant) = &atoms[atom_index];
    match atom {
        Atom::AnchorStart => {
            if position != 0 {
                return Ok(false);
            }
            step(atoms, atom_index + 1, text, position, steps, budget)
        }
        Atom::AnchorEnd => {
            if position != text.len() {
                return Ok(false);
            }
            step(atoms, atom_index + 1, text, position, steps, budget)
        }
        _ => match quant {
            Quant::One => {
                if atom_matches(atom, text, position) {
                    step(atoms, atom_index + 1, text, position + 1, steps, budget)
                } else {
                    Ok(false)
                }
            }
            Quant::Optional => {
                if atom_matches(atom, text, position)
                    && step(atoms, atom_index + 1, text, position + 1, steps, budget)?
                {
                    return Ok(true);
                }
                step(atoms, atom_index + 1, text, position, steps, budget)
            }
            Quant::ZeroOrMore | Quant::OneOrMore => {
                let minimum = if matches!(quant, Quant::OneOrMore) { 1 } else { 0 };
                let mut matched = 0usize;
                let mut positions = Vec::new();
                positions.push(position);
                while atom_matches(atom, text, position + matched) {
                    matched += 1;
                    positions.push(position + matched);
                    *steps += 1;
                    if *steps > budget {
                        return Err(format!("regex step budget {budget} exceeded"));
                    }
                }
                if matched < minimum {
                    return Ok(false);
                }
                for consume in (minimum..=matched).rev() {
                    if step(
                        atoms,
                        atom_index + 1,
                        text,
                        position + consume,
                        steps,
                        budget,
                    )? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        },
    }
}

/// Return true when `pattern` matches the whole text from the start. Text
/// matching starts at position 0; a leading `.*` or `^` covers search mode.
pub fn is_match(pattern: &str, text: &str, budget: usize) -> Result<bool, String> {
    let atoms = parse(pattern)?;
    let chars: Vec<char> = text.chars().collect();
    let mut steps = 0usize;
    step(&atoms, 0, &chars, 0, &mut steps, budget)
}
