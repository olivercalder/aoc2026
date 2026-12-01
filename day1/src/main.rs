use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct ID(isize);

struct IDsSortedByOccurrence(Vec<ID>);

impl IDsSortedByOccurrence {
    fn new(ids: impl IntoIterator<Item = ID>) -> Self {
        let mut counts = BTreeMap::new();
        for id in ids {
            counts.entry(id).and_modify(|x| *x += 1).or_insert(1);
        }
        let mut sorted_by_val: Vec<(isize, ID)> = counts.iter().map(|(k, v)| (*v, *k)).collect();
        sorted_by_val.sort();
        IDsSortedByOccurrence(sorted_by_val.into_iter().map(|(_v, k)| k).collect())
    }

    fn ids(&self) -> &Vec<ID> {
        &self.0
    }
}

fn product_of_ids(ids: impl IntoIterator<Item = ID>) -> isize {
    ids.into_iter().map(|x| x.0).product()
}

fn most_common_ids(sorted_ids: &IDsSortedByOccurrence, n: usize) -> Vec<ID> {
    sorted_ids.ids().iter().cloned().rev().take(n).collect()
}

fn least_common_ids(sorted_ids: &IDsSortedByOccurrence, n: usize) -> Vec<ID> {
    sorted_ids.ids().iter().cloned().take(n).collect()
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
    let sorted = IDsSortedByOccurrence::new(ids);
    let most_common = most_common_ids(&sorted, n);
    let least_common = least_common_ids(&sorted, n);
    println!(
        "product of most common {} ids: {}",
        n,
        product_of_ids(most_common)
    );
    println!(
        "product of least common {} ids: {}",
        n,
        product_of_ids(least_common)
    );
}

#[cfg(test)]
mod tests {
    use crate::{
        least_common_ids, most_common_ids, parse_ids, product_of_ids, IDsSortedByOccurrence, ID,
    };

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
        let sorted = IDsSortedByOccurrence::new(ids);
        let n = 3;
        let result = most_common_ids(&sorted, n);
        assert_eq!(result, vec![ID(57), ID(43), ID(76)]);
    }

    #[test]
    fn test_least_common_ids() {
        let input = std::io::BufReader::new(EXAMPLE_INPUT.as_bytes());
        let ids = parse_ids(input);
        let sorted = IDsSortedByOccurrence::new(ids);
        let n = 3;
        let result = least_common_ids(&sorted, n);
        assert_eq!(result, vec![ID(55), ID(45), ID(78)]);
    }

    #[test]
    fn test_product_of_ids() {
        let ids = vec![ID(76), ID(57), ID(43)];
        assert_eq!(product_of_ids(ids), 186276);
        let ids = vec![ID(45), ID(78), ID(55)];
        assert_eq!(product_of_ids(ids), 193050);
    }
}
