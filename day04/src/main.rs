use std::fs;
#[repr(usize)]
#[derive(Clone, Copy, Debug)]
enum Color {
    Any = 0,
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl PartialEq for Color {
    fn eq(&self, other: &Self) -> bool {
        let a = *self as usize;
        let b = *other as usize;
        a == 0 || b == 0 || a == b
    }
}

impl Color {
    fn next(&self) -> Self {
        match self {
            Self::Red => Self::Orange,
            Self::Orange => Self::Yellow,
            Self::Yellow => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue => Self::Violet,
            Self::Violet => Self::Red,
            Self::Any => Self::Any,
        }
    }
    fn from_usize(n: usize) -> Self {
        match n {
            0 => Self::Any,
            1 => Self::Red,
            2 => Self::Orange,
            3 => Self::Yellow,
            4 => Self::Green,
            5 => Self::Blue,
            6 => Self::Violet,
            _ => panic!("illegal usize for color"),
        }
    }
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

#[derive(Debug, Clone, PartialEq)]
struct BarCode {
    colors: Vec<Color>,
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
        let mut result = String::new();
        for color in self.colors() {
            result.push(color.to_char())
        };
        result
    }

    fn first() -> Self {
        let colors: Vec<Color> = vec![Color::Red];
        Self { colors }
    }

    fn from_usize(n: usize) -> Self {
        let mut dividend = n;
        let mut colors: Vec<Color> = Vec::new();
        if dividend == 0 {
            return Self::first();
        };
        while dividend > 0 {
            let digit = dividend % 10;
            let color = Color::from_usize(digit);
            colors.insert(0, color);
            dividend /= 10;
        }
        Self { colors }
    }

    fn to_usize(&self) -> usize {
        let mut result = 0;
        for color in self.colors.iter() {
            let value = *color as usize;
            result = result * 10 + value;
        }
        result
    }

    fn next(&self) -> Self {
        Self::from_usize(next_value(self.to_usize()))
    }

    fn colors(&self) -> Vec<Color> {
        self.colors.clone()
    }

    fn matches(&self, other: &Self) -> bool {
        let self_colors = self.colors();
        let other_colors = other.colors();
        if self_colors.is_empty() {
            return other_colors.is_empty();
        }
        let self_colors = self
            .colors()
            .iter()
            .cycle()
            .take(other_colors.len())
            .copied()
            .collect::<Vec<Color>>();
        let mut result = true;
        for i in 0..other_colors.len() {
            result &= self_colors[i] == other_colors[i];
        }
        result
    }
    fn len(&self) -> usize {
        self.colors.len()
    }

    fn matcher(&self) -> Self {
        let mut candidate = Self::first();
        while candidate.len() <= self.len() {
            let colors = candidate
                .colors()
                .iter()
                .cycle()
                .take(self.len())
                .copied()
                .collect::<Vec<Color>>();
            let matcher = Self { colors };
            if matcher.matches(&self) {
                return candidate.clone()
            };
            candidate = candidate.next()
        }
        panic!("cannot find a bar code");
    }
}

fn next_value(n: usize) -> usize {
    let unit = n % 10;
    let tens = n / 10;
    if unit < MAX_COLOR {
        tens * 10 + unit + 1
    } else {
        next_value(tens) * 10 + 1
    }
}

fn read_puzzle_input(path: &str) -> Vec<String> {
    let contents: String = fs::read_to_string(path).expect(&format!("can't read file {}", path));
    contents
        .lines()
        .map(|line| line.trim().to_string())
        .collect()
}

fn solve_puzzle_part_1(lines: Vec<String>) -> usize {
    let mut total: usize = 0;
    for line in lines {
        let bar_code = BarCode::new(&line);
        let matcher = bar_code.matcher();
        println!("{} : {}", line, &matcher.pretty_print());
        total += matcher.len()
    }
    total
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
    fn simple_matchers() {
        assert!(BarCode::new("ovyvo").matches(&BarCode::new("o??v???y")));
        assert!(!BarCode::new("o").matches(&BarCode::new("o??v???y")));
        assert!(!BarCode::new("bg").matches(&BarCode::new("??bg?v??")));
        assert!(BarCode::new("bvbg").matches(&BarCode::new("??bg?v??")));
    }
    #[test]
    fn computing_next_value() {
        assert_eq!(2, next_value(1));
        assert_eq!(6, next_value(5));
        assert_eq!(11, next_value(6));
        assert_eq!(1111, next_value(666));
    }
    #[test]
    fn next_bar_code() {
        assert_eq!("o", BarCode::new("r").next().pretty_print());
        assert_eq!("rr", BarCode::new("v").next().pretty_print());
        assert_eq!("grrr", BarCode::new("yvvv").next().pretty_print());
    }
    #[test]
    fn finding_matcher() {
        assert_eq!("oryvr", BarCode::new("o??v???y").matcher().pretty_print());
        assert_eq!("rvbg", BarCode::new("??bg?v??").matcher().pretty_print());
        assert_eq!("b", BarCode::new("??b?????").matcher().pretty_print());
        assert_eq!("r", BarCode::new("???").matcher().pretty_print());
    }
    #[test]
    fn puzzle_part_1() {
        assert_eq!(8078, solve_puzzle_part_1(read_puzzle_input("testdata/input.txt")));
    }
}
