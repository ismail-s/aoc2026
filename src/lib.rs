use core::panic;
use std::collections::{HashMap, HashSet};

pub fn day1(input: &str) -> (u64, u64) {
    let inp = input.lines().map(|l|l.parse().unwrap()).collect::<Vec<u64>>();
    let mut counts = HashMap::new();
    for n in inp {
        *counts.entry(n).or_insert(0) += 1;
    }
    let mut lst = counts.iter().map(|(&n, &count)| (count, n)).collect::<Vec<(u64, u64)>>();
    lst.sort();
    let part_2 = lst[0].1*lst[1].1*lst[2].1;
    lst.reverse();
    let part_1 = lst[0].1*lst[1].1*lst[2].1;
    (part_1, part_2)
}

pub fn day2_part1(input: &str) -> usize {
    let waypoints = "roygbv";
    let mut total = 0;
    let mut pos = 0;
    for instr in input.chars() {
        let new_pos = waypoints.find(instr).unwrap();
        if new_pos > pos {
            total += new_pos - pos;
        } else if new_pos == pos {
            total += 6;
        } else {
            total += new_pos + 6 - pos;
        }
        pos = new_pos;
    }
    total
}

pub fn day2_part2(input: &str) -> usize {
    let waypoints = "rvbgyo";
    let mut lst = input.chars().collect::<Vec<_>>();
    lst.sort_by(|a, b| {
        let aa = waypoints.find(*a).unwrap();
        let bb = waypoints.find(*b).unwrap();
        aa.cmp(&bb)
    });
    day2_part1(&lst.iter().collect::<String>())
}

pub fn day3_part1(input: &str) -> u64 {
    let grid = input.lines().collect::<Vec<_>>();
    let rows = grid.len();
    let cols = grid[0].len();
    let mut num_of_squares = 0;
    for r in 0..rows {
        for c in 0..cols {
            if grid[r].chars().nth(c).unwrap() != '#' {
                continue;
            }
            // Iterate through the rest of the row. Find all #: for each, see if there's a square.
            for cc in (c+1)..cols {
                if grid[r].chars().nth(cc).unwrap() != '#' {
                    continue;
                }
                // Measure distance
                let distance = cc-c;
                let bottom_right = grid.get(r+distance).and_then(|l| l.chars().nth(cc)).unwrap_or('.');
                let bottom_left = grid.get(r+distance).and_then(|l| l.chars().nth(c)).unwrap_or('.');
                if bottom_right == '#' && bottom_left == '#' {
                    num_of_squares += 1;
                }
            }
        }
    }
    num_of_squares
}

pub fn day3_part2(input: &str) -> u64 {
    let grid = input.lines().collect::<Vec<_>>();
    let rows = grid.len();
    let cols = grid[0].len();
    let mut num_of_squares = 0;
    for r in 0..rows {
        for c in 0..cols {
            if grid[r].chars().nth(c).unwrap() != '#' {
                continue;
            }
            // Iterate through the grid to the right and inline/below the current point. Find all #: for each, see if there's a square.
            for rr in r..rows {
                for cc in (c+1)..cols {
                    if grid[rr].chars().nth(cc).unwrap() != '#' {
                        continue;
                    }
                    let distance_horizontal = cc-c;
                    let distance_vertical = rr-r;
                    // Do minuses, and if any are negative, just continue, to avoid panics
                    if distance_vertical > cc || distance_vertical > c {
                        continue;
                    }
                    let bottom_right = grid.get(rr+distance_horizontal).and_then(|l| l.chars().nth(cc-distance_vertical)).unwrap_or('.');
                    let bottom_left = grid.get(r+distance_horizontal).and_then(|l| l.chars().nth(c-distance_vertical)).unwrap_or('.');
                    if bottom_right == '#' && bottom_left == '#' {
                        num_of_squares += 1;
                    }
                }
            }
        }
    }
    num_of_squares
}

pub fn day4_part1(input: &str) -> usize {
    let barcodes = input.lines().collect::<Vec<_>>();
    barcodes.into_iter().map(|barcode| {
        for instr_len in 1..=barcode.len() {
            if instr_len == barcode.len() {
                return instr_len;
            }
            let mut this_instr_len_works = true;
            for instr_pos in 1..=instr_len {
                let mut chars = HashSet::new();
                let mut pos_to_check = instr_pos;
                while pos_to_check < (barcode.len()+1) {
                    chars.insert(barcode.chars().nth(pos_to_check-1).unwrap());
                    pos_to_check += instr_len;
                }
                if chars.len() == 1 || (chars.len() == 2 && chars.contains(&'?')) {
                    continue;
                }
                this_instr_len_works = false;
                break;
            }
            if this_instr_len_works {
                return instr_len;
            }
        }
        panic!("Impossible to reach point");
    }).sum()
}

pub fn day4_part2(input: &str) -> usize {
    let barcode = input.replace("\n", "");
    for instr_len in 1..=barcode.len() {
        if instr_len == barcode.len() {
            return instr_len;
        }
        let mut this_instr_len_works = true;
        for instr_pos in 1..=instr_len {
            let mut chars = HashSet::new();
            let mut pos_to_check = instr_pos;
            while pos_to_check < (barcode.len()+1) {
                chars.insert(barcode.chars().nth(pos_to_check-1).unwrap());
                pos_to_check += instr_len;
            }
            if chars.len() == 1 || (chars.len() == 2 && chars.contains(&'?')) {
                continue;
            }
            this_instr_len_works = false;
            break;
        }
        if this_instr_len_works {
            return instr_len;
        }
    }
    panic!("Impossible to reach point");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_1() {
        let test_input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(day1(test_input), (186276, 193050));
    }

    #[test]
    fn day_2() {
        assert_eq!(day2_part1("obbvb"), 16);
        assert_eq!(day2_part2("rybryb"), 32);
    }

    #[test]
    fn day_3() {
        let test_input1 = "#####
#####
#####
#####
#####";
        assert_eq!(day3_part1(test_input1), 30);

        let test_input2 = "#######
#######
#######
#######
#######
#######
#######";
assert_eq!(day3_part2(test_input2), 196);
    }

    #[test]
    fn day_4() {
        let test_input1 = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(day4_part1(test_input1), 16);
        let test_input2 = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(day4_part2(test_input2), 16);
    }
}
