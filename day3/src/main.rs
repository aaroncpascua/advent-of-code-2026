use std::fs;
use std::collections::{HashSet};

fn count_squares(grid: &[Vec<u8>]) -> usize {
    let n = grid.len();
    let mut count = 0;

    for r in 0..n {
        for c in 0..n {
            if grid[r][c] != b'#' {
                continue;
            }
            // k = side length
            // must be > 1
            let max_k = (n - 1 - r).min(n - 1 - c);
            for k in 1..=max_k {
                if grid[r][c + k] == b'#'
                    && grid[r + k][c] == b'#'
                    && grid[r + k][c + k] == b'#'
                {
                    count += 1;
                }
            }
        }
    }
    count
}

fn count_trees(grid: &[Vec<u8>]) -> HashSet<(i32, i32)> {
    let n = grid.len();
    let mut set: HashSet<(i32, i32)> = HashSet::new();

    for r in 0..n {
        for c in 0..n {
            if grid[r][c] != b'#' {
                continue;
            }
            set.insert((r as i32, c as i32));
        }
    }
    set
}

fn count_da_rotate (trees: &HashSet<(i32, i32)>) -> usize {
    let mut count = 0;

    for &x in trees {
        for &y in trees {
            if &x == &y {
                continue;
            }
            let distance = (x.0 - y.0, x.1 - y.1);
            let corner2 = (x.0 - distance.1, x.1 + distance.0);
            let corner3 = (y.0 - distance.1, y.1 + distance.0);
            if trees.contains(&corner2) && trees.contains(&corner3)
            {
                count += 1;
            }
        }
    }

    count
}

fn main() {
    // let test_path = "C:\\Programming\\advent-of-code-2026\\day3\\input2.txt";
    // let contents = fs::read_to_string(&test_path).expect("could not read input.txt");

    let path = "C:\\Programming\\advent-of-code-2026\\day3\\input.txt";
    let contents = fs::read_to_string(&path).expect("could not read input.txt");

    let grid: Vec<Vec<u8>> = contents
        .lines()
        .map(|l| l.trim_end().bytes().collect())
        .collect();

    let answer1 = count_squares(&grid);
    let set = count_trees(&grid);

    println!("Part 1: {}", &answer1);
    println!("Part 2: {}", count_da_rotate(&set)/4);
}