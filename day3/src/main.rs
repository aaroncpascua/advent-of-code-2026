use std::fs;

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

fn main() {
    // let test_path = "C:\\Programming\\advent-of-code-2026\\day3\\input2.txt";
    // let contents = fs::read_to_string(&test_path).expect("could not read input.txt");

    let path = "C:\\Programming\\advent-of-code-2026\\day3\\input.txt";
    let contents = fs::read_to_string(&path).expect("could not read input.txt");

    let grid: Vec<Vec<u8>> = contents
        .lines()
        .map(|l| l.trim_end().bytes().collect())
        .collect();

    println!("{}", count_squares(&grid));
}