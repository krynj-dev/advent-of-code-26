use crate::utils::{self};

fn check_instructions(line: &Vec<char>, start_at: usize, instruction: &mut Vec<char>) -> bool {
    let mut i = start_at;
    while i < line.len() {
        for j in 0..instruction.len() {
            let c = line.get(i + j).unwrap_or(&'?');
            if *c != '?' {
                let g = instruction.get(j).unwrap();
                if *g == '?' {
                    instruction[j] = *c;
                } else if *g != *c {
                    return false;
                }
            }
        }
        i += instruction.len();
    }
    true
}

fn lowest_instructions(line: &mut Vec<char>) -> usize {
    let mut l = 1;
    let mut ins: Vec<char> = line[..l].to_vec();
    let mut valid = check_instructions(line, l, &mut ins);
    while !valid && ins.len() < line.len() {
        l += 1;
        ins = line[..l].to_vec();
        valid = check_instructions(line, l, &mut ins);
    }
    return ins.len();
}

pub fn part1() {
    println!("Day 4");
    let mut barcodes = utils::fs::read_character_list("inputs/input041.txt");
    let mut c = 0usize;
    for line in barcodes.iter_mut() {
        let si = lowest_instructions(line.as_mut());
        c += si;
    }
    println!("{}", c);
}
pub fn part2() {
    let barcodes = utils::fs::read_character_list("inputs/input041.txt");
    let mut combined_barcode = barcodes.iter().flatten().map(|c| *c).collect::<Vec<char>>();
    let mut c = 0usize;
    let si = lowest_instructions(combined_barcode.as_mut());
    c += si;
    println!("{}", c);
}
