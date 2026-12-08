use std::cmp::min;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::error::Error;
use std::fs;
use std::mem;

type Id = usize;
type Edges = HashSet<Id>;
type Graph = HashMap<Id, Edges>;
type Board = Vec<Vec<Id>>;

#[derive(Debug)]
struct Grid {
    graph: Graph,
    lights: Board,
}

impl Grid {
    fn from_string(contents: &str) -> Self {
        let connections: Vec<(Id, Vec<Id>)> =
            contents.lines().map(|line| parse_line(&line)).collect();
        let mut max_id: Id = 0;
        for (node, nodes) in connections.iter() {
            if *node > max_id {
                max_id = *node
            }
        }
        let mut graph: Graph = HashMap::new();
        for (node, edges) in connections.iter() {
            for dest in edges {
                graph
                    .entry(*node)
                    .and_modify(|set| {
                        set.insert(*dest);
                    })
                    .or_insert({ HashSet::from([*dest]) });
                graph
                    .entry(*dest)
                    .and_modify(|set| {
                        set.insert(*node);
                    })
                    .or_insert({ HashSet::from([*node]) });
            }
        }
        let mut count: usize = 0;
        for (node, edges) in graph.iter() {
            if !edges.is_empty() {
                count += 1;
            }
        }
        let size: usize = count.isqrt();
        let lights: Vec<Vec<Id>> = vec![vec![0; size]; size];
        Self {
            graph: graph.clone(),
            lights: lights.clone(),
        }
    }

    fn place(&mut self, node: Id, row: usize, col: usize, placed: &mut HashSet<Id>) {
        self.lights[row][col] = node;
        placed.insert(node);
    }

    fn fill_board(&mut self) {
        let mut placed: HashSet<Id> = HashSet::new();
        let (corner, right_neighbor, down_neighbor) = {
            let (node, edges) = self
                .graph
                .iter()
                .find(|(node, edges)| edges.len() == 2)
                .expect("no corner found in graph");
            let mut iter = edges.iter().copied();
            (*node, iter.next().unwrap(), iter.next().unwrap())
        };
        self.place(corner, 0, 0, &mut placed);
        self.place(right_neighbor, 0, 1, &mut placed);
        self.place(down_neighbor, 1, 0, &mut placed);
        let size = self.lights.len();
        for row in (0..size - 1) {
            for col in (0..size - 1) {
                let right = self.lights[row][col + 1];
                let down = self.lights[row + 1][col];
                let (diag_node, next_on_row) = {
                    let edges_right = self.graph.get(&right).expect(&format!(
                        "can't find placed node at ({},{})",
                        row,
                        col + 1
                    ));
                    let edges_down = self.graph.get(&down).expect(&format!(
                        "can't find placed node at ({},{})",
                        row + 1,
                        col
                    ));
                    let diag = *edges_right
                        .intersection(edges_down)
                        .find(|node| !placed.contains(node))
                        .expect("no common unplaced node found");
                    let next_col: Option<usize> = if col < size - 2 {
                        edges_right
                            .iter()
                            .find(|node| !placed.contains(node) && **node != diag)
                            .copied()
                    } else {
                        None
                    };
                    (diag, next_col)
                };
                self.place(diag_node, row + 1, col + 1, &mut placed);
                if let Some(next_node) = next_on_row {
                    self.place(next_node, row, col + 2, &mut placed);
                }
            }
            if row < size - 2 {
                let down = self.lights[row + 1][0];
                let next_on_col_0 = *self.graph[&down]
                    .iter()
                    .find(|node| !placed.contains(node))
                    .unwrap_or_else(|| panic!("can't find next on col 0 in ({},{})", row + 2, 0));
                self.place(next_on_col_0, row + 2, 0, &mut placed);
            }
        }
    }

    fn size(&self) -> usize {
        self.lights.len()
    }

    fn center_id(&self) -> Id {
        self.lights[self.size() / 2][self.size() / 2]
    }

    fn find_position(&self, target: Id) -> Option<Coords> {
        let mut result = None;
        for row in 0..self.size() {
            for col in 0..self.size() {
                if self.lights[row][col] == target {
                    result = Some((row as i32, col as i32))
                }
            }
        }
        result
    }

    fn anchor(&self) -> (Coords, Coords, Coords) {
        let (x0, y0) = self.find_position(1).expect("can't find position 1");
        let (x1, y1) = self.find_position(2).expect("can't find position 2");
        let (x2, y2) = self.find_position(3).expect("can't find position 3");
        let min_x = min(min(min(10000, x0), x1), x2);
        let min_y = min(min(min(10000, y0), y1), y2);
        (
            (x0 - min_x, y0 - min_y),
            (x1 - min_x, y1 - min_y),
            (x2 - min_x, y2 - min_y),
        )
    }

    fn rotate(&mut self) {
        let rotated = (0..self.size())
            .map(|c| {
                (0..self.size())
                    .rev()
                    .map(|r| self.lights[r][c].clone())
                    .collect()
            })
            .collect();
        self.lights = rotated
    }

    fn flip(&mut self) {
        for row in 0..self.size() {
            self.lights[row].reverse()
        }
    }

    fn pretty_print(&self) {
        println!("");
        for row in 0..self.size() {
            for col in 0..self.size() {
                print!(
                    "{:4}{}",
                    self.lights[row][col],
                    match self.lights[row][col] {
                        1 => 'A',
                        2 => 'B',
                        3 => 'C',
                        _ => ' ',
                    }
                );
            }
            println!("");
        }
    }

    fn calibrate(&mut self, anchor: (Coords, Coords, Coords)) {
        println!("puzzle: {:?}", anchor);
        for _ in 0..4 {
            self.rotate();
            for _ in 0..2 {
                self.flip();
                println!("grid:   {:?}", self.anchor());
                if self.anchor() == anchor {
                    return;
                }
            }
        }
        panic!("can't calibrate grid to puzzle anchor");
    }
}
fn parse_line(line: &str) -> (usize, Vec<usize>) {
    let (head, rest) = line
        .trim()
        .split_once('-')
        .ok_or("Missing '-' separator")
        .expect("illegal data");

    let node: usize = head.trim().parse().expect("illegal data");

    let nodes: Vec<usize> = rest
        .split(',')
        .map(|s| s.trim().parse::<usize>().expect("illegal data"))
        .collect::<Vec<usize>>();

    (node, nodes)
}

fn read_puzzle_input(path: &str) -> String {
    fs::read_to_string(path).expect(&format!("can't read file {}", path))
}

// 1 : 47,30  -> 13,1
// 2 : 29,59  -> 31,2
// 3 : 56,35  ->  4,3

type Coords = (i32, i32);

fn anchor(coords_1: Coords, coords_2: Coords, coords_3: Coords) -> (Coords, Coords, Coords) {
        let (x0, y0) = coords_1;
        let (x1, y1) = coords_2;
        let (x2, y2) = coords_3;
        let min_x = min(min(min(10000, x0), x1), x2);
        let min_y = min(min(min(10000, y0), y1), y2);
        (
            (x0 - min_x, y0 - min_y),
            (x1 - min_x, y1 - min_y),
            (x2 - min_x, y2 - min_y),
        )
}
fn puzzle_anchor() -> (Coords, Coords, Coords) {
    anchor((47,30), (29,59), (56,35))
}

fn puzzle_offset(puzzle_coords: Coords, grid_coords: Coords) -> Coords {
    (puzzle_coords.0 - grid_coords.0, puzzle_coords.1 - grid_coords.1)
}

fn translate(coords: Coords, delta: Coords) -> Coords {
    (coords.0 + delta.0, coords.1 + delta.1)
}
fn sample_anchor() -> (Coords, Coords, Coords) {
    anchor((0,1),(2,0),(0,2))
}
fn main() {
    let mut grid = Grid::from_string(&read_puzzle_input("testdata/input.txt"));
    grid.fill_board();
    grid.calibrate(puzzle_anchor());
    println!("position of ID 2026: {:?}", translate(grid.find_position(2026).unwrap(), puzzle_offset((47,30), grid.find_position(1).unwrap())));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_center_part_1_sample() {
        let mut grid = Grid::from_string(&read_puzzle_input("testdata/sample.txt"));
        grid.fill_board();
        assert_eq!(3, grid.size());
        assert_eq!(6, grid.center_id());
    }
    #[test]
    fn find_center_part_1_input() {
        let mut grid = Grid::from_string(&read_puzzle_input("testdata/input.txt"));
        grid.fill_board();
        assert_eq!(41, grid.size());
        assert_eq!(1631, grid.center_id());
    }
    #[test]
    fn find_center_part_2_input() {
    let mut grid = Grid::from_string(&read_puzzle_input("testdata/input.txt"));
    grid.fill_board();
    grid.calibrate(puzzle_anchor());
    let position_2026 = grid.find_position(2026).unwrap();
    let position_1 = grid.find_position(1).unwrap();
    let offset = puzzle_offset((47, 30), position_1);
    let solution =translate(position_2026, offset);
    assert_eq!((33,50), solution);
}

}
