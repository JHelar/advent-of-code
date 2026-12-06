use std::collections::HashSet;

#[derive(Debug, Clone)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

impl TryFrom<String> for Button {
    type Error = ();

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value == "[bksp]" {
            return Ok(Self::Backspace);
        }
        if value == "[oct]" {
            return Ok(Self::Octal);
        }
        let mut chars = value.chars();
        chars.next().unwrap();

        let sign_or_digit = chars.next().unwrap();
        let end_bracket_or_arrow_base_or_digit = chars.next().unwrap();

        if char::is_numeric(sign_or_digit) && end_bracket_or_arrow_base_or_digit == ']' {
            return Ok(Button::Append(
                i32::from_str_radix(&format!("{sign_or_digit}"), 10).unwrap(),
            ));
        }

        if char::is_numeric(end_bracket_or_arrow_base_or_digit) && sign_or_digit == '/' {
            return Ok(Button::Divide(
                i32::from_str_radix(&format!("{end_bracket_or_arrow_base_or_digit}"), 10).unwrap(),
            ));
        }

        if char::is_numeric(end_bracket_or_arrow_base_or_digit) && sign_or_digit == '*' {
            return Ok(Button::Multiply(
                i32::from_str_radix(&format!("{end_bracket_or_arrow_base_or_digit}"), 10).unwrap(),
            ));
        }

        // Append, consume >
        chars.next().unwrap();

        let append_to = chars.next().unwrap();
        if char::is_numeric(sign_or_digit) && char::is_numeric(append_to) {
            let from = i32::from_str_radix(&format!("{sign_or_digit}"), 10).unwrap();
            let to = i32::from_str_radix(&format!("{append_to}"), 10).unwrap();
            return Ok(Button::Replace(from, to));
        }

        Err(())
    }
}

#[derive(Debug, Clone)]
struct Microwave {
    value: i32,
    press_count: usize,
    max_value: Option<i32>,
    max_press: Option<usize>
}

impl Microwave {
    fn new() -> Self {
        Self { value: 0, max_value: None, max_press: None, press_count: 0 }
    }

    fn set_max_value(&mut self, max_value: i32) {
        self.max_value = Some(max_value);
    }

    fn set_max_press(&mut self, max_press: usize) {
        self.max_press = Some(max_press);
    }

    fn press(&mut self, button: &Button) -> Result<(), ()> {
        if self.max_press.is_some_and(|max_press| self.press_count >= max_press) {
            return Err(())
        }

        let new_number = match button {
            Button::Append(number) => (self.value * 10) + *number,
            Button::Divide(number) => self.value / number,
            Button::Multiply(number) => self.value * number,
            Button::Backspace => self.value / 10,
            Button::Replace(from, to) => {
                let from = from.to_string();
                let to = to.to_string();

                self.value
                    .to_string()
                    .replace(&from, &to)
                    .parse::<i32>()
                    .unwrap_or(0)
            }
            Button::Octal => {
                let mut result = 0;
                let mut position = 1;
                let mut number = self.value;

                while number > 0 {
                    let reminder = number & 7;
                    result += reminder * position;

                    position *= 10;
                    number >>= 3;
                }

                result
            }
        };

        if let Some(max_value) = self.max_value {
            if new_number > max_value {
                return Err(());
            }
        }
        self.press_count += 1;
        self.value = new_number;
        Ok(())
    }
}

fn find_combinations(
    microwave: &mut Microwave,
    buttons: &Vec<Button>,
    results: &mut HashSet<i32>,
) {
    if microwave.max_value.is_some() && !results.insert(microwave.value) {
        return;
    } else if microwave.max_press.is_some() {
        results.insert(microwave.value);
    }

    for button in buttons.iter() {
        let mut next_microwave = microwave.clone();
        if next_microwave.press(button).is_ok() {
            find_combinations(
                &mut next_microwave,
                buttons,
                results
            );
        };
    }
}

fn read_buttons() -> Vec<Button> {
    let mut button_line = String::new();

    std::io::stdin().read_line(&mut button_line).unwrap();

    button_line
        .split_whitespace()
        .filter_map(|button_str| button_str.trim().to_string().try_into().ok())
        .collect()
}

fn part1() -> Option<i32> {
    let buttons = read_buttons();

    let mut microwave = Microwave::new();
    microwave.set_max_press(3);

    let mut results_hash = HashSet::new();
    find_combinations(&mut microwave, &buttons, &mut results_hash);

    let result = results_hash
        .into_iter()
        .sum();

    Some(result)
}

fn part2() -> Option<i32> {
    let buttons = read_buttons();

    let mut microwave = Microwave::new();
    microwave.set_max_value(9999);

    let mut results_hash = HashSet::new();
    find_combinations(&mut microwave, &buttons, &mut results_hash);

    let result = results_hash
        .into_iter()
        .sum();
    Some(result)
}

fn main() {
    println!("--- Day 5: Rhythmic Factory ---");
    if let Some(part) = std::env::args().skip(1).next() {
        if let Some(result) = match part.as_str() {
            "1" => part1(),
            "2" => part2(),
            _ => panic!("💥 Invalid part number: {part}"),
        } {
            println!("🎁 Result part {part}: {result}");
        }
    } else {
        if let Some(result_1) = part1() {
            println!("🎁 Result part 1: {result_1}");
        }
        if let Some(result_2) = part2() {
            println!("🎁 Result part 2: {result_2}");
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{Button, Microwave};

    #[test]
    fn append_replaces_zero_with_digit() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(3)).unwrap();

        assert_eq!(microwave.value, 3);
    }

    #[test]
    fn append_adds_digit_to_displayed_value() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(3)).unwrap();
        microwave.press(&Button::Append(3)).unwrap();

        assert_eq!(microwave.value, 33);
    }

    #[test]
    fn multiply_zero_stays_zero() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Multiply(11)).unwrap();

        assert_eq!(microwave.value, 0);
    }

    #[test]
    fn multiply_multiplies_displayed_value() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(1)).unwrap();
        microwave.press(&Button::Append(2)).unwrap();
        microwave.press(&Button::Append(3)).unwrap();
        microwave.press(&Button::Multiply(11)).unwrap();

        assert_eq!(microwave.value, 1353);
    }

    #[test]
    fn divide_rounds_down() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(1)).unwrap();
        microwave.press(&Button::Append(1)).unwrap();
        microwave.press(&Button::Append(8)).unwrap();
        microwave.press(&Button::Divide(7)).unwrap();

        assert_eq!(microwave.value, 16);
    }

    #[test]
    fn divide_can_be_pressed_repeatedly() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(1)).unwrap();
        microwave.press(&Button::Append(1)).unwrap();
        microwave.press(&Button::Append(8)).unwrap();
        microwave.press(&Button::Divide(7)).unwrap();
        microwave.press(&Button::Divide(7)).unwrap();

        assert_eq!(microwave.value, 2);
    }

    #[test]
    fn replace_changes_all_matching_digits() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(1)).unwrap();
        microwave.press(&Button::Append(0)).unwrap();
        microwave.press(&Button::Append(1)).unwrap();
        microwave.press(&Button::Replace(1, 8)).unwrap();

        assert_eq!(microwave.value, 808);
    }

    #[test]
    fn replace_zero_replaces_displayed_zero() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Replace(0, 8)).unwrap();

        assert_eq!(microwave.value, 8);
    }

    #[test]
    fn octal_replaces_value_with_octal_digits() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(1)).unwrap();
        microwave.press(&Button::Append(2)).unwrap();
        microwave.press(&Button::Append(3)).unwrap();
        microwave.press(&Button::Octal,).unwrap();

        assert_eq!(microwave.value, 173);
    }

    #[test]
    fn octal_can_be_pressed_repeatedly() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(1)).unwrap();
        microwave.press(&Button::Append(2)).unwrap();
        microwave.press(&Button::Append(3)).unwrap();
        microwave.press(&Button::Octal,).unwrap();
        microwave.press(&Button::Octal,).unwrap();

        assert_eq!(microwave.value, 255);
    }

    #[test]
    fn backspace_removes_rightmost_digit() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(2)).unwrap();
        microwave.press(&Button::Append(6)).unwrap();
        microwave.press(&Button::Backspace,).unwrap();

        assert_eq!(microwave.value, 2);
    }

    #[test]
    fn backspace_turns_one_digit_value_into_zero() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(2)).unwrap();
        microwave.press(&Button::Backspace,).unwrap();

        assert_eq!(microwave.value, 0);
    }

    #[test]
    fn backspace_on_zero_stays_zero() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Backspace,).unwrap();

        assert_eq!(microwave.value, 0);
    }

    #[test]
    fn octal_then_divide() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(9)).unwrap();
        microwave.press(&Button::Octal,).unwrap();
        microwave.press(&Button::Divide(2)).unwrap();

        assert_eq!(microwave.value, 5);
    }

    #[test]
    fn append_then_multiply_then_backspace() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(9)).unwrap();
        microwave.press(&Button::Multiply(9)).unwrap();
        microwave.press(&Button::Backspace,).unwrap();

        assert_eq!(microwave.value, 8);
    }

    #[test]
    fn append_zero_then_replace() {
        let mut microwave = Microwave::new();

        microwave.press(&Button::Append(9)).unwrap();
        microwave.press(&Button::Append(0)).unwrap();
        microwave.press(&Button::Replace(0, 9)).unwrap();

        assert_eq!(microwave.value, 99);
    }
}
