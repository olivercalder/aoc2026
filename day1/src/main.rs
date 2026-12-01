use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct ID(isize);

fn product_of_ids(ids: impl IntoIterator<Item = ID>) -> isize {
    ids.into_iter().map(|x| x.0).product()
}

fn most_common_ids(ids: impl IntoIterator<Item = ID>, n: usize) -> Vec<ID> {
    let mut counts = BTreeMap::new();
    for id in ids {
        counts.entry(id).and_modify(|x| *x += 1).or_insert(1);
    }
    let mut sorted_by_val: Vec<(isize, ID)> = counts.iter().map(|(k, v)| (*v, *k)).collect();
    sorted_by_val.sort();
    sorted_by_val
        .iter()
        .rev()
        .take(n)
        .map(|(_v, k)| *k)
        .collect()
}

fn parse_ids(r: impl std::io::BufRead) -> Vec<ID> {
    r.lines()
        .map_while(Result::ok)
        .filter(|line| !line.is_empty())
        .map(|line| ID(line.parse::<isize>().unwrap()))
        .collect()
}

fn main() {
    let ids = parse_ids(std::io::stdin().lock());
    let n = 3;
    let most_common = most_common_ids(ids, n);
    let product = product_of_ids(most_common);
    println!("product of most common {} ids: {}", n, product);
}

#[cfg(test)]
mod tests {
    use crate::{most_common_ids, parse_ids, product_of_ids, ID};

    const EXAMPLE_INPUT: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_parse_ids() {
        let input = std::io::BufReader::new(EXAMPLE_INPUT.as_bytes());
        let result = parse_ids(input);
        assert_eq!(
            result,
            vec![
                ID(57),
                ID(57),
                ID(55),
                ID(57),
                ID(76),
                ID(78),
                ID(57),
                ID(45),
                ID(43),
                ID(78),
                ID(43),
                ID(76),
                ID(43),
                ID(78),
                ID(57),
                ID(45),
                ID(57),
                ID(76),
                ID(43),
                ID(43),
                ID(76)
            ]
        )
    }

    #[test]
    fn test_most_common_ids() {
        let input = std::io::BufReader::new(EXAMPLE_INPUT.as_bytes());
        let ids = parse_ids(input);
        let n = 3;
        let result = most_common_ids(ids, n);
        assert_eq!(result, vec![ID(57), ID(43), ID(76)]);
    }

    #[test]
    fn test_product_of_ids() {
        let ids = vec![ID(76), ID(57), ID(43)];
        assert_eq!(product_of_ids(ids), 186276);
    }
}
