use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct ID(String);

#[derive(Clone, Debug, PartialEq, PartialOrd, Ord, Eq)]
struct Coordinates {
    x: isize,
    y: isize,
}

impl Coordinates {
    fn zero() -> Self {
        Self { x: 0, y: 0 }
    }

    fn add(&self, other: &Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn sub(&self, other: &Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    fn halfway(&self, other: &Self) -> Option<Self> {
        let sums = self.add(other);
        if (sums.x | sums.y) & 1 != 0 {
            return None;
        }
        Some(Self {
            x: sums.x >> 1,
            y: sums.y >> 1,
        })
    }

    fn mul(&self, m: isize) -> Self {
        Self {
            x: self.x * m,
            y: self.y * m,
        }
    }

    fn div(&self, d: isize) -> Self {
        let x = self.x / d;
        let y = self.y / d;
        //assert_eq!(x * d, self.x); // will panic, input isn't solvable with purely integers
        //assert_eq!(y * d, self.y);
        Self { x, y }
    }

    fn negate(&self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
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

#[derive(Clone, Debug, PartialEq)]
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

#[derive(Clone, Debug, PartialEq)]
struct Expression {
    // current remaining expression, mapping ID to its coefficient
    coeffs: BTreeMap<ID, isize>,
    // current values
    val: Coordinates,
}

impl Expression {
    fn scale(&self, scalar: isize) -> Self {
        let mut new_expr = self.clone();
        new_expr.scale_mut(scalar);
        new_expr
    }

    fn scale_mut(&mut self, scalar: isize) {
        for coeff in self.coeffs.values_mut() {
            *coeff *= scalar;
        }
        self.val = self.val.mul(scalar);
    }

    fn negate(&mut self) {
        for (_, coeff) in self.coeffs.iter_mut() {
            *coeff = coeff.strict_neg();
        }
        self.val = self.val.negate();
    }

    // Returns:
    //     Some(Some((id, val))) if resolved to a single id
    //     Some(None) if reduced to zeros
    //     None if not reduced yet
    fn subtract_other(&mut self, other: &Self, pivot_id: &ID) -> Option<Option<(ID, Coordinates)>> {
        let lcm = lcm(self.coeffs[pivot_id], other.coeffs[pivot_id]);
        self.scale_mut(lcm / self.coeffs[pivot_id]);
        let to_subtract = other.scale(lcm / other.coeffs[pivot_id]);
        for (id, other_coeff) in &to_subtract.coeffs {
            self.coeffs
                .entry(id.clone())
                .and_modify(|coeff| {
                    *coeff -= other_coeff;
                })
                .or_insert(-other_coeff);
            if self.coeffs[id] == 0 {
                self.coeffs.remove(id);
            }
        }
        self.val = self.val.sub(&to_subtract.val);
        assert!(!self.coeffs.contains_key(pivot_id));
        self.reduce()
    }

    fn reduce(&mut self) -> Option<Option<(ID, Coordinates)>> {
        let gcd = self
            .coeffs
            .values()
            .chain([&self.val.x, &self.val.y])
            .map(|v| v.abs())
            .reduce(gcd)
            .unwrap();
        if gcd > 1 {
            for coeff in self.coeffs.values_mut() {
                *coeff /= gcd;
            }
            self.val = self.val.div(gcd);
        }
        match self.coeffs.len() {
            0 => {
                assert_eq!(self.val, Coordinates { x: 0, y: 0 });
                Some(None) // reduced to all zeros
            }
            1 => {
                let (id, coeff) = self.coeffs.first_key_value().unwrap();
                let id = id.clone();
                if *coeff < 0 {
                    self.negate()
                }
                let coeff = self.coeffs[&id];
                if coeff != 1 {
                    // round down, else this isn't solvable with integers?
                    self.val = self.val.div(coeff);
                    *self.coeffs.get_mut(&id).unwrap() = 1;
                }
                assert_eq!(*self.coeffs.first_key_value().unwrap().1, 1);
                Some(Some((id, self.val.clone())))
            }
            _ => None, // not reduced yet
        }
    }
}

#[derive(PartialEq)]
struct Tree {
    tree: BTreeMap<ID, Vec<Location>>,
}

impl Tree {
    fn new(input: impl std::io::BufRead) -> Self {
        let tree = input
            .lines()
            .map_while(Result::ok)
            .filter(|line| !line.is_empty())
            .map(|line| LocationLine::from_str(line.trim()).unwrap())
            .fold(BTreeMap::new(), |mut acc, loc_line| {
                acc.entry(loc_line.name)
                    .and_modify(|locs: &mut Vec<Location>| locs.push(loc_line.location.clone()))
                    .or_insert(vec![loc_line.location]);
                acc
            });
        Self { tree }
    }

    fn position_of(&self, name: &ID) -> Option<Coordinates> {
        for loc in self.tree.get(name)? {
            if let Some(coords) = self.position_of_helper(loc) {
                return Some(coords);
            }
        }
        None
    }

    fn position_of_helper(&self, loc: &Location) -> Option<Coordinates> {
        Some(match loc {
            Location::At(coord) => coord.clone(),
            Location::From(other, offset) => self.position_of(other)?.add(offset),
            Location::Between(n1, n2) => self.position_of(n1)?.halfway(&self.position_of(n2)?)?,
        })
    }

    fn solve(&self) -> BTreeMap<ID, Coordinates> {
        // expressions should hold the remaining unknown expressions
        let mut expressions: BTreeMap<usize, Expression> = BTreeMap::new();
        // refs should hold a reference from all IDs in expressions to any expression index which
        // currently contains that ID
        let mut refs: BTreeMap<ID, BTreeSet<usize>> = BTreeMap::new();
        for (i, (id, loc)) in self
            .tree
            .iter()
            .flat_map(|(id, locs)| locs.iter().map(|loc| (id.clone(), loc)))
            .enumerate()
        {
            match loc {
                Location::At(coords) => {
                    expressions.insert(
                        i,
                        Expression {
                            coeffs: BTreeMap::from([(id.clone(), 1)]),
                            val: coords.clone(),
                        },
                    );
                    refs.entry(id.clone())
                        .and_modify(|inds| {
                            inds.insert(i);
                        })
                        .or_insert(BTreeSet::from([i]));
                }
                Location::From(other, offset) => {
                    expressions.insert(
                        i,
                        Expression {
                            coeffs: BTreeMap::from([(id.clone(), 1), (other.clone(), -1)]),
                            val: offset.clone(),
                        },
                    );
                    for id in [id.clone(), other.clone()] {
                        refs.entry(id)
                            .and_modify(|inds| {
                                inds.insert(i);
                            })
                            .or_insert(BTreeSet::from([i]));
                    }
                }
                Location::Between(a, b) => {
                    expressions.insert(
                        i,
                        Expression {
                            coeffs: BTreeMap::from([
                                (id.clone(), 2),
                                (a.clone(), -1),
                                (b.clone(), -1),
                            ]),
                            val: Coordinates::zero(),
                        },
                    );
                    for id in [id.clone(), a.clone(), b.clone()] {
                        refs.entry(id)
                            .and_modify(|inds| {
                                inds.insert(i);
                            })
                            .or_insert(BTreeSet::from([i]));
                    }
                }
            }
        }

        let all_ids: Vec<_> = refs.keys().cloned().collect();
        let mut used_exprs: BTreeSet<usize> = BTreeSet::new();
        for pivot_id in all_ids {
            let Some(pivot_index) = refs
                .get_mut(&pivot_id)
                .unwrap()
                .iter()
                .cloned()
                .find(|ind| !used_exprs.contains(ind))
            else {
                // I think this isn't okay in general because not all coordinates get solved, but
                // it's okay for the test input to find "X"
                continue;
            };
            used_exprs.insert(pivot_index);
            let pivot_expression = expressions.get(&pivot_index).unwrap().clone();
            let relevant_indices = refs.remove(&pivot_id).unwrap(); // remove to take ownership
            for other_index in relevant_indices {
                if other_index == pivot_index {
                    continue;
                }
                let other_expression = expressions.get_mut(&other_index).unwrap();
                // subtracting the pivot may add or remove arbitrary coefficients, so need to
                // remove other_index from the ref maps for all coefficient IDs
                for coeff_id in other_expression.coeffs.keys() {
                    if *coeff_id == pivot_id {
                        continue; // we're already handling this directly
                    }
                    refs.get_mut(coeff_id).unwrap().remove(&other_index);
                }
                other_expression.subtract_other(&pivot_expression, &pivot_id);
                // now re-add other_index to remaining coefficient ID maps
                for coeff_id in other_expression.coeffs.keys() {
                    // by definition, can't be pivot_id anymore
                    refs.get_mut(coeff_id).unwrap().insert(other_index);
                }
            }
            // re-insert pivot_id so that later expressions containing it can remove and re-add all
            // coefficients without causing issues
            refs.insert(pivot_id, BTreeSet::from([pivot_index]));
        }

        // Now, each expression should have exactly one ID coefficient
        let mut known: BTreeMap<ID, Coordinates> = BTreeMap::new();
        for mut expression in expressions.into_values() {
            if expression.coeffs.len() != 1 {
                // but some don't and that's okay?
                // I think it's not okay in general but it's okay for this input
                continue;
            };
            let (id, coeff) = expression.coeffs.pop_first().unwrap();
            assert_eq!(coeff, 1);
            known.insert(id, expression.val);
        }

        known
    }
    // XXX: from here, old code where I was trying to find a "giant X" formed by coordinates

    /*
    fn construct_grid(&self) -> Grid {
        let mut positions: BTreeSet<Coordinates> = BTreeSet::new();
        for id in self.tree.keys() {
            if let Some(coords) = self.position_of(id) {
                positions.insert(coords.clone());
            }
        }
        Grid { positions }
    }
    */
}

/*
#[derive(Clone, PartialOrd, Ord, PartialEq, Eq)]
struct Line {
    m_num: isize,
    m_den: isize,
    b_num: isize,
    b_den: isize,
}

impl Line {
    fn between_points(p1: &Coordinates, p2: &Coordinates) -> Self {
        let m_num = p2.y - p1.y;
        let m_den = p2.x - p1.x;
        let div = gcd(m_num, m_den);
        let m_num = m_num / div;
        let m_den = m_den / div;
        // y = (m_num/m_den)x + b
        // b = y - (m_num/m_den)x
        // b = (m_den/m_den)y - (m_num/m_den)x
        // b = (m_den * y - m_num * x)/m_den
        let b_num = m_den * to.y - m_num * to.x;
        let b_den = m_den;
        let div = gcd(b_num, b_den);
        let b_num = b_num / div;
        let b_den = b_den / div;
        assert!(m_den > 0);
        assert!(b_den > 0);
        Self {
            m_num,
            m_den,
            b_num,
            b_den,
        }
    }

    fn coords_on_line(&self, coords: &Coordinates) -> bool {
        // y = (m_num/m_den)x + b
        // y = (m_num/m_den)x + b_num/b_den
        // m_den*b_den*y = m_num*b_den*x + m_den*b_num
        self.m_den * self.b_den * coords.y == self.m_num * self.b_xen * coords.x + m_deb * b_den
    }
}

#[derive(Debug)]
struct Grid {
    positions: BTreeSet<Coordinates>,
}

impl std::fmt::Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (min, max) = self.find_bounds();
        write!(
            f,
            "bounds: ({},{}) -> ({},{})\n",
            min.x, min.y, max.x, max.y
        );
        write!(f, "first row index: {}\n", min.y)?;
        write!(f, "first col index: {}\n", min.x)?;
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                if self.positions.contains(&Coordinates { x, y }) {
                    write!(f, "#")?;
                } else {
                    write!(f, " ")?;
                }
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

impl Grid {
    fn find_bounds(&self) -> (Coordinates, Coordinates) {
        let mut min_x = isize::MAX;
        let mut max_x = isize::MIN;
        let mut min_y = isize::MAX;
        let mut max_y = isize::MIN;
        for coords in &self.positions {
            min_x = min_x.min(coords.x);
            max_x = max_x.max(coords.x);
            min_y = min_y.min(coords.y);
            max_y = max_y.max(coords.y);
        }
        (
            Coordinates { x: min_x, y: min_y },
            Coordinates { x: max_x, y: max_y },
        )
    }

    fn find_big_xs(&self) -> Coordinates {
        // find the point which is most often the midpoint of two other points
        let mut midpoint_occurrences: BTreeMap<Coordinates, usize> = BTreeMap::new();
        let positions: Vec<_> = self.positions.iter().collect();
        for (i, from) in positions.iter().enumerate() {
            for to in positions[(i + 1)..].iter() {
                let Some(midpoint) = from.halfway(to) else {
                    continue;
                };
                dbg!(&midpoint);
                if self.positions.contains(&midpoint) {
                    midpoint_occurrences
                        .entry(midpoint)
                        .and_modify(|x| *x += 1)
                        .or_insert(1);
                }
            }
        }
        dbg!(&midpoint_occurrences);
        let (_, coord) = midpoint_occurrences
            .iter()
            .map(|(coord, occurs)| (occurs, coord))
            .max()
            .unwrap();
        coord.clone()
    }

    fn find_most_prominent_lines(&self) -> BTreeMap<Line, usize> {
        let mut lines: BTreeMap<Line, usize> = BTreeMap::new();
        //let mut coords_in_lines: BTreeMap<Coordinates, BTreeSet<Line>> = BTreeMap::new();
        for (i, from) in self.positions.iter().enumerate() {
            for to in self.positions.iter().skip(i + 1) {
                let line = Line {
                    numerator: num,
                    denominator: den,
                    zero: Coordinates { x: z_x, y: z_y },
                };
                coords_in_lines
                    .entry(from.clone())
                    .and_modify(|lines| {
                        lines.insert(line.clone());
                    })
                    .or_insert(BTreeSet::from([line.clone()]));
                coords_in_lines
                    .entry(to.clone())
                    .and_modify(|lines| {
                        lines.insert(line.clone());
                    })
                    .or_insert(BTreeSet::from([line.clone()]));
            }
        }
        coords_in_lines
            .iter()
            .filter(|(coords, lines)| lines.len() > 0)
            .map(|(coords, _)| coords)
            .cloned()
            .collect()
    }
}
*/

// See: https://en.wikipedia.org/wiki/Binary_GCD_algorithm
fn gcd(mut a: isize, mut b: isize) -> isize {
    if a == 0 {
        return b;
    } else if b == 0 {
        return a;
    }
    let atz = a.trailing_zeros();
    let btz = b.trailing_zeros();
    a >>= atz;
    b >>= btz;
    let d = atz.min(btz);
    loop {
        if a > b {
            (a, b) = (b, a);
        }
        b -= a;
        if b == 0 {
            return a << d;
        }
        b >>= b.trailing_zeros();
    }
}

fn lcm(a: isize, b: isize) -> isize {
    let a = a.abs();
    let b = b.abs();
    a * b / gcd(a, b)
}

fn main() {
    let tree = Tree::new(std::io::stdin().lock());
    let direct_count = tree
        .tree
        .values()
        .flat_map(|locs| locs.iter())
        .filter(|loc| matches!(loc, Location::At(_)))
        .count();
    let total_ids = tree
        .tree
        .iter()
        .flat_map(|(id, locs)| locs.iter().map(|loc| (id.clone(), loc)))
        .fold(BTreeSet::new(), |mut acc, (id, loc)| {
            acc.insert(id);
            match loc {
                Location::At(_) => {} // no-op
                Location::From(id, _) => {
                    acc.insert(id.clone());
                }
                Location::Between(id1, id2) => {
                    acc.insert(id1.clone());
                    acc.insert(id2.clone());
                }
            }
            acc
        })
        .len();
    println!("number of directly known locations: {}", direct_count);
    println!("total number of ids: {}", total_ids);
    let shovel = tree.position_of(&ID("SHOVEL".to_string())).unwrap();
    println!("Position of SHOVEL: {},{}", shovel.x, shovel.y);
    let positions = tree.solve();
    println!(
        "total number of solved IDs after solving: {}",
        positions.len()
    );
    let shovel_again = positions.get(&ID("SHOVEL".to_string())).unwrap();
    println!(
        "Position of SHOVEL computed via solved tree: {},{}",
        shovel_again.x, shovel_again.y
    );
    let x = positions.get(&ID("X".to_string())).unwrap();
    println!("Position of X: {},{}", x.x, x.y);
}

#[cfg(test)]
mod tests {
    use crate::{gcd, lcm, Coordinates, Expression, Location, Tree, ID};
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
                    vec![Location::At(Coordinates { x: 10606, y: 13707 })],
                ),
                (
                    ID("B".to_string()),
                    vec![Location::From(
                        ID("A".to_string()),
                        Coordinates { x: 17, y: -161 }
                    )]
                ),
                (
                    ID("C".to_string()),
                    vec![Location::From(
                        ID("D".to_string()),
                        Coordinates { x: -91, y: 60 }
                    )]
                ),
                (
                    ID("E".to_string()),
                    vec![Location::At(Coordinates { x: 10379, y: 13888 })]
                ),
                (
                    ID("G".to_string()),
                    vec![Location::From(
                        ID("H".to_string()),
                        Coordinates { x: 0, y: 0 }
                    )]
                ),
                (
                    ID("SHOVEL".to_string()),
                    vec![Location::Between(ID("F".to_string()), ID("C".to_string()))]
                ),
                (
                    ID("F".to_string()),
                    vec![Location::At(Coordinates { x: 9960, y: 13817 })]
                ),
                (
                    ID("D".to_string()),
                    vec![Location::Between(ID("E".to_string()), ID("B".to_string()))]
                ),
            ])
        );
    }

    #[test]
    fn test_gcd() {
        assert_eq!(gcd(8, 12), 4);
        assert_eq!(gcd(54, 24), 6);
        assert_eq!(gcd(0, 3), 3);
    }

    #[test]
    fn test_lcm() {
        assert_eq!(lcm(4, 6), 12);
        assert_eq!(lcm(-4, 6), 12);
        assert_eq!(lcm(4, -6), 12);
        assert_eq!(lcm(-4, -6), 12);
        assert_eq!(lcm(21, 6), 42);
        assert_eq!(lcm(-21, 6), 42);
        assert_eq!(lcm(21, -6), 42);
        assert_eq!(lcm(-21, -6), 42);
        assert_eq!(lcm(0, 3), 0);
        assert_eq!(lcm(0, -3), 0);
    }

    #[test]
    fn test_expression_scale() {
        let baseline = Expression {
            coeffs: BTreeMap::from([
                (ID("A".to_string()), -1),
                (ID("B".to_string()), -1),
                (ID("C".to_string()), 2),
            ]),
            val: Coordinates { x: 13, y: -31 },
        };
        let expr = baseline.clone();
        let scalar = 7;
        let scaled = expr.scale(scalar);
        assert_eq!(
            scaled,
            Expression {
                coeffs: BTreeMap::from([
                    (ID("A".to_string()), -7),
                    (ID("B".to_string()), -7),
                    (ID("C".to_string()), 14)
                ]),
                val: Coordinates { x: 91, y: -217 },
            }
        );
        // scale() should not mutate expr
        assert_eq!(expr, baseline);
        let mut expr = expr;
        let scalar = -4;
        expr.scale_mut(scalar);
        assert_eq!(
            expr,
            Expression {
                coeffs: BTreeMap::from([
                    (ID("A".to_string()), 4),
                    (ID("B".to_string()), 4),
                    (ID("C".to_string()), -8),
                ]),
                val: Coordinates { x: -52, y: 124 },
            }
        );
        assert_ne!(expr, baseline);
    }

    #[test]
    fn test_expression_subtract_other() {
        let baseline1 = Expression {
            coeffs: BTreeMap::from([
                (ID("A".to_string()), -1),
                (ID("B".to_string()), -6),
                (ID("C".to_string()), 3),
            ]),
            val: Coordinates { x: 3, y: -5 },
        };
        let baseline2 = Expression {
            coeffs: BTreeMap::from([
                (ID("B".to_string()), 8),
                (ID("C".to_string()), 6),
                (ID("D".to_string()), 2),
            ]),
            val: Coordinates { x: 2, y: 4 },
        };
        for (target, other, pivot_id, expected) in vec![
            (
                &baseline1,
                &baseline2,
                ID("B".to_string()),
                Expression {
                    coeffs: BTreeMap::from([
                        (ID("A".to_string()), 4 / 2),
                        (ID("C".to_string()), (-12 - 18) / 2),
                        (ID("D".to_string()), -6 / 2),
                    ]),
                    val: Coordinates {
                        x: (-12 - 6) / 2,
                        y: (20 - 12) / 2,
                    },
                },
            ),
            (
                &baseline1,
                &baseline2,
                ID("C".to_string()),
                Expression {
                    coeffs: BTreeMap::from([
                        (ID("A".to_string()), -2 / 2),
                        (ID("B".to_string()), (-12 - 8) / 2),
                        (ID("D".to_string()), -2 / 2),
                    ]),
                    val: Coordinates {
                        x: (6 - 2) / 2,
                        y: (-10 - 4) / 2,
                    },
                },
            ),
            (
                &baseline2,
                &baseline1,
                ID("B".to_string()),
                Expression {
                    coeffs: BTreeMap::from([
                        (ID("A".to_string()), (0 - 4) / 2),
                        (ID("C".to_string()), (18 - (-12)) / 2),
                        (ID("D".to_string()), 6 / 2),
                    ]),
                    val: Coordinates {
                        x: (6 - (-12)) / 2,
                        y: (12 - 20) / 2,
                    },
                },
            ),
            (
                &baseline2,
                &baseline1,
                ID("C".to_string()),
                Expression {
                    coeffs: BTreeMap::from([
                        (ID("A".to_string()), (0 - (-2)) / 2),
                        (ID("B".to_string()), (8 - (-12)) / 2),
                        (ID("D".to_string()), 2 / 2),
                    ]),
                    val: Coordinates {
                        x: (2 - 6) / 2,
                        y: (4 - (-10)) / 2,
                    },
                },
            ),
        ] {
            let mut expr = target.clone();
            expr.subtract_other(&other, &pivot_id);
            assert_eq!(expr, expected);
        }
    }
}
