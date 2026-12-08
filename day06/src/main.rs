use std::mem;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::error::Error;
use std::fs;

type Id = usize;

#[derive(Debug)]
struct Grid {
    graph: Vec<Vec<Id>>,
    size: usize,
    lights: Vec<Vec<Id>>,
    center_id: Id,
}

impl Grid {
    fn from_string(contents: &str) -> Self {
        let connections: Vec<(Id, Vec<Id>)> =
            contents.lines().map(|line| parse_line(&line)).collect();
        let mut max_id: Id = 0;
        for (node,nodes) in connections.iter() {
            if *node > max_id {
                max_id = *node
            }
        }
        let mut graph: Vec<Vec<usize>> = vec![vec![]; max_id + 1];
        for (node, nodes) in connections.iter() {
            for dest in nodes {
                graph[*node as usize].push(*dest);
                graph[*dest as usize].push(*node);
            }
        }
        let mut count: usize = 0;
        for nodes in graph.iter() {
            if ! nodes.is_empty() {
                count += 1;
            }
        }
        let size: usize = count.isqrt();
        let center_id = find_center_id(&graph, max_id+1);
        let lights = find_light_ids(&graph, center_id, size, max_id+1);
        Self {
            graph: graph.clone(),
            size,
            lights: lights.clone(),
            center_id,
        }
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

fn find_center_id(graph: &Vec<Vec<Id>>, max_connections: usize) -> Id {
    let mut set: Vec<bool> = vec![false; max_connections];
    let mut queue: VecDeque<usize> = VecDeque::new();
    let mut last: Id = 0;
    for (index, nodes) in graph.iter().enumerate() {
        if nodes.len() == 2 {
            queue.push_back(index);
        }
    }
    while let Some(node) = queue.pop_front() {
        set[node] = true;
        last = node;
        for dest in graph[node].iter() {
            if !set[*dest] {
                queue.push_back(*dest);
                set[*dest] = true;
            }
        }
    }
    last
}

fn connections_except(graph: &Vec<Vec<Id>>, from: Id, except: Id) -> HashSet<Id> {
    let mut result = HashSet::from_iter(graph[from].clone());
    result.remove(&except);
    result
}
fn find_light_ids(graph: &Vec<Vec<Id>>, center_id: Id, size: usize, max_connections: usize) -> Vec<Vec<Id>> {
    let mut grid = vec![vec![0;size];size];
    let row = size / 2;
    let col = size / 2;
    grid[row][col] = center_id;
    let mut north = graph[center_id][0];
    let mut north_connections = connections_except(graph, north, center_id);
    let mut east = graph[center_id][1];
    let mut east_connections = connections_except(graph, east, center_id);
    let mut south = graph[center_id][2];
    let mut south_connections = connections_except(graph, south, center_id);
    let mut west = graph[center_id][3];
    let mut west_connections = connections_except(graph, west, center_id);
    println!("north:{} {:?}", north, north_connections);
    println!("east:{} {:?}", east, east_connections);
    println!("south:{} {:?}", south, south_connections);
    println!("west:{} {:?}", west, west_connections);
    if !north_connections.is_disjoint(&south_connections) {
        mem::swap(&mut east_connections, &mut south_connections);
        mem::swap(&mut east, &mut south);
    }
    println!("north:{} {:?}", north, north_connections);
    println!("east:{} {:?}", east, east_connections);
    println!("south:{} {:?}", south, south_connections);
    println!("west:{} {:?}", west, west_connections);
    grid[row-1][col] = north;
    grid[row][col+1] = east;
    grid[row+1][col] = south;
    grid[row][col-1] = west;
    grid.clone()
}
fn main() {
    let grid = Grid::from_string(&read_puzzle_input("testdata/sample.txt"));
    println!("{:?}", &grid);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_center_part_1() {
        let grid = Grid::from_string(&read_puzzle_input("testdata/input.txt"));
        assert_eq!(41, grid.size);
        assert_eq!(1631, grid.center_id);
    }
}
