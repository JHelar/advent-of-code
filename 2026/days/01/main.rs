use std::collections::HashMap;

fn read_ids() -> HashMap<i32, usize> {
    let mut id_map = HashMap::default();

    for id in std::io::stdin().lines().filter_map(|line| {
        line.ok()
            .and_then(|id_string| id_string.parse::<i32>().ok())
    }) {
        id_map
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    id_map
}

fn part1() -> Option<i32> {
    let id_map = read_ids();
    let mut id_entries = id_map.into_iter().collect::<Vec<(i32, usize)>>();

    id_entries.sort_by(|(_, a), (_, b)| b.cmp(a));
    let result = id_entries
        .iter()
        .take(3)
        .fold(1i32, |acc, &(id, _)| acc * id);
    Some(result)
}

fn part2() -> Option<i32> {
    let id_map = read_ids();
    let mut id_entries = id_map.into_iter().collect::<Vec<(i32, usize)>>();

    id_entries.sort_by(|(_, a), (_, b)| a.cmp(b));
    let result = id_entries
        .iter()
        .take(3)
        .fold(1i32, |acc, &(id, _)| acc * id);
    Some(result)
}

fn main() {
    println!("--- Day 1: Dusty Shed ---");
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
