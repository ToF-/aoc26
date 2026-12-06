use std::fs;
#[repr(usize)]
#[derive(Clone, Copy, Debug)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
    Any = 6,
}

impl PartialEq for Color {
    fn eq(&self, other: &Self) -> bool {
        let a = *self as usize;
        let b = *other as usize;
        a == 6 || b == 6 || a == b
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
            0 => Self::Red,
            1 => Self::Orange,
            2 => Self::Yellow,
            3 => Self::Green,
            4 => Self::Blue,
            5 => Self::Violet,
            _ => panic!("illegal usize for color"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct BarCode {
    colors: Vec<Color>,
}

const MAX_COLOR: usize = 6;

impl BarCode {
    fn from_string(s: &str) -> Self {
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
            let digit = dividend % MAX_COLOR;
            let color = Color::from_usize(digit);
            colors.insert(0, color);
            dividend /= MAX_COLOR;
        }
        Self { colors }
    }

    fn to_usize(&self) -> usize {
        let mut result = 0;
        for color in self.colors.iter() {
            let value = *color as usize;
            result = result * 6 + value;
        }
        result
    }

    fn next(&self) -> Self {
        let value = self.to_usize();
        Self::from_usize(value + 1)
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
        let mut result = Vec::new();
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
                result.push(candidate.clone());
            };
            candidate = candidate.next()
        }
        if result.is_empty() {
            panic!("cannot find a bar code");
        }
        result.sort_by(|a, b| a.len().cmp(&b.len()));
        result[0].clone()
    }
}
const MAX_TRIAL: usize = 10000000000;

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
        let bar_code = BarCode::from_string(&line);
        let matcher = bar_code.matcher();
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
        assert!(BarCode::from_string("ovyvo").matches(&BarCode::from_string("o??v???y")));
        assert!(!BarCode::from_string("o").matches(&BarCode::from_string("o??v???y")));
        assert!(!BarCode::from_string("bg").matches(&BarCode::from_string("??bg?v??")));
        assert!(BarCode::from_string("bvbg").matches(&BarCode::from_string("??bg?v??")));
    }
    #[test]
    fn next_bar_code() {
        assert_eq!(BarCode::from_string("rr"), BarCode::from_string("v").next());
        assert_eq!(
            BarCode::from_string("ovyo"),
            BarCode::from_string("ovyr").next()
        );
        assert_eq!(BarCode::from_string("o"), BarCode::first().next());
        assert_eq!(
            BarCode::from_string("orr"),
            BarCode::from_string("vv").next()
        );
        assert_eq!(
            BarCode::from_string("oro"),
            BarCode::from_string("orr").next()
        );
    }
    #[test]
    fn finding_matcher() {
        let result = BarCode::from_string("o??v???y").matcher();
        assert_eq!(BarCode::from_string("oryvr"), result);
        let result = BarCode::from_string("??bg?v??").matcher();
        assert_eq!(BarCode::from_string("ovbg"), result);
        let result = BarCode::from_string("??b?????").matcher();
        assert_eq!(BarCode::from_string("b"), result);
    }
}
