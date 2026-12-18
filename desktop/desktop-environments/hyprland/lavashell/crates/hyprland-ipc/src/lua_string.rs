// SPDX-License-Identifier: GPL-3.0-only
pub fn quoted(text: &str) -> String {
    let mut literal = String::with_capacity(text.len() + 2);
    literal.push('"');
    for character in text.chars() {
        match character {
            '"' | '\\' => {
                literal.push('\\');
                literal.push(character);
            }
            control if control.is_ascii_control() => {
                let code = u32::from(control);
                let digits = [code / 100, code / 10 % 10, code % 10];
                literal.push('\\');
                literal.extend(
                    digits
                        .map(|digit| char::from_digit(digit, 10))
                        .into_iter()
                        .flatten(),
                );
            }
            _ => literal.push(character),
        }
    }
    literal.push('"');
    literal
}

#[cfg(test)]
mod tests;
