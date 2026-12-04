use std::fs;

fn solve(line: &str) -> usize {
    'sizes: for size in 1..=line.len() {
        let mut solution = vec![None; size];
        for (i, c) in line.chars().filter_map(|c| if c == '\n' { None } else { Some(c) }).enumerate() {
            if c != '?' {
                let s = &mut solution[i % size];
                match *s {
                    None => { *s = Some(c); }
                    Some(s) if s == c => {}
                    Some(_) => { continue 'sizes }
                }
            }
        }
        return size;
    }
    panic!("what");
}

fn main() {
    let input = fs::read_to_string("dat/d4.txt").unwrap();

    let part1: usize = input.lines().map(solve).sum();
    println!("{part1}");

    let part2: usize = solve(&input);
    println!("{part2}");
}
