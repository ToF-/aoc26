use std::fs;
const N: usize = 141;

type Coords = (i64, i64);

fn read_map(contents: &str, n: usize) -> Vec<Vec<bool>> {
    let lines: Vec<String> = contents
        .lines()
        .map(|line| line.trim().to_string())
        .collect();
    let mut map: Vec<Vec<bool>> = vec![vec![false; n]; n];
    let mut y: usize = 0;
    for line in lines {
        let mut x: usize = 0;
        for ch in line.chars() {
            map[y][x] = ch == '#';
            x += 1;
        }
        y += 1;
    }
    map
}

fn read_puzzle_input(path: &str) -> Vec<Vec<bool>> {
    let contents: String = fs::read_to_string(path).expect(&format!("can't read file {}", path));
    read_map(&contents, N)
}

fn map_at(map: &Vec<Vec<bool>>, coords: Coords, n: usize) -> bool {
    let n = n.try_into().unwrap();
    let (x, y) = coords;
    if x >= 0 && x < n && y >= 0 && y < n {
        map[x as usize][y as usize]
    } else {
        false
    }
}

fn translate(point: Coords, delta: Coords) -> Coords {
    let (x, y) = point;
    let (dx, dy) = delta;
    (x + dx, y + dy)
}

fn square_coords(coords: Coords, dx: i64, dy: i64) -> Vec<Coords> {
    let mut point = coords;
    let mut points: Vec<Coords> = Vec::new();
    for delta in [(dx, dy), (-dy, dx), (-dx, -dy), (dy, -dx)] {
        point = translate(point, delta);
        points.push(point)
    }
    points
}

fn squares(map: Vec<Vec<bool>>, n: usize) -> usize {
    let mut total = 0;
    for y in 0..n - 1 {
        for x in 0..n - 1 {
            for d in 1..(n - x) {
                if (y + d) < n && map[y][x] && map[y][x + d] && map[y + d][x] && map[y + d][x + d] {
                    total += 1
                }
            }
        }
    }
    total
}

fn rotated_squares(map: Vec<Vec<bool>>, n: usize) -> usize {
    let mut total = 0;
    // for each starting point (X0,y0) in [0..n-1][0..n-1]
    for y0 in 0..n - 1 {
        for x0 in 0..n - 1 {
            // for each ending point (x1,y1) in [y0..n][x0+1,n]
            for y1 in y0..n {
                for x1 in x0 + 1..n {
                    let dx = x1 - x0;
                    let dy = y1 - y0;
                    let square_coords = square_coords(
                        (x0.try_into().unwrap(), y0.try_into().unwrap()),
                        dx.try_into().unwrap(),
                        dy.try_into().unwrap(),
                    );
                    if square_coords.iter().all(|coords| map_at(&map, *coords, n)) {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}

fn main() {
    println!(
        "number of squares: {} ",
        squares(read_puzzle_input("testdata/input.txt"), N)
    );
    println!(
        "number of rotaded squares: {} ",
        rotated_squares(read_puzzle_input("testdata/input.txt"), N)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_some_samples() {
        assert_eq!(
            1,
            squares(
                read_map(
                    "#...#
.....
.....
.....
#...#",
                    5
                ),
                5
            )
        );
        assert_eq!(
            1,
            squares(
                read_map(
                    "#.###
.##.#
##.##
.#.#.
.##.#",
                    5
                ),
                5
            )
        );
        assert_eq!(
            30,
            squares(
                read_map(
                    "#####
#####
#####
#####
#####",
                    5
                ),
                5
            )
        );
        assert_eq!(
            1,
            rotated_squares(
                read_map(
                    "#...#
.....
.....
.....
#...#",
                    5
                ),
                5
            )
        );
        assert_eq!(
            1,
            rotated_squares(
                read_map(
                    "....#..
.......
#......
.......
......#
.......
..#....",
                    7
                ),
                7
            )
        );
        assert_eq!(
            6,
            rotated_squares(
                read_map(
                    "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
                    7
                ),
                7
            )
        );
        assert_eq!(
            196,
            rotated_squares(
                read_map(
                    "#######
#######
#######
#######
#######
#######
#######",
                    7
                ),
                7
            )
        );
    }
    #[test]
    fn test_puzzle_part_1() {
        assert_eq!(273, squares(read_puzzle_input("testdata/input.txt"), N));
    }
    #[test]
    fn test_puzzle_part_2() {
        assert_eq!(972, rotated_squares(read_puzzle_input("testdata/input.txt"), N));
    }
}
