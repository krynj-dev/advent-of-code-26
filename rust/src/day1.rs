use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
};

use crate::utils;

struct IdFreq {
    id: i32,
    frequency: i32,
}

impl Ord for IdFreq {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.frequency).cmp(&(other.frequency))
    }
}

impl PartialOrd for IdFreq {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for IdFreq {
    fn eq(&self, other: &Self) -> bool {
        (self.frequency) == (other.frequency)
    }
}

impl Eq for IdFreq {}

pub fn part1() {
    println!("Day 1");
    let _nums = utils::fs::read_number_list("inputs/input011.txt");
    let mut freq_map = HashMap::new();

    _nums.iter().for_each(|n| {
        let count = freq_map.entry(n).or_insert(0);
        *count += 1;
    });

    let mut freq_heap = BinaryHeap::new();
    let mut freq_heap2 = BinaryHeap::new();
    freq_map.iter().for_each(|(k, v)| {
        freq_heap.push(IdFreq {
            id: **k,
            frequency: *v,
        });
        freq_heap2.push(IdFreq {
            id: **k,
            frequency: *v * -1,
        });
    });

    let mut i = 1i32;
    let mut j = 1i32;
    for _ in 0..3 {
        let popped = freq_heap.pop().unwrap_or(IdFreq {
            id: 1,
            frequency: 1,
        });
        let popped2 = freq_heap2.pop().unwrap_or(IdFreq {
            id: 999,
            frequency: 999,
        });
        // println!("{}, {}", popped.id, popped.frequency);
        i *= popped.id;
        j *= popped2.id;
    }
    println!("{} | {}", i, j);
}
