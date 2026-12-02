use std::fs;
use std::collections::HashMap;

fn main() {
    let mut counts : HashMap<i32, i32> = HashMap::new();

    let input = fs::read_to_string("dat/d1.txt").unwrap();
    for l in input.lines() {
        let id = l.parse().unwrap();
        if !counts.contains_key(&id) {
            counts.insert(id, 0);
        }
        *counts.get_mut(&id).unwrap() += 1;
    };

    let mut p1counts: Vec<_> = counts.iter().map(|(id, count)| (-count, id)).collect();
    p1counts.sort();
    let mut p1counts = p1counts.iter().map(|(_, id)| *id);
    let part1 = p1counts.next().unwrap() * p1counts.next().unwrap() * p1counts.next().unwrap();
    println!("{part1}");

    let mut p2counts: Vec<_> = counts.iter().map(|(id, count)| (count, id)).collect();
    p2counts.sort();
    let mut p2counts = p2counts.iter().map(|(_, id)| *id);
    let part2 = p2counts.next().unwrap() * p2counts.next().unwrap() * p2counts.next().unwrap();
    println!("{part2}");
}
