fn extend(seed: &str, step: usize) -> String {
    let mut result: String = String::from(seed);
    let start = step-1;
    let end = start + step;
    let slice: String = result[start..end].chars().rev().collect();
    result.push_str(&slice);
    result
}

fn extends(seed: &str, start: usize, length: usize) -> String {
    let mut result: String = String::from(seed);
    let mut step = 1;
    while result.len() < start + length {
        result = extend(&result, step);
        step += 1;
    }
    result
}

fn password(seed: &str, start: usize, length: usize) -> String {
    let seed: String = extends(seed, start, length);
    let end: usize = start-1 + length;
    let password = &seed[start-1..end];
    password.to_string()
}

const SEED: &str = "bdmwrvhq";
const START: usize = 1514;
const LENGTH: usize = 16;

fn main() {
    println!("{}", password(SEED, START, LENGTH));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extending_seed() {
        assert_eq!(String::from("abcdea"), extend("abcde", 1));
        assert_eq!(String::from("abcdeacb"), extend("abcdea", 2));
        assert_eq!(String::from("abcdeacbedc"), extend("abcdeacb", 3));
        assert_eq!(String::from("abcdea"), extend("abcde", 1));
    }
    #[test]
    fn extending_seed_until_long_enough() {
        let expected = String::from("abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc");
        assert_eq!(expected, extends("abcde", 60,8));
    }
    #[test]
    fn password_from_extended_seed() {
        assert_eq!(String::from("dceacbed"), password("abcde", 60,8));
    }
}
