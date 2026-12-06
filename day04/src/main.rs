use std::fs;
#[repr(usize)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Color {
    Any = 0,
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl Color {
    fn to_char(&self) -> char {
        match self {
            Self::Red => 'r',
            Self::Orange => 'o',
            Self::Yellow => 'y',
            Self::Green => 'g',
            Self::Blue => 'b',
            Self::Violet => 'v',
            Self::Any => '?',
        }
    }
}

type Sequence = Vec<Color>;

#[derive(Debug, Clone, PartialEq)]
struct BarCode {
    colors: Sequence,
}

const MAX_COLOR: usize = 6;

impl BarCode {
    fn new(s: &str) -> Self {
        let mut colors = Vec::new();
        for ch in s.chars() {
            let color = match ch {
                'r' => Color::Red,
                'o' => Color::Orange,
                'y' => Color::Yellow,
                'g' => Color::Green,
                'b' => Color::Blue,
                'v' => Color::Violet,
                '?' => Color::Any,
                _ => panic!("illegal entry"),
            };
            colors.push(color)
        }
        Self { colors }
    }

    fn pretty_print(&self) -> String {
        pretty_print(&self.colors)
    }

    fn find_sequence(&self, len: usize) -> Option<Sequence> {
        if len > self.colors.len() {
            return None;
        };
        let mut sequence = new_sequence(len);
        let mut b = 0;
        let mut s = 0;
        while b < self.colors.len() {
            if self.colors[b] == Color::Any {
            } else {
                if sequence[s] == Color::Any {
                    sequence[s] = self.colors[b]
                } else if self.colors[b] != sequence[s] {
                    return None;
                }
            };
            b += 1;
            s += 1;
            if s >= len {
                s = 0;
            }
        }
        for s in 0..sequence.len() {
            if sequence[s] == Color::Any {
                sequence[s] = Color::Red
            };
        }
        Some(sequence.clone())
    }

    fn find_instructions(&self) -> Option<Vec<Color>> {
        for len in 0..self.colors.len() {
            if let Some(correct) = self.find_sequence(len + 1) {
                return Some(correct.clone());
            }
        }
        None
    }
}

fn pretty_print(sequence: &Sequence) -> String {
    let mut result = String::new();
    for color in sequence.iter() {
        result.push(color.to_char())
    }
    result
}
fn read_puzzle_input(path: &str) -> Vec<String> {
    let contents: String = fs::read_to_string(path).expect(&format!("can't read file {}", path));
    contents
        .lines()
        .map(|line| line.trim().to_string())
        .collect()
}

fn new_sequence(len: usize) -> Sequence {
    vec![Color::Any; len]
}

fn solve_puzzle_part_1(lines: Vec<String>) -> usize {
    let mut total = 0;
    for line in lines {
        let bar_code = BarCode::new(&line);
        if let Some(instructions) = bar_code.find_instructions() {
            total += instructions.len()
        };
    }
    total
}

fn solve_puzzle_part_2(lines: Vec<String>) -> usize {
    let bar_code = BarCode::new(&lines.concat());
    if let Some(instructions) = bar_code.find_instructions() {
        return instructions.len()
    };
    0
}

fn main() {
    let lines = read_puzzle_input("testdata/input.txt");
    println!(
        "total  number of required instructions is {}",
        solve_puzzle_part_1(lines)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printing_a_newly_created_barcode() {
        assert_eq!("rgoy?vv?b", BarCode::new("rgoy?vv?b").pretty_print());
    }

    #[test]
    fn finding_a_simple_sequence() {
        assert_eq!(
            Some("r".to_string()),
            BarCode::new("?")
                .find_instructions()
                .map(|seq| pretty_print(&seq))
        );
        assert_eq!(
            Some("r".to_string()),
            BarCode::new("r")
                .find_instructions()
                .map(|seq| pretty_print(&seq))
        );
        assert_eq!(
            Some("g".to_string()),
            BarCode::new("g")
                .find_instructions()
                .map(|seq| pretty_print(&seq))
        );
        assert_eq!(
            Some("r".to_string()),
            BarCode::new("??")
                .find_instructions()
                .map(|seq| pretty_print(&seq))
        );
        assert_eq!(
            Some("b".to_string()),
            BarCode::new("b?")
                .find_instructions()
                .map(|seq| pretty_print(&seq))
        );
        assert_eq!(
            Some("y".to_string()),
            BarCode::new("?y")
                .find_instructions()
                .map(|seq| pretty_print(&seq))
        );
        assert_eq!(
            Some("ro".to_string()),
            BarCode::new("ro")
                .find_instructions()
                .map(|seq| pretty_print(&seq))
        );
        assert_eq!(
            Some("ob".to_string()),
            BarCode::new("ob?")
                .find_instructions()
                .map(|seq| pretty_print(&seq))
        );
        assert_eq!(
            Some("bo".to_string()),
            BarCode::new("?ob")
                .find_instructions()
                .map(|seq| pretty_print(&seq))
        );
        assert_eq!(
            Some("oryvr".to_string()),
            BarCode::new("o??v???y")
                .find_instructions()
                .map(|seq| pretty_print(&seq))
        );
        assert_eq!(
            Some("rvbg".to_string()),
            BarCode::new("??bg?v??")
                .find_instructions()
                .map(|seq| pretty_print(&seq))
        );
    }
    #[test]
    fn finding_solution_to_part_1() {
        assert_eq!(
            8078,
            solve_puzzle_part_1(read_puzzle_input("testdata/input.txt"))
        );
    }
    #[test]
    fn finding_solution_to_part_2() {
        assert_eq!(
            1857,
            solve_puzzle_part_2(read_puzzle_input("testdata/input.txt"))
        );
    }
}
