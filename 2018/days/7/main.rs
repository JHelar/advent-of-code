use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
};

fn read_input() -> (
    HashMap<String, HashSet<String>>,
    HashMap<String, HashSet<String>>,
) {
    let mut keys: HashMap<String, HashSet<String>> = HashMap::default();
    let mut doors: HashMap<String, HashSet<String>> = HashMap::default();

    std::io::stdin()
        .lines()
        .filter(|line| line.is_ok())
        .map(|line| line.unwrap().trim().to_string())
        .for_each(|line| {
            let key = line["Step ".len().."Step ".len() + 1].to_string();
            let door = line["Step X must be finished before step ".len()
                .."Step X must be finished before step ".len() + 1]
                .to_string();

            if let Some(doors) = keys.get_mut(&key) {
                doors.insert(door.clone());
            } else {
                keys.insert(key.clone(), HashSet::from([door.clone()]));
            }

            if let Some(keys) = doors.get_mut(&door) {
                keys.insert(key);
            } else {
                doors.insert(door.clone(), HashSet::from([key]));
            }
        });

    (keys, doors)
}

fn part1() -> Option<String> {
    let (keys, mut doors) = read_input();
    let mut visit: Vec<_> = keys
        .iter()
        .filter(|(key, _)| !doors.contains_key(*key))
        .map(|key| key.0.clone())
        .collect();

    visit.sort_by(|a, b| b.cmp(a));

    let last_key = doors
        .iter()
        .find(|(door, _)| !keys.contains_key(*door))
        .unwrap()
        .0
        .clone();

    let mut visited = Vec::new();

    while let Some(current_key) = visit.pop() {
        visited.push(current_key.clone());
        if current_key == last_key {
            break;
        }

        doors.iter_mut().for_each(|(_, keys)| {
            keys.remove(&current_key);
        });

        let mut next_keys: Vec<String> = keys
            .get(&current_key)
            .unwrap()
            .iter()
            .map(|key| key.clone())
            .filter(|key| {
                !visit.iter().any(|visit_key| visit_key == key)
                    && doors.get(key).is_some_and(|keys| keys.len() == 0)
            })
            .collect::<Vec<String>>();

        visit.append(&mut next_keys);
        visit.sort_by(|a, b| {
            let a_keys = if let Some(keys) = doors.get(a) {
                keys.len()
            } else {
                0
            };
            let b_keys = if let Some(keys) = doors.get(b) {
                keys.len()
            } else {
                0
            };

            match b_keys.cmp(&a_keys) {
                Ordering::Equal => b.cmp(a),
                ordering => ordering,
            }
        });
    }

    Some(visited.join(""))
    // Some(path)
}

fn part2() -> Option<u32> {
    let (keys, mut doors) = read_input();
    let mut visit: Vec<_> = keys
        .iter()
        .filter(|(key, _)| !doors.contains_key(*key))
        .map(|key| key.0.clone())
        .collect();

    visit.sort_by(|a, b| b.cmp(a));

    let last_key = doors
        .iter()
        .find(|(door, _)| !keys.contains_key(*door))
        .unwrap()
        .0
        .clone();

    let mut visited = Vec::new();

    let mut workers: Vec<(String, u32)> = vec![];
    let max_workers = 2;
    let mut active_workers = 0;

    let mut time = 0;

    'outer: loop {
        time += 1;
        for i in 0..workers.len() {
            workers[i].1 -= 1;
            if workers[i].1 == 0 {
                // time += 60;
                let worker_key = workers[i].0.clone();
                if worker_key == last_key {
                    break 'outer;
                }
                active_workers -= 1;

                visited.push(worker_key.clone());
                doors.iter_mut().for_each(|(_, keys)| {
                    keys.remove(&worker_key);
                });

                let mut next_keys: Vec<String> = keys
                    .get(&worker_key)
                    .unwrap()
                    .iter()
                    .map(|key| key.clone())
                    .filter(|key| {
                        !visit.iter().any(|visit_key| visit_key == key)
                            && doors.get(key).is_some_and(|keys| keys.len() == 0)
                    })
                    .collect::<Vec<String>>();

                visit.append(&mut next_keys);
                visit.sort_by(|a, b| {
                    let a_keys = if let Some(keys) = doors.get(a) {
                        keys.len()
                    } else {
                        0
                    };
                    let b_keys = if let Some(keys) = doors.get(b) {
                        keys.len()
                    } else {
                        0
                    };

                    match b_keys.cmp(&a_keys) {
                        Ordering::Equal => b.cmp(a),
                        ordering => ordering,
                    }
                });
            }
        }
        if active_workers < max_workers {
            if let Some(current_key) = visit.pop() {
                let cc = current_key.clone().chars().next().unwrap() as u32;

                workers.push((current_key.clone(), cc - 64));
                println!("Work: {current_key} {}", cc - 64);
                active_workers += 1;
            }
        }
    }

    println!("{:?}", visited.join(""));
    Some(time)
}

fn main() {
    println!("--- Day 7: The Sum of Its Parts ---");
    if let Some(part) = std::env::args().skip(1).next() {
        if let Some(result) = match part.as_str() {
            "1" => part1(),
            "2" => Some(part2().unwrap_or(0).to_string()),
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
