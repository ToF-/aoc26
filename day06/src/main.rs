use std::collections::VecDeque;
use std::error::Error;
use std::fs;

type Id = usize;

#[derive(Debug)]
struct Grid {
    graph: Vec<Vec<Id>>,
    size: usize,
    lights: Vec<Vec<Id>>,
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
        let mut lights = vec![vec![0;size];size];
        let center_id = find_center_id(&graph, count+1);
        lights[size / 2][size / 2] = center_id;
        Self {
            graph: graph.clone(),
            size,
            lights: lights.clone(),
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

fn main() {
    let grid = Grid::from_string(&read_puzzle_input("testdata/sample.txt"));
    println!("{:?}", &grid);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_center_part_1() {
        let connections = read_puzzle_input("testdata/input.txt");
        let graph = undirected_graph(connections, MAX_CONNECTIONS);
        assert_eq!(1631, find_center(graph, MAX_CONNECTIONS));
    }
}
