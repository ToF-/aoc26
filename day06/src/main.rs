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
        println!("placing node {} at ({},{})", node, row, col);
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
        println!("-------");
        let size = self.lights.len();
        for row in (0..size - 1) {
            for col in (0..size - 1) {
                println!("row {}, col {}", row, col);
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
                    println!("------->|");
                }
            }
            if row < size - 2 {
                let down = self.lights[row + 1][0];
                let next_on_col_0 = *self.graph[&down]
                    .iter()
                    .find(|node| !placed.contains(node))
                    .unwrap_or_else(|| panic!("can't find next on col 0 in ({},{})", row + 2, 0));
                self.place(next_on_col_0, row + 2, 0, &mut placed);
                println!("|<-------");
            }
        }
    }

    fn size(&self) -> usize {
        self.lights.len()
    }

    fn center_id(&self) -> Id {
        self.lights[self.size() / 2][self.size() / 2]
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

fn main() {
    let mut grid = Grid::from_string(&read_puzzle_input("testdata/sample.txt"));
    grid.fill_board();
    println!("{:?}", &grid);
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
}
