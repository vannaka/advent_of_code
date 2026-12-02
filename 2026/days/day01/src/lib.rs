use std::collections::HashMap;

use anyhow::Result;
#[allow(unused_imports)]
use itertools::Itertools;

pub fn parse(input: &str) -> Vec<i32> {
    input.lines().map(|line| line.parse::<i32>().unwrap()).collect()
}

pub fn part_1(input: &str) -> Result<i32> {
    // part_1_v1(input)
    part_1_v2(input)
}

pub fn part_1_v1(input: &str) -> Result<i32> {
    let _parsed = parse(input);
    let res: i32;

    let mut counts_map: HashMap<i32, i32> = HashMap::new();

    for i in _parsed {
        *counts_map.entry(i).or_insert(0) += 1;
    }

    res = counts_map
            .into_iter()
            .sorted_by_key(|&(_, v)| std::cmp::Reverse(v) )
            .take(3)
            .map(|(value, _)| value)
            .product();

    Ok(res)
}

pub fn part_1_v2(input: &str) -> Result<i32> {
    let res: i32 = parse(input)
        .into_iter()
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, count)| std::cmp::Reverse(count))
        .take(3)
        .map(|(value, _)| value)
        .product();

    Ok(res)
}

pub fn part_1_v3(input: &str) -> Result<i32> {
    // Values are at most three digits, so the value itself is the index.
    let mut counts = [0u32; 1000];

    let mut value = 0usize;
    let mut in_number = false;
    for &b in input.as_bytes() {
        if b.is_ascii_digit() {
            value = value * 10 + (b - b'0') as usize;
            in_number = true;
        } else if in_number {
            counts[value] += 1;
            value = 0;
            in_number = false;
        }
    }
    if in_number {
        counts[value] += 1;
    }

    // (count, value) of the three most frequent values, highest first.
    let mut top = [(0u32, 0i32); 3];
    for (value, &count) in counts.iter().enumerate() {
        if count > top[2].0 {
            top[2] = (count, value as i32);
            if top[2].0 > top[1].0 {
                top.swap(1, 2);
                if top[1].0 > top[0].0 {
                    top.swap(0, 1);
                }
            }
        }
    }

    Ok(top[0].1 * top[1].1 * top[2].1)
}

pub fn part_2(input: &str) -> Result<i32> {
        let _parsed = parse(input);
    let res: i32;

    let mut counts_map: HashMap<i32, i32> = HashMap::new();

    for i in _parsed {
        if let Some(count) = counts_map.get_mut(&i) {
            *count += 1;
        } else {
            counts_map.insert(i, 1);
        }
    }

    let counts_set: Vec<(i32, i32)> =
            counts_map
                .into_iter()
                .sorted_by_key(|&(_, v)| v )
                .collect();

    // Get the first three keys and multiply them together to get the Result
    res = counts_set[0].0 *
          counts_set[1].0 *
          counts_set[2].0;

    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str =
        "57\n\
         57\n\
         55\n\
         57\n\
         76\n\
         78\n\
         57\n\
         45\n\
         43\n\
         78\n\
         43\n\
         76\n\
         43\n\
         78\n\
         57\n\
         45\n\
         57\n\
         76\n\
         43\n\
         43\n\
         76";

    static FUTS: &[(fn(&str) -> Result<i32>, &str)] = &[
        (part_1_v1, "part_1_v1"),
        (part_1_v2, "part_1_v2"),
        (part_1_v3, "part_1_v3"),
    ];

    #[test]
    fn test_part_1() {
        let input = INPUT;

        for (fut, name) in FUTS {
            println!("Testing function: {:?}", name);
            assert_eq!(fut(input).unwrap(), 186276);
        }
    }

    #[test]
    fn test_part_2() {
        let input = INPUT;
        assert_eq!(part_2(input).unwrap(), 193050);
    }
}
