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

    fn count_squares(&self) -> usize {
        let mut count = 0;
        for i in 0..self.height {
            for j in 0..self.width {
                if self.grid[i][j] != '#' {
                    continue;
                }
                for k in 1..=((self.height - i - 1).min(self.width - j - 1)) {
                    if self.grid[i][j + k] == '#'
                        && self.grid[i + k][j] == '#'
                        && self.grid[i + k][j + k] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
        count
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
    let count = grid.count_squares();
    println!("total squares: {}", count);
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
                Grid::new(input_to_grid(std::io::BufReader::new(input.as_bytes()))).count_squares(),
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
                Grid::new(input_to_grid(std::io::BufReader::new(input.as_bytes()))).count_squares(),
                2
            );
        }
        assert_eq!(
            Grid::new(input_to_grid(std::io::BufReader::new(
                EXAMPLE_GRID_9.as_bytes()
            )))
            .count_squares(),
            5
        );
        assert_eq!(
            Grid::new(input_to_grid(std::io::BufReader::new(
                EXAMPLE_GRID_10.as_bytes()
            )))
            .count_squares(),
            30
        );
    }
}
