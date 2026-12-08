#[derive(Debug)]
struct Password {
    seed: String,
    start: u64,
    length: u64,
}

impl Password {
    fn new() -> Self {
        Self {
            seed: String::new(),
            start: 0,
            length: 0,
        }
    }

    fn add_info(&mut self, line: &str) {
        let (command, value) = line.split_once(": ").unwrap();
        match command {
            "Seed" => self.seed = value.to_string(),
            "Password start" => self.start = value.parse().unwrap(),
            "Password length" => self.length = value.parse().unwrap(),
            _ => println!("Unknown command '{command}'"),
        }
    }

    fn generate_password_password(&self) -> String {
        let seed = self.seed.as_bytes();
        let first = self.start - 1;

        (0..self.length)
            .map(|offset| password_byte(seed, first + offset))
            .map(char::from)
            .collect()
    }
}

fn password_byte(seed: &[u8], position: u64) -> u8 {
    let seed_length = seed.len() as u128;
    let mut position = position as u128;

    loop {
        if position < seed_length {
            return seed[position as usize];
        }

        let offset = position - seed_length;
        let block = containing_block(offset);
        let index_in_block = offset - block_start(block);
        position = 2 * block - index_in_block;
    }
}

fn containing_block(offset: u128) -> u128 {
    (isqrt(8 * offset + 1) - 1) / 2
}

fn block_start(block: u128) -> u128 {
    block * (block + 1) / 2
}

fn isqrt(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }

    let mut root = (n as f64).sqrt() as u128;
    while root * root > n {
        root -= 1;
    }
    while (root + 1) * (root + 1) <= n {
        root += 1;
    }
    root
}

fn read_password() -> Password {
    let mut password = Password::new();

    for line in std::io::stdin()
        .lines()
        .filter_map(|line| line.ok())
        .map(|line| line.trim().to_string())
    {
        password.add_info(&line);
    }

    password
}

fn part1() -> Option<String> {
    let password = read_password();
    Some(password.generate_password_password())
}

fn part2() -> Option<String> {
    let mut password = read_password();
    password.start += 100000000000000;
    Some(password.generate_password_password())
}

fn main() {
    println!("--- Day 8: Word Pass ---");

    match std::env::args().nth(1).as_deref() {
        Some(part) => {
            let result = match part {
                "1" => part1(),
                "2" => part2(),
                _ => panic!("💥 Invalid part number: {part}"),
            };
            if let Some(result) = result {
                println!("🎁 Result part {part}: {result}");
            }
        }
        None => {
            if let Some(result) = part1() {
                println!("🎁 Result part 1: {result}");
            }
            if let Some(result) = part2() {
                println!("🎁 Result part 2: {result}");
            }
        }
    }
}

#[cfg(test)]
mod test {
    use crate::Password;

    #[test]
    fn test_case_part1() {
        let password = Password {
            seed: "abcde".to_string(),
            start: 60,
            length: 8,
        };

        assert_eq!(password.generate_password_password(), "dceacbed");
    }

    #[test]
    fn test_case_part2() {
        let password = Password {
            seed: "abcde".to_string(),
            start: 100000000000060,
            length: 8,
        };

        assert_eq!(password.generate_password_password(), "edebcaac");
    }
}
