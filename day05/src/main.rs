type Value = usize;

fn change_digit_stop_at_zero(value: Value, from: Value, to: Value) -> Value {
    if value > 0 {
        let mut digit = value % 10;
        let mut rest = change_digit_stop_at_zero(value / 10, from, to);
        if digit == from {
            digit = to
        };
        rest * 10 + digit
    } else {
        value
    }
}
fn change_digit(value: Value, from: Value, to: Value) -> Value {
    let mut digit = value % 10;
    let rest = change_digit_stop_at_zero(value / 10, from, to);
    if digit == from {
        digit = to
    };
    rest * 10 + digit
}

// 123 -> 3
//  15 -> 7
//   1 -> 1
fn convert_octal(value: Value) -> Value {
    if value > 0 {
        let digit = value % 8;
        let rest = convert_octal(value / 8);
        rest * 10 + digit
    } else {
        0
    }
}

fn press(button: usize, value: Value) -> Value {
    match button {
        0 => value / 3,
        1 => value * 10 + 7,
        2 => value * 9,
        3 => change_digit(value, 0, 1),
        4 => value * 10 + 9,
        5 => value * 6,
        6 => value / 10,
        7 => change_digit(value, 1, 9),
        8 => convert_octal(value),
        _ => panic!("illegal button"),
    }
}

fn press_combo(buttons: &Vec<usize>) -> Value {
    let mut value: Value = 0;
    for button in buttons.iter() {
        value = press(*button, value)
    }
    value
}
fn label(button: usize) -> String {
    let label = match button {
        0 => "[/3]",
        1 => "[7]",
        2 => "[*9]",
        3 => "[0->1]",
        4 => "[9]",
        5 => "[*6]",
        6 => "[bksp]",
        7 => "[1->9]",
        8 => "[oct]",
        _ => panic!("illegal button"),
    };
    label.to_string()
}

fn print_combo(combo: &Vec<usize>) -> String {
    let mut result = String::new();
    for button in combo.iter() {
        result.push_str(&label(*button))
    }
    result
}
const MAX_BUTTON: usize = 9;

fn permutations() -> Vec<Vec<usize>> {
    let mut result: Vec<Vec<usize>> = Vec::new();
    for i in (0..MAX_BUTTON) {
        result.push(vec![i]);
    }
    for i in (0..MAX_BUTTON) {
        for j in (0..MAX_BUTTON) {
            result.push(vec![i, j]);
        }
    }
    for i in (0..MAX_BUTTON) {
        for j in (0..MAX_BUTTON) {
            for k in (0..MAX_BUTTON) {
                result.push(vec![i, j, k]);
            }
        }
    }
    result
}

fn obtainable(number: usize) -> Option<Vec<usize>> {
    let permutations = permutations();
    for combo in permutations.iter() {
        if press_combo(combo) == number {
            return Some(combo.clone());
        }
    }
    None
}

fn sum_obtainable_numbers(limit: Value) -> Value {
    let mut sum = 0;
    for number in (1..=limit) {
        if let Some(combo) = obtainable(number) {
            println!("{}", print_combo(&combo));
            sum += number
        };
    }
    sum
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_digit() {
        assert_eq!(7, change_digit(0, 0, 7));
        assert_eq!(38198, change_digit(34194, 4, 8));
    }

    #[test]
    fn converting_to_octal() {
        assert_eq!(173, convert_octal(123));
        assert_eq!(255, convert_octal(173));
    }

    #[test]
    fn pressing_button() {
        assert_eq!(111, press(0, 333));
        assert_eq!(1117, press(1, 111));
        assert_eq!(999, press(2, 111));
        assert_eq!(4817, press(3, 4807));
        assert_eq!(48079, press(4, 4807));
        assert_eq!(666, press(5, 111));
        assert_eq!(480, press(6, 4807));
        assert_eq!(4897, press(7, 4817));
        assert_eq!(100, press(8, 64));
    }
    #[test]
    fn computing_permutations() {
        assert_eq!(9 + 9 * 9 + 9 * 9 * 9, permutations().len());
    }
    #[test]
    fn finding_a_combo_for_some_numbers() {
        assert!(obtainable(179).is_some());
        assert!(obtainable(1).is_some());
        assert!(obtainable(100).is_none());
    }
    #[test]
    fn solving_part_1_puzzle() {
        assert_eq!(23444, sum_obtainable_numbers(999))
    }
    #[test]
    fn solving_part_2_puzzle() {
        assert_eq!(23444, sum_obtainable_numbers(9999))
    }
}
