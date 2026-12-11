use crate::utils::{self, types::CharGrid};

fn count_coords(grid: &CharGrid, x: &usize, y: &usize, rotates: bool) -> u32 {
    let mut squares = 0u32;
    let tree_char = '#';
    if *grid.get(*x, *y).unwrap_or(&'.') != tree_char {
        // println!("{}, {} not #, skipping...", x, y);
        return 0u32;
    }
    if !rotates {
        for d in 1..(grid.xlen() - x).min(grid.ylen() - y) {
            if *grid.get(x + d, y + d).unwrap_or(&'.') == tree_char
                && *grid.get(*x, y + d).unwrap_or(&'.') == tree_char
                && *grid.get(x + d, *y).unwrap_or(&'.') == tree_char
            {
                // println!(
                //     "[\n({}, {}), ({}, {})\n({}, {}), ({}, {})\n]",
                //     y,
                //     x,
                //     y + d,
                //     x,
                //     y,
                //     x + d,
                //     y + d,
                //     x + d
                // );
                squares += 1;
            }
        }
    } else {
        for i in 1..(grid.xlen() - x) {
            for j in 0..(*x + 1).min(grid.ylen() - y) {
                if *grid.get(x + i, y + j).unwrap_or(&'.') == tree_char
                    && *grid.get(x + i - j, y + i + j).unwrap_or(&'.') == tree_char
                    && *grid.get(x - j, y + i).unwrap_or(&'.') == tree_char
                {
                    squares += 1;
                }
            }
        }
    }
    squares
}

fn count_squares(grid: &CharGrid, rotates: bool) -> u32 {
    let mut count = 0u32;
    for i in 0..grid.xlen() {
        for j in 0..grid.ylen() {
            count += count_coords(grid, &i, &j, rotates);
        }
    }
    count
}

pub fn part1() {
    println!("Day 3");
    let grid = utils::fs::read_char_grid("inputs/input031.txt");
    let c = count_squares(&grid, false);
    println!("{}", c);
    let c2 = count_squares(&grid, true);
    println!("{}", c2);
}
