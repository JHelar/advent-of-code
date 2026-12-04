use std::{collections::{HashSet, VecDeque}, fmt::Display};

struct Barcode {
    source:  String,
    chars: Vec<char>,
    potential_any: HashSet<char>,
}

// ?rv -> [vr]rv -> [vr]v

// rbrbrb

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
            chars: source.chars().collect(),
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

fn test_pattern(pattern: &Vec<char>, barcode: &Barcode) -> Result<Option<String>, ()> {
    if pattern.len() > barcode.chars.len() {
        return Err(())
    }

    let pattern_chars = pattern.iter().cycle().enumerate().take(barcode.chars.len());
    for (index, pattern_char) in pattern_chars {
        if barcode.chars[index] != *pattern_char {
            return Ok(None);
        }
    }
    Ok(Some(pattern.iter().cycle().take(barcode.chars.len()).collect()))
}

fn print(barcode: &Barcode) -> Result<(usize, String), ()> {
    let mut queue: VecDeque<(Vec<char>, usize)> = VecDeque::default();
    queue.push_back((Vec::default(), 0usize));

    while let Some((pattern, cursor)) = queue.pop_front() {
        match barcode.chars[cursor] {
            '?' => {
                todo!("Handle the ? case")
            },
            c => {
                let mut new_pattern = pattern.clone();
                println!("Testing: {c} -> {:#?}", new_pattern);
                new_pattern.push(c);

                match test_pattern(&new_pattern, barcode) {
                    Ok(Some(result)) => {
                        return Ok((new_pattern.len(), result))
                    },
                    Ok(None) => {
                        queue.push_back((new_pattern, cursor + 1));
                    },
                    Err(()) => {}
                }                
            }
        }  
    };

    Err(())
}

fn read_barcodes() -> Vec<Barcode> {
    std::io::stdin()
        .lines()
        .filter_map(|line| line.ok().and_then(|line| Barcode::from_string(line.trim().to_string())))
        .collect()
}

fn part1() -> Option<isize> {
    let barcodes = read_barcodes();
    for barcode in barcodes.iter() {
        println!("Do: {barcode}");
        match print(barcode) {
            Ok((size, barcode)) => {
                println!("{barcode}: {size} -> {barcode}");
            },
            Err(()) => {
                println!("Oh dear")
            }
        }
    }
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
