use std::{collections::HashSet, fmt::Display};

struct Barcode {
    source: String,
    chars: Vec<char>,
    potential_any: HashSet<char>,
}

impl Barcode {
    fn from_string(string: String) -> Option<Self> {
        let source = string.trim().to_string();
        if source.len() == 0 {
            return None;
        }

        let mut potential_any = string
            .chars()
            .filter(|&c| c != '?')
            .collect::<HashSet<char>>();
        if potential_any.len() == 0 {
            potential_any.insert('r');
        }

        Some(Self {
            chars: source.chars().filter(|&c| c != '\0').collect(),
            source,
            potential_any,
        })
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.source)
    }
}

impl Barcode {
    fn find_pattern(&self) -> String {
        let any_char = self.potential_any.iter().next().unwrap();

        for size in 1usize..self.chars.len() {
            let mut pattern = vec!['?'; size];
            let mut success = true;
            for (index, &barcode_char) in self.chars.iter().enumerate() {
                let pattern_index = index % pattern.len();

                if pattern[pattern_index] == '?' {
                    pattern[pattern_index] = barcode_char;
                    continue;
                }

                if barcode_char == '?' || barcode_char == pattern[pattern_index] {
                    continue;
                }

                success = false;
                break;
            }

            if success {
                return pattern
                    .into_iter()
                    .map(|c| if c == '?' { *any_char } else { c })
                    .collect();
            }
        }

        self.chars
            .iter()
            .map(|&c| if c == '?' { *any_char } else { c })
            .collect()
    }
}

fn read_barcodes() -> Vec<Barcode> {
    std::io::stdin()
        .lines()
        .filter_map(|line| {
            line.ok()
                .and_then(|line| Barcode::from_string(line.trim().to_string()))
        })
        .collect()
}

fn part1() -> Option<usize> {
    let barcodes = read_barcodes();
    let mut total_size = 0;
    for barcode in barcodes.iter() {
        let pattern = barcode.find_pattern();
        total_size += pattern.len();
    }
    Some(total_size)
}

fn part2() -> Option<usize> {
    let barcodes = read_barcodes();
    let mut mega_barcode_source = String::new();
    for barcode in barcodes {
        mega_barcode_source.push_str(&barcode.source);
    }

    let mega_barcode =
        Barcode::from_string(mega_barcode_source).expect("should have a mega barcode");

    let pattern = mega_barcode.find_pattern();
    Some(pattern.len())
}

fn main() {
    println!("--- Day 4: Perilous Pier ---");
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
