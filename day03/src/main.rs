use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug, Default)]
struct Node {}

struct TreeMap {
    map_len: usize,
    hori_map: Vec<HashMap<usize, Rc<Node>>>,
    vert_map: Vec<HashMap<usize, Rc<Node>>>,
    diag_map: Vec<HashMap<usize, Rc<Node>>>,
}

impl TreeMap {
    fn new(size: usize) -> TreeMap {
        let mut hori_map = vec![];
        let mut vert_map = vec![];
        let mut diag_map = vec![];
        for _ in 0..size {
            hori_map.push(HashMap::new());
            vert_map.push(HashMap::new());
        }
        for _ in 0..size * 2 {
            diag_map.push(HashMap::new());
        }
        TreeMap {
            map_len: size,
            hori_map,
            vert_map,
            diag_map,
        }
    }

    fn insert_node(&mut self, x: usize, y: usize, node: Rc<Node>) -> usize {
        let diag = self.map_len + x - y;
        let x_map = self.hori_map.get_mut(y).unwrap();
        let y_map = self.vert_map.get_mut(x).unwrap();
        let diag_map = self.diag_map.get_mut(diag).unwrap();

        // check right bottom corner
        let x_distances = x_map
            .iter()
            .map(|(prev_x, _)| x - prev_x)
            .collect::<Vec<usize>>();
        let y_distances = y_map
            .iter()
            .map(|(prev_y, _)| y - prev_y)
            .collect::<Vec<usize>>();
        let diag_distances = diag_map
            .iter()
            .map(|(prev_diag, _)| x.min(y) - prev_diag)
            .collect::<Vec<usize>>();

        let corner_stones = x_distances
            .iter()
            .filter(|x_dst| y_distances.contains(x_dst) && diag_distances.contains(x_dst))
            .count();

        x_map.insert(x, node.clone());
        y_map.insert(y, node.clone());
        diag_map.insert(x.min(y), node.clone());
        corner_stones
    }

    fn parse_corner_stones(input: &str) -> usize {
        let size = input.lines().next().unwrap().len();
        let mut tree_map = TreeMap::new(size);
        let mut res = 0;
        input.lines().enumerate().for_each(|(y, line)| {
            line.chars().enumerate().for_each(|(x, c)| {
                if c == '#' {
                    res += tree_map.insert_node(x, y, Rc::new(Node {}));
                }
            })
        });
        res
    }
}

fn part_one(input: &str) -> u64 {
    TreeMap::parse_corner_stones(input) as u64
}

#[derive(Debug, PartialOrd, PartialEq)]
struct Corner {
    x: usize,
    y: usize,
}

impl Corner {
    fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    fn two(&self, square_size: usize, rotation: usize) -> Option<Self> {
        let square_size = square_size as i32;
        let rotation = rotation as i32;
        let x = self.x as i32 + square_size - rotation;
        let y = self.y as i32 + rotation;
        if x < 0 || y < 0 {
            None
        } else {
            Some(Self {
                x: x as usize,
                y: y as usize,
            })
        }
    }

    fn three_from_two(&self, square_size: usize, rotation: usize) -> Option<Self> {
        let square_size = square_size as i32;
        let rotation = rotation as i32;
        let x = self.x as i32 - rotation;
        let y = self.y as i32 + square_size - rotation;
        if x < 0 || y < 0 {
            None
        } else {
            Some(Self {
                x: x as usize,
                y: y as usize,
            })
        }
    }

    fn four_from_three(&self, square_size: usize, rotation: usize) -> Option<Self> {
        let square_size = square_size as i32;
        let rotation = rotation as i32;
        let x = self.x as i32 - square_size + rotation;
        let y = self.y as i32 - rotation;
        if x < 0 || y < 0 {
            None
        } else {
            Some(Self {
                x: x as usize,
                y: y as usize,
            })
        }
    }

    fn contained(&self, v: &Vec<Vec<char>>) -> bool {
        v.get(self.y)
            .map(|w| w.get(self.x).map(|c| *c == '#').unwrap_or(false))
            .unwrap_or(false)
    }
}

fn part_two(input: &str) -> u64 {
    let mut res = 0;
    let size = input.lines().next().unwrap().len();
    let v = input
        .lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();
    for square_size in 1..size {
        for x in 0..size {
            for y in 0..size {
                let corner_one = Corner::new(x, y);
                if !corner_one.contained(&v) {
                    continue;
                }
                for rotation in 0..square_size {
                    let Some(corner_two) = corner_one.two(square_size, rotation) else {
                        continue;
                    };
                    let Some(corner_three) = corner_two.three_from_two(square_size, rotation)
                    else {
                        continue;
                    };
                    let Some(corner_four) = corner_three.four_from_three(square_size, rotation)
                    else {
                        continue;
                    };
                    if !corner_two.contained(&v) {
                        continue;
                    }
                    if !corner_three.contained(&v) {
                        continue;
                    }
                    if !corner_four.contained(&v) {
                        continue;
                    }
                    if corner_two == corner_three {
                        continue;
                    }
                    res += 1;
                }
            }
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIRST_EXAMPLE: &str = "#...#
.....
.....
.....
#...#";
    const SECOND_EXAMPLE: &str = ".#..#
.....
.....
.#..#
.....";
    const THIRD_EXAMPLE: &str = ".....
.....
.##..
.##..
.....";
    const FOURTH_EXAMPLE: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const FIFTH_EXAMPLE: &str = "#..#
.##.
.##.
#..#";

    const NTH_EXAMPLE: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const FULL_EXAMPLE: &str = "#####
#####
#####
#####
#####";

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(FIRST_EXAMPLE), 1);
        assert_eq!(part_one(SECOND_EXAMPLE), 1);
        assert_eq!(part_one(THIRD_EXAMPLE), 1);
        assert_eq!(part_one(FOURTH_EXAMPLE), 1);

        assert_eq!(part_one(FIFTH_EXAMPLE), 2);
        assert_eq!(part_one(NTH_EXAMPLE), 5);
        assert_eq!(part_one(FULL_EXAMPLE), 30);
    }

    #[test]
    fn example_part_two() {
        let asd = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        // 0,1 , 2,1 1,2, 1,0
        assert_eq!(part_two(asd), 6);
    }
}

utils::aoc_main!();
