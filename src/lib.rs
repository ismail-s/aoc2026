use std::collections::HashMap;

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
}
