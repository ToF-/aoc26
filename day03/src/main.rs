use std::fs;
const N: usize = 141;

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

// p = x0,y0, q = x1,y1 = x0+dx,y0+dy, r = x2,y2 = x1-dx,y1+dy,  s = x3,y3 = x2-dy,y2-dy,
// p = x4,y4 = x3+dx, y3+dy
// A = x0,y0  B = x0+dx,y0+dy  C = x1-dy,y1+dx  D = x2-dx,y2-dy  A = x3+dy,y3-dx
// A = 2,5, dx=5,dy=4  B = 2+5,5+4  C = 7-4,9+5  D = 3-5,14-4  A = -2+4,10-5
// 0------------- - - - - - - + - - - - - - - - - -----------
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . A . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . B . . ...........
// .............. . . . . D . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . C . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
// .............. . . . . . . | . . . . . . . . . ...........
//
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
fn main() {
    println!("number of squares: {} ", squares(read_puzzle_input("testdata/input.txt"), N));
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
    }
}
