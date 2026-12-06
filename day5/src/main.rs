use std::collections::BTreeSet;
use std::str::FromStr;

#[derive(Clone, Debug, Eq, PartialEq)]
enum Button {
    Append(usize),
    Mul(usize),
    Div(usize),
    Substitute { from: char, to: char },
    Oct,
    Bksp,
}

impl Button {
    fn handle(&self, orig_value: usize) -> usize {
        let value = match self {
            Self::Append(x) => (orig_value * 10) + x,
            Self::Mul(x) => orig_value * x,
            Self::Div(x) => orig_value / x,
            Self::Substitute { from, to } => format!("{}", orig_value)
                .replace(*from, &to.to_string())
                .parse::<usize>()
                .unwrap(),
            Self::Oct => format!("{:o}", orig_value).parse::<usize>().unwrap(),
            Self::Bksp => orig_value / 10,
        };
        if value >= 10_000 {
            return orig_value;
        }
        value
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ParseButtonError;

impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let contents = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or(ParseButtonError)?;
        match contents.chars().next().unwrap() {
            '*' => return Ok(Self::Mul(contents[1..].parse::<usize>().unwrap())),
            '/' => return Ok(Self::Div(contents[1..].parse::<usize>().unwrap())),
            _ => {}
        }
        if let Some((left, right)) = contents.split_once("->") {
            assert_eq!(left.len(), 1);
            assert_eq!(right.len(), 1);
            return Ok(Self::Substitute {
                from: left.chars().next().unwrap(),
                to: right.chars().next().unwrap(),
            });
        }
        match contents {
            "oct" => Ok(Self::Oct),
            "bksp" => Ok(Self::Bksp),
            number => Ok(Self::Append(number.parse::<usize>().unwrap())),
        }
    }
}

struct Permutations {
    option_count: usize,
    max_length: usize,
    current: Vec<usize>,
}

impl Permutations {
    fn new(option_count: usize, starting_length: usize, max_length: usize) -> Self {
        Self {
            option_count,
            max_length,
            current: vec![0; starting_length],
        }
    }
}

impl Iterator for Permutations {
    type Item = Vec<usize>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current.len() > self.max_length {
            return None;
        }
        let ret = self.current.clone();
        for i in (0..self.current.len()).rev() {
            self.current[i] = (self.current[i] + 1) % self.option_count;
            if self.current[i] != 0 {
                // didn't wrap around, so we're done
                return Some(ret);
            }
        }
        // all wrapped back around to 0, so we're done with permutations of current length
        self.current.push(0);
        Some(ret)
    }
}

fn get_line(input: impl std::io::BufRead) -> String {
    input
        .lines()
        .map_while(Result::ok)
        .find(|line| !line.is_empty())
        .unwrap()
        .to_string()
}

fn parse_buttons(line: &str) -> Vec<Button> {
    line.trim()
        .split_inclusive(']')
        .map(|expr| expr.trim())
        .map(|expr| Button::from_str(expr).unwrap())
        .collect()
}

fn try_buttons(buttons: Vec<Button>) -> usize {
    let mut value = 0;
    for button in buttons {
        value = button.handle(value);
    }
    value
}

fn try_button_permutations(
    buttons: &Vec<Button>,
    starting_length: usize,
    max_length: usize,
) -> BTreeSet<usize> {
    Permutations::new(buttons.len(), starting_length, max_length)
        .map(|perm| perm.iter().map(|i| buttons[*i].clone()).collect())
        .map(try_buttons)
        .fold(BTreeSet::new(), |mut set, val| {
            set.insert(val);
            set
        })
}

fn try_every_button_permutation(buttons: &Vec<Button>) -> BTreeSet<usize> {
    let mut prev_reached: BTreeSet<usize> = BTreeSet::new();
    let mut most_recent_new: BTreeSet<usize> = BTreeSet::new();
    prev_reached.insert(0);
    most_recent_new.insert(0);
    loop {
        if most_recent_new.is_empty() {
            return prev_reached;
        }
        let mut new_found: BTreeSet<usize> = BTreeSet::new();
        for val in most_recent_new {
            for button in buttons {
                let new_val = button.handle(val);
                if prev_reached.insert(new_val) {
                    new_found.insert(new_val);
                }
            }
        }
        most_recent_new = new_found;
    }
}

fn main() {
    let buttons = parse_buttons(&get_line(std::io::stdin().lock()));
    let sum: usize = try_button_permutations(&buttons, 0, 3).iter().sum();
    println!("sum of all reachable numbers after 3 presses: {}", sum);
    let sum: usize = try_every_button_permutation(&buttons).iter().sum();
    println!(
        "sum of all reachable numbers after any presses (ignoring values over 4 digits): {}",
        sum
    );
}

#[cfg(test)]
mod tests {
    use crate::{
        get_line, parse_buttons, try_button_permutations, try_buttons,
        try_every_button_permutation, Button, Permutations,
    };
    use std::str::FromStr;

    const EXAMPLE_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_button_from_str() {
        for (input, expected) in vec![
            ("[9]", Button::Append(9)),
            ("[*9]", Button::Mul(9)),
            ("[/2]", Button::Div(2)),
            ("[1->9]", Button::Substitute { from: '1', to: '9' }),
            ("[oct]", Button::Oct),
            ("[bksp]", Button::Bksp),
        ] {
            assert_eq!(Button::from_str(input), Ok(expected));
        }
    }

    #[test]
    fn test_button_append() {
        for (input, button, expected) in vec![(0, Button::Append(3), 3), (3, Button::Append(3), 33)]
        {
            assert_eq!(button.handle(input), expected);
        }
    }

    #[test]
    fn test_button_mul() {
        for (input, button, expected) in vec![(0, Button::Mul(11), 0), (123, Button::Mul(11), 1353)]
        {
            assert_eq!(button.handle(input), expected);
        }
    }

    #[test]
    fn test_button_div() {
        for (input, button, expected) in vec![(118, Button::Div(7), 16), (16, Button::Div(7), 2)] {
            assert_eq!(button.handle(input), expected);
        }
    }

    #[test]
    fn test_button_substitute() {
        for (input, button, expected) in vec![
            (101, Button::Substitute { from: '1', to: '8' }, 808),
            (0, Button::Substitute { from: '0', to: '8' }, 8),
        ] {
            assert_eq!(button.handle(input), expected);
        }
    }

    #[test]
    fn test_button_oct() {
        for (input, button, expected) in vec![(123, Button::Oct, 173), (173, Button::Oct, 255)] {
            assert_eq!(button.handle(input), expected);
        }
    }

    #[test]
    fn test_button_bksp() {
        for (input, button, expected) in vec![
            (26, Button::Bksp, 2),
            (2, Button::Bksp, 0),
            (0, Button::Bksp, 0),
        ] {
            assert_eq!(button.handle(input), expected);
        }
    }

    #[test]
    fn test_permutations() {
        for (options, length, expected) in vec![
            (0, 0, vec![vec![]]),
            (1, 1, vec![vec![0]]),
            (2, 1, vec![vec![0], vec![1]]),
            (2, 2, vec![vec![0, 0], vec![0, 1], vec![1, 0], vec![1, 1]]),
            (
                3,
                2,
                vec![
                    vec![0, 0],
                    vec![0, 1],
                    vec![0, 2],
                    vec![1, 0],
                    vec![1, 1],
                    vec![1, 2],
                    vec![2, 0],
                    vec![2, 1],
                    vec![2, 2],
                ],
            ),
            (
                3,
                3,
                vec![
                    vec![0, 0, 0],
                    vec![0, 0, 1],
                    vec![0, 0, 2],
                    vec![0, 1, 0],
                    vec![0, 1, 1],
                    vec![0, 1, 2],
                    vec![0, 2, 0],
                    vec![0, 2, 1],
                    vec![0, 2, 2],
                    vec![1, 0, 0],
                    vec![1, 0, 1],
                    vec![1, 0, 2],
                    vec![1, 1, 0],
                    vec![1, 1, 1],
                    vec![1, 1, 2],
                    vec![1, 2, 0],
                    vec![1, 2, 1],
                    vec![1, 2, 2],
                    vec![2, 0, 0],
                    vec![2, 0, 1],
                    vec![2, 0, 2],
                    vec![2, 1, 0],
                    vec![2, 1, 1],
                    vec![2, 1, 2],
                    vec![2, 2, 0],
                    vec![2, 2, 1],
                    vec![2, 2, 2],
                ],
            ),
        ] {
            let result = Permutations::new(options, length, length).collect::<Vec<Vec<usize>>>();
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn test_all_permutations() {
        assert_eq!(
            Permutations::new(3, 0, 3).collect::<Vec<Vec<usize>>>(),
            vec![
                vec![],
                vec![0],
                vec![1],
                vec![2],
                vec![0, 0],
                vec![0, 1],
                vec![0, 2],
                vec![1, 0],
                vec![1, 1],
                vec![1, 2],
                vec![2, 0],
                vec![2, 1],
                vec![2, 2],
                vec![0, 0, 0],
                vec![0, 0, 1],
                vec![0, 0, 2],
                vec![0, 1, 0],
                vec![0, 1, 1],
                vec![0, 1, 2],
                vec![0, 2, 0],
                vec![0, 2, 1],
                vec![0, 2, 2],
                vec![1, 0, 0],
                vec![1, 0, 1],
                vec![1, 0, 2],
                vec![1, 1, 0],
                vec![1, 1, 1],
                vec![1, 1, 2],
                vec![1, 2, 0],
                vec![1, 2, 1],
                vec![1, 2, 2],
                vec![2, 0, 0],
                vec![2, 0, 1],
                vec![2, 0, 2],
                vec![2, 1, 0],
                vec![2, 1, 1],
                vec![2, 1, 2],
                vec![2, 2, 0],
                vec![2, 2, 1],
                vec![2, 2, 2],
            ],
        );
    }

    #[test]
    fn test_get_line() {
        assert_eq!(
            get_line(std::io::BufReader::new(EXAMPLE_INPUT.as_bytes())),
            EXAMPLE_INPUT.to_string()
        );
    }

    #[test]
    fn test_parse_buttons() {
        assert_eq!(
            parse_buttons(EXAMPLE_INPUT),
            vec![
                Button::Append(9),
                Button::Mul(9),
                Button::Div(2),
                Button::Substitute { from: '1', to: '9' },
                Button::Oct,
                Button::Bksp
            ]
        );
        assert_eq!(
            parse_buttons("[9][oct][bksp]"),
            vec![Button::Append(9), Button::Oct, Button::Bksp],
        );
        for whitespace in vec!["", " ", "\n", "  ", " \n \n "] {
            assert_eq!(parse_buttons(dbg!(whitespace)), vec![],);
        }
    }

    #[test]
    fn test_try_buttons() {
        for (expected, button_str) in vec![
            (0, ""),
            (1, "[9][oct][bksp]"),
            (2, "[9][/2][/2]"),
            (4, "[9][/2]"),
            (5, "[9][oct][/2]"),
            (8, "[9][*9][bksp]"),
            (9, "[9]"),
            (11, "[9][oct]"),
            (13, "[9][oct][oct]"),
            (36, "[9][/2][*9]"),
            (40, "[9][*9][/2]"),
            (49, "[9][9][/2]"),
            (81, "[9][*9]"),
            (89, "[9][*9][1->9]"),
            (99, "[9][9]"),
            (119, "[9][oct][9]"),
            (121, "[9][*9][oct]"),
            (143, "[9][9][oct]"),
            (729, "[9][*9][*9]"),
            (819, "[9][*9][9]"),
            (891, "[9][9][*9]"),
            (999, "[9][9][9]"),
        ] {
            let buttons = parse_buttons(button_str);
            let result = try_buttons(buttons);
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn test_try_button_permutations() {
        let buttons = parse_buttons(EXAMPLE_INPUT);
        let result = try_button_permutations(&buttons, 0, 3);
        assert_eq!(
            result.iter().cloned().collect::<Vec<usize>>(),
            vec![
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ],
        );
    }

    #[test]
    fn test_try_every_button_permutation() {
        let buttons = parse_buttons(EXAMPLE_INPUT);
        let result = try_every_button_permutation(&buttons);
        assert_eq!(result.iter().sum::<usize>(), 35332647);
    }
}
