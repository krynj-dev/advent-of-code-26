use crate::utils::types;

pub fn readfile(path: &str) -> String {
    std::fs::read_to_string(path).expect("Failed to read")
}

pub fn read_number_list(path: &str) -> Vec<i32> {
    let file = readfile(path);
    let mut v: Vec<i32> = Vec::new();
    for s in file.lines() {
        v.push(s.parse::<i32>().unwrap());
    }
    v
}

pub fn read_character_list(path: &str) -> Vec<char> {
    let file = readfile(path);
    let mut v: Vec<char> = Vec::new();
    for s in file.lines() {
        for c in s.chars() {
            v.push(c);
        }
    }
    v
}

pub fn read_char_grid(path: &str) -> types::CharGrid {
    let file = readfile(path);
    let mut v: Vec<Vec<char>> = Vec::new();
    for s in file.lines() {
        v.push(s.chars().collect());
    }
    types::CharGrid { chars: v }
}
