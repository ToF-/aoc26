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


fn byte_at(seed: &[u8], pos: usize) -> u8 {
    let seed_len: usize = seed.len();
    let mut index = pos;
    while index >= seed_len {
        let mut offset = index - seed_len;
        let mut step = 1;
        while offset >= step {
            offset -= step;
            step += 1;
        };
        index = (2 * step - 2) - offset;
    };
    seed[index]
}

fn fast_password(s: &str, start: usize, length: usize) -> String {
    let seed: &[u8] = s.as_bytes();
    let mut password: Vec<u8> = Vec::new();
    let index_start = start - 1;
    let index_end = index_start + length ;
    for i in index_start..index_end {
        let b = byte_at(seed, i);
        dbg!(b);
        password.push(b);
    }
    String::from_utf8(password).unwrap()
}
fn main() {
    println!("{}", fast_password(SEED, START, LENGTH));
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
        assert_eq!(String::from("dceacbed"), fast_password("abcde", 60,8));
    }
    #[test] 
    fn finding_byte_at_position() {
        let seed: &[u8] = b"abcdeacbedc";
        assert_eq!(b'c', byte_at(seed, 10));
        assert_eq!(b'd', byte_at(seed, 9));
        assert_eq!(b'e', byte_at(seed, 8));
        assert_eq!(b'b', byte_at(seed, 7));
        assert_eq!(b'c', byte_at(seed, 6));
        assert_eq!(b'a', byte_at(seed, 5));
        assert_eq!(b'e', byte_at(seed, 4));
        assert_eq!(b'd', byte_at(seed, 3));
        assert_eq!(b'c', byte_at(seed, 2));
        assert_eq!(b'b', byte_at(seed, 1));
        assert_eq!(b'a', byte_at(seed, 0));
    }
    #[test]
    fn solving_part_1() {
        assert_eq!(String::from("rdmrwmhvrwbqhvrd"), fast_password(SEED, START, LENGTH));
    }
    #[test]
    fn solving_part_2() {
        assert_eq!(String::from("dmbqrvrdmbqhvwrd"), fast_password(SEED, START + 100000000000000, LENGTH));
    }
}
