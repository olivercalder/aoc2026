use std::collections::BTreeMap;
use std::str::FromStr;

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
struct ID(String);

#[derive(Clone, Debug, PartialEq)]
struct Coordinates {
    x: isize,
    y: isize,
}

impl Coordinates {
    fn add(&self, other: &Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn halfway(&self, other: &Self) -> Self {
        let sums = self.add(other);
        assert_eq!(sums.x & 1, 0);
        assert_eq!(sums.y & 1, 0);
        Self {
            x: sums.x >> 1,
            y: sums.y >> 1,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ParseCoordinatesError;

impl FromStr for Coordinates {
    type Err = ParseCoordinatesError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s.split_once(",").unwrap();
        Ok(Self {
            x: x.parse::<isize>().unwrap(),
            y: y.parse::<isize>().unwrap(),
        })
    }
}

#[derive(Debug, PartialEq)]
enum Location {
    At(Coordinates),
    From(ID, Coordinates),
    Between(ID, ID),
}

struct LocationLine {
    name: ID,
    location: Location,
}

#[derive(Debug, PartialEq, Eq)]
struct ParseLocationLineError;

impl FromStr for LocationLine {
    type Err = ParseLocationLineError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (name, loc) = s.split_once(" is ").unwrap();
        let name = ID(name.to_string());
        let components: Vec<&str> = loc.trim().split(" ").collect();
        let location: Location = match components.len() {
            2 => {
                assert_eq!(components[0], "at");
                Location::At(Coordinates::from_str(components[1]).unwrap())
            }
            3 => {
                assert_eq!(components[1], "from");
                Location::From(
                    ID(components[2].to_string()),
                    Coordinates::from_str(components[0]).unwrap(),
                )
            }
            4 => {
                assert_eq!(components[0], "between");
                assert_eq!(components[2], "and");
                Location::Between(ID(components[1].to_string()), ID(components[3].to_string()))
            }
            _ => return Err(ParseLocationLineError),
        };
        Ok(Self { name, location })
    }
}

#[derive(PartialEq)]
struct Tree {
    tree: BTreeMap<ID, Location>,
}

impl Tree {
    fn new(input: impl std::io::BufRead) -> Self {
        let tree = input
            .lines()
            .map_while(Result::ok)
            .filter(|line| !line.is_empty())
            .map(|line| LocationLine::from_str(line.trim()).unwrap())
            .fold(BTreeMap::new(), |mut acc, loc_line| {
                acc.insert(loc_line.name, loc_line.location);
                acc
            });
        Self { tree }
    }

    fn position_of(&self, name: &ID) -> Coordinates {
        match &self.tree[&name] {
            Location::At(coord) => coord.clone(),
            Location::From(other, offset) => self.position_of(other).add(&offset),
            Location::Between(n1, n2) => self.position_of(n1).halfway(&self.position_of(n2)),
        }
    }
}

fn main() {
    let tree = Tree::new(std::io::stdin().lock());
    let shovel = tree.position_of(&ID("SHOVEL".to_string()));
    println!("Position of SHOVEL: {},{}", shovel.x, shovel.y);
}

#[cfg(test)]
mod tests {
    use crate::{Coordinates, Location, Tree, ID};
    use std::collections::BTreeMap;

    const EXAMPLE_INPUT: &str = "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_tree_new() {
        assert_eq!(
            Tree::new(std::io::BufReader::new(EXAMPLE_INPUT.as_bytes())).tree,
            BTreeMap::from([
                (
                    ID("A".to_string()),
                    Location::At(Coordinates { x: 10606, y: 13707 })
                ),
                (
                    ID("B".to_string()),
                    Location::From(ID("A".to_string()), Coordinates { x: 17, y: -161 })
                ),
                (
                    ID("C".to_string()),
                    Location::From(ID("D".to_string()), Coordinates { x: -91, y: 60 })
                ),
                (
                    ID("E".to_string()),
                    Location::At(Coordinates { x: 10379, y: 13888 })
                ),
                (
                    ID("G".to_string()),
                    Location::From(ID("H".to_string()), Coordinates { x: 0, y: 0 })
                ),
                (
                    ID("SHOVEL".to_string()),
                    Location::Between(ID("F".to_string()), ID("C".to_string()))
                ),
                (
                    ID("F".to_string()),
                    Location::At(Coordinates { x: 9960, y: 13817 })
                ),
                (
                    ID("D".to_string()),
                    Location::Between(ID("E".to_string()), ID("B".to_string()))
                ),
            ])
        );
    }
}
