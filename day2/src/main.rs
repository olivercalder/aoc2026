fn input_to_program(input: impl std::io::BufRead) -> String {
    input
        .lines()
        .map_while(Result::ok)
        .filter(|line| !line.is_empty())
        .next()
        .unwrap()
        .to_string()
}

fn program_to_indices(program: &str) -> Vec<isize> {
    let cycle = "roygbv";
    program
        .chars()
        .map(|c| cycle.find(c).unwrap() as isize)
        .collect()
}

fn total_distance(indices: Vec<isize>) -> isize {
    let mut curr = 0;
    let mut total_distance = 0;
    for next in indices {
        let mut distance = next - curr;
        if distance < 1 {
            distance += 6;
        }
        total_distance += distance;
        curr = next;
    }
    total_distance
}

fn maximize_distance(indices: &Vec<isize>) -> Vec<isize> {
    // remap 0 (r) to 6 so that we can cleanly reverse-sort and get the right outcome
    let mut remapped: Vec<isize> = indices
        .iter()
        .cloned()
        .map(|x| if x == 0 { 6 } else { x })
        .collect();
    remapped.sort_by(|a, b| b.cmp(a));
    remapped
}

fn main() {
    let program = input_to_program(std::io::stdin().lock());
    let indices = program_to_indices(&program);
    let maximized_indices = maximize_distance(&indices);
    let distance = total_distance(indices);
    let maximized_distance = total_distance(maximized_indices);
    println!("total distance: {}", distance);
    println!("maximized distance: {}", maximized_distance);
}

#[cfg(test)]
mod tests {
    use crate::{input_to_program, maximize_distance, program_to_indices, total_distance};

    const EXAMPLE_INPUT_1: &str = "obbvb";
    const EXAMPLE_INPUT_2: &str = "roygbv";
    const EXAMPLE_INPUT_3: &str = "vbgyor";
    const EXAMPLE_INPUT_4: &str = "vvvvvv";

    #[test]
    fn test_input_to_program() {
        for input in vec![
            EXAMPLE_INPUT_1,
            EXAMPLE_INPUT_2,
            EXAMPLE_INPUT_3,
            EXAMPLE_INPUT_4,
        ] {
            assert_eq!(
                input_to_program(std::io::BufReader::new(input.as_bytes())),
                input.to_string()
            )
        }
    }

    #[test]
    fn test_program_to_indices() {
        assert_eq!(program_to_indices(EXAMPLE_INPUT_1), vec![1, 4, 4, 5, 4]);
        assert_eq!(program_to_indices(EXAMPLE_INPUT_2), vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(program_to_indices(EXAMPLE_INPUT_3), vec![5, 4, 3, 2, 1, 0]);
        assert_eq!(program_to_indices(EXAMPLE_INPUT_4), vec![5, 5, 5, 5, 5, 5]);
    }

    #[test]
    fn test_total_distance() {
        for (input, expected) in vec![
            (EXAMPLE_INPUT_1, 16),
            (EXAMPLE_INPUT_2, 11),
            (EXAMPLE_INPUT_3, 30),
            (EXAMPLE_INPUT_4, 35),
        ] {
            assert_eq!(total_distance(program_to_indices(input)), expected);
        }
    }

    #[test]
    fn test_maximize_distance() {
        for (input, expected) in vec![
            ("rybryb", vec![6, 6, 4, 4, 2, 2]),
            ("vrvbvg", vec![6, 5, 5, 5, 4, 3]),
        ] {
            assert_eq!(maximize_distance(&program_to_indices(input)), expected);
        }

        for (input, expected) in vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(
                total_distance(maximize_distance(&program_to_indices(input))),
                expected
            );
        }
    }
}
