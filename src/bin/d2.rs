use std::fs;

fn run(program: &str) -> i64 {
	let mut distance_travelled = 0;
    for c in program.chars() {
        let target: i64 = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            '\n' => break,
            _ => panic!("unknown: '{c}'"),
        };
        let inc_dist = (target - distance_travelled).rem_euclid(6);
        let inc_dist = if inc_dist == 0 { 6 } else { inc_dist };
        distance_travelled += inc_dist;
    }
    distance_travelled
}

fn sort(program: &str) -> String {
    let mut numeric: Vec<i64> = program.chars().map(|c|
        match c {
            'r' => Some(-7),
            'o' => Some(-1),
            'y' => Some(-2),
            'g' => Some(-3),
            'b' => Some(-4),
            'v' => Some(-5),
            '\n' => None,
            _ => panic!("unknown: '{c}'"),
        }
    ).flatten().collect();
    numeric.sort();
    numeric.into_iter().map(|n|
        match n {
            -7 => 'r',
            -1 => 'o',
            -2 => 'y',
            -3 => 'g',
            -4 => 'b',
            -5 => 'v',
            _ => panic!("unknown: '{n}'"),
        }
    ).collect()
}

fn main() {
    let input = fs::read_to_string("dat/d2.txt").unwrap();
    let part1 = run(&input);
    println!("{part1}");
    let part2 = run(&sort(&input));
    println!("{part2}");
}
