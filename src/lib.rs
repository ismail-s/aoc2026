use std::{collections::HashMap, ops::Index};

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
}
