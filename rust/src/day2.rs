use std::collections::{HashMap, HashSet};

use crate::utils;

fn get_pattern() -> HashMap<char, i32> {
    let mut pattern = HashMap::new();
    pattern.insert('r', 0);
    pattern.insert('o', 1);
    pattern.insert('y', 2);
    pattern.insert('g', 3);
    pattern.insert('b', 4);
    pattern.insert('v', 5);
    pattern
}

fn get_dist(pattern: &HashMap<char, i32>, f: &char, t: &char) -> i32 {
    let source = pattern.get(f).unwrap();
    let dest = pattern.get(t).unwrap();
    let diff = dest - source;
    match diff {
        0 => 6,
        _ => (6 + diff) % 6,
    }
}

pub fn part1() {
    let pattern = get_pattern();

    let f = utils::fs::read_character_list("inputs/input021.txt");
    let path = f.first().unwrap();
    let mut d = 0;
    for i in 0..path.len() {
        let source = match i {
            0 => &'r',
            _ => path.get(i - 1).unwrap(),
        };
        let dest = path.get(i).unwrap();
        let mv = get_dist(&pattern, &source, &dest);
        d += mv;
    }
    println!("{}", d);
}

pub fn part2() {
    let order = "roygbv";
    let pattern = get_pattern();
    let f = utils::fs::read_character_list("inputs/input021.txt");
    let path = f.first().unwrap();
    let mut freq_map = HashMap::new();

    path.iter().for_each(|n| {
        let count = freq_map.entry(n).or_insert(0);
        *count += 1;
    });

    let mut seen = HashSet::new();
    let mut curi = 0usize;
    let mut previ = 0usize;
    let mut d = 0;
    loop {
        let cur = order.chars().nth(curi).unwrap();
        seen.insert(cur);
        let prev = order.chars().nth(previ).unwrap();
        let c = freq_map.get(&cur).unwrap_or(&0);
        if c > &0 {
            d += get_dist(&pattern, &prev, &cur) + (c - 1) * 6;
            previ = curi;
        }
        curi = (curi + 5) % 6;
        if seen.len() == 6 {
            break;
        }
    }
    println!("{}", d);
}
