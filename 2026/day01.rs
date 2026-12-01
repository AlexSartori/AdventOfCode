use std::collections::HashMap;

pub fn part_one(lines: impl Iterator<Item = String>) -> i32 {
    let mut id_to_n: HashMap<usize, i32> = HashMap::new();

    for l in lines {
        let id = l.parse().unwrap();
        let n = id_to_n.get(&id).unwrap_or(&0);
        id_to_n.insert(id, n + 1);
    }

    let mut id_sorted: Vec<(&usize, &i32)> = id_to_n.iter().collect();
    id_sorted.sort_by(|a, b| a.1.cmp(b.1));

    id_sorted.iter()
        .rev()
        .take(3)
        .fold(1i32, |acc, it| acc * *it.0 as i32)
}

pub fn part_two(lines: impl Iterator<Item = String>) -> i32 {
    let mut id_to_n: HashMap<usize, i32> = HashMap::new();

    for l in lines {
        let id = l.parse().unwrap();
        let n = id_to_n.get(&id).unwrap_or(&0);
        id_to_n.insert(id, n + 1);
    }

    let mut id_sorted: Vec<(&usize, &i32)> = id_to_n.iter().collect();
    id_sorted.sort_by(|a, b| a.1.cmp(b.1));

    id_sorted.iter()
        .take(3)
        .fold(1i32, |acc, it| acc * *it.0 as i32)
}