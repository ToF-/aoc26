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
}

#[derive(Debug)]
struct BarCode {
    colors: Vec<Color>,
}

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
        };
        Self { colors }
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
        let self_colors = self.colors().iter().cycle().take(other_colors.len()).copied().collect::<Vec<Color>>();
        let mut result = true;
        for i in 0..other_colors.len() {
            result &= self_colors[i] == other_colors[i];
        };
        result
    }
}
fn main() {
    println!("Hello, world!");
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_matchers() {
        assert!(BarCode::from_string("ovyvo").matches(&BarCode::from_string("o??v???y")));
        assert!(! BarCode::from_string("o").matches(&BarCode::from_string("o??v???y")));
        assert!(! BarCode::from_string("bg").matches(&BarCode::from_string("??bg?v??")));
        assert!(BarCode::from_string("bvbg").matches(&BarCode::from_string("??bg?v??")));
    }
}
