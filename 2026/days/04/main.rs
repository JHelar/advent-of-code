use std::collections::HashSet;

struct Barcode {
    source: String,
    potential_any: HashSet<char>,
}

// ?rv -> [vr]rv -> [vr]v

// rbrbrb

impl Barcode {
    fn from_string(string: String) -> Self {
        let source = string.to_string();
        let mut potential_any = string
            .chars()
            .filter(|&c| c != '?')
            .collect::<HashSet<char>>();
        if potential_any.len() == 0 {
            potential_any.insert('r');
        }

        Self {
            source,
            potential_any,
        }
    }
}

fn print(barcode: &Barcode) {
    
}

fn read_barcodes() -> Vec<Barcode> {
    std::io::stdin()
        .lines()
        .filter_map(|line| line.ok())
        .map(|line| Barcode::from_string(line.trim().to_string()))
        .collect()
}

fn part1() -> Option<isize> {
    None
}

fn part2() -> Option<isize> {
    None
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
