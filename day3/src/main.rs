struct Grid {
    grid: Vec<Vec<char>>,
    width: usize,
    height: usize,
}

impl Grid {
    fn new(grid: Vec<Vec<char>>) -> Self {
        let width = grid[0].len();
        let height = grid.len();
        Self {
            grid,
            width,
            height,
        }
    }

    fn count_squares(&self) -> (usize, usize) {
        let mut count = 0;
        let mut rotated_count = 0;
        for i in 0..self.height {
            for j in 0..self.width {
                if self.grid[i][j] != '#' {
                    continue;
                }
                // normal squares
                for k in 1..=((self.height - i - 1).min(self.width - j - 1)) {
                    if self.grid[i][j + k] == '#'
                        && self.grid[i + k][j] == '#'
                        && self.grid[i + k][j + k] == '#'
                    {
                        count += 1;
                    }
                }
                // Squares in any rotation, starting at the topmost corner (top left if not
                // rotated).
                // Total "taxicab" distance d to next point is based on i, and the pivot must occur
                // within 1..=((width-j-1).min(d)). pivot at 0 would mean begin by going straight
                // down, which would mean the final corner is to the left in the same row as the
                // starting corner, and that square has already been counted.
                // ....#.. ....#..
                // .#....# .#....#
                // ...#... ...#...
                // #....#. #....#.
                // ..#.... ..#....
                // ....#.. ....#..
                //
                // ..#.... ..#....
                // ....#.. .*..%..
                // .#....# .#....*
                // ...#... .&%#..%
                // #....#. #....#&
                // ..#.... ..#.%..
                // ....#.. ...&#..
                //
                // Given:
                // d = p + q, where (p, q) is (vert, horiz) distance to second point
                //
                // Requirements:
                //
                // p < d to avoid going straight down from first point, which would mean last point
                // would be to the left in the same row as the starting point, and that square has
                // already been counted.
                //
                // p <= j, otherwise, the final corner is off the left hand side of the grid
                //
                // i + p + q < height
                // i + d < height
                // d < height - i
                //
                // j + q < width
                // q < width - j
                // d - p < width - j
                // p > d + j - width
                // p >= d + j + 1 - width
                for d in 1..(self.height - i) {
                    for p in ((d + j + 1).saturating_sub(self.width))..=(j.min(d - 1)) {
                        let q = d - p;
                        if self.grid[i + p][j + q] == '#'
                            && self.grid[i + p + q][j + q - p] == '#'
                            && self.grid[i + q][j - p] == '#'
                        {
                            rotated_count += 1;
                        }
                    }
                }
            }
        }
        (count, rotated_count)
    }
}

fn input_to_grid(input: impl std::io::BufRead) -> Vec<Vec<char>> {
    input
        .lines()
        .map_while(Result::ok)
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect()
}

fn main() {
    let lines = input_to_grid(std::io::stdin().lock());
    let grid = Grid::new(lines);
    let counts = grid.count_squares();
    println!("total squares: {}", counts.0);
    println!("total rotated squares: {}", counts.1);
}

#[cfg(test)]
mod tests {
    use crate::{input_to_grid, Grid};

    // Each has one square
    const EXAMPLE_GRID_1: &str = "
#...#
.....
.....
.....
#...#";
    const EXAMPLE_GRID_2: &str = "
.#..#
.....
.....
.#..#
.....";
    const EXAMPLE_GRID_3: &str = "
.....
.....
.##..
.##..
.....";
    const EXAMPLE_GRID_4: &str = "
#.###
.##.#
##.##
.#.#.
.##.#";

    // Each has two squares
    const EXAMPLE_GRID_5: &str = "
#..#
.##.
.##.
#..#";
    const EXAMPLE_GRID_6: &str = "
#...#
.....
..#.#
.....
#.#.#";
    const EXAMPLE_GRID_7: &str = "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    const EXAMPLE_GRID_8: &str = "
.##..
.##.#
.....
#.##.
..##.";

    // Has five squares
    const EXAMPLE_GRID_9: &str = "
#.#.#
.....
#.#.#
.....
#.#.#";

    // Has 30 squares
    const EXAMPLE_GRID_10: &str = "
#####
#####
#####
#####
#####";

    // Each has 1 rotated square
    const EXAMPLE_GRID_11: &str = EXAMPLE_GRID_1;
    const EXAMPLE_GRID_12: &str = "
.#...
....#
.....
#....
...#.";
    const EXAMPLE_GRID_13: &str = "
..#..
.....
#...#
.....
..#..";
    const EXAMPLE_GRID_14: &str = "
....#..
.......
#......
.......
......#
.......
..#....";

    // Each has 6 rotated squares
    const EXAMPLE_GRID_15: &str = "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    const EXAMPLE_GRID_16: &str = "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    // Has 5 rotated squares
    const EXAMPLE_GRID_17: &str = "
#.###
.##.#
##.##
.#.#.
.##.#";

    // Has 196 rotated squares
    const EXAMPLE_GRID_18: &str = "
#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn test_input_to_grid() {
        assert_eq!(
            input_to_grid(std::io::BufReader::new(EXAMPLE_GRID_1.as_bytes())),
            vec![
                vec!['#', '.', '.', '.', '#'],
                vec!['.', '.', '.', '.', '.'],
                vec!['.', '.', '.', '.', '.'],
                vec!['.', '.', '.', '.', '.'],
                vec!['#', '.', '.', '.', '#'],
            ]
        );
        assert_eq!(
            input_to_grid(std::io::BufReader::new(EXAMPLE_GRID_7.as_bytes())),
            vec![
                vec!['#', '.', '.', '.', '#', '.', '.'],
                vec!['.', '.', '.', '.', '.', '.', '.'],
                vec!['.', '.', '#', '.', '.', '.', '#'],
                vec!['.', '.', '.', '.', '.', '.', '.'],
                vec!['#', '.', '.', '.', '#', '.', '.'],
                vec!['.', '.', '.', '.', '.', '.', '.'],
                vec!['.', '.', '#', '.', '.', '.', '#'],
            ]
        );
    }

    #[test]
    fn test_count_squares() {
        for input in vec![
            EXAMPLE_GRID_1,
            EXAMPLE_GRID_2,
            EXAMPLE_GRID_3,
            EXAMPLE_GRID_4,
        ] {
            assert_eq!(
                Grid::new(input_to_grid(std::io::BufReader::new(input.as_bytes())))
                    .count_squares()
                    .0,
                1
            );
        }
        for input in vec![
            EXAMPLE_GRID_5,
            EXAMPLE_GRID_6,
            EXAMPLE_GRID_7,
            EXAMPLE_GRID_8,
        ] {
            assert_eq!(
                Grid::new(input_to_grid(std::io::BufReader::new(input.as_bytes())))
                    .count_squares()
                    .0,
                2
            );
        }
        assert_eq!(
            Grid::new(input_to_grid(std::io::BufReader::new(
                EXAMPLE_GRID_9.as_bytes()
            )))
            .count_squares()
            .0,
            5
        );
        assert_eq!(
            Grid::new(input_to_grid(std::io::BufReader::new(
                EXAMPLE_GRID_10.as_bytes()
            )))
            .count_squares()
            .0,
            30
        );
    }

    #[test]
    fn test_count_rotated_squares() {
        for input in vec![
            EXAMPLE_GRID_11,
            EXAMPLE_GRID_12,
            EXAMPLE_GRID_13,
            EXAMPLE_GRID_14,
        ] {
            assert_eq!(
                Grid::new(input_to_grid(std::io::BufReader::new(input.as_bytes())))
                    .count_squares()
                    .1,
                1
            );
        }
        for input in vec![EXAMPLE_GRID_15, EXAMPLE_GRID_16] {
            assert_eq!(
                Grid::new(input_to_grid(std::io::BufReader::new(input.as_bytes())))
                    .count_squares()
                    .1,
                6
            );
        }
        assert_eq!(
            Grid::new(input_to_grid(std::io::BufReader::new(
                EXAMPLE_GRID_17.as_bytes()
            )))
            .count_squares()
            .1,
            5
        );
        assert_eq!(
            Grid::new(input_to_grid(std::io::BufReader::new(
                EXAMPLE_GRID_18.as_bytes()
            )))
            .count_squares()
            .1,
            196
        );
    }
}
