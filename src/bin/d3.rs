use std::fs;

fn main() {
    let input = fs::read_to_string("dat/d3.txt").unwrap();
    let trees: Vec<Vec<bool>> = input.lines().map(|line| line.chars().map(|c| match c { '.' => false, '#' => true, _ => panic!("what -'{c}'-") }).collect()).collect();

    let mut part1 = 0;
    for size in 1..core::cmp::min(trees.len(), trees[0].len()) {
        for x in 0..(trees.len()-size) {
            for y in 0..(trees[0].len()-size) {
                let a = trees[x][y];
                let b = trees[x+size][y];
                let c = trees[x+size][y+size];
                let d = trees[x][y+size];
                if a && b && c && d {
                    part1 += 1;
                }
            }
        }
    }
    println!("{part1}");

    let mut part2 = 0;
    for size in 1..core::cmp::min(trees.len(), trees[0].len()) {
        for angle in 0..=size-1 {
            for x in 0..(trees.len()-size) {
                for y in 0..(trees[0].len()-size) {
                    let a = trees[x+angle][y];
                    let b = trees[x+size][y+angle];
                    let c = trees[x+size-angle][y+size];
                    let d = trees[x][y+size-angle];
                    if a && b && c && d {
                        part2 += 1;
                    }
                }
            }
        }
    }
    println!("{part2}");
}
