use anyhow::Result;
#[allow(unused_imports)]
use itertools::Itertools;


#[derive(Clone, Copy)]
pub enum Color {
    Red     = 0,
    Orange  = 1,
    Yellow  = 2,
    Green   = 3,
    Blue    = 4,
    Violet  = 5
}

pub const DISTANCE_BETWEEN_COLORS: [[i32; 6]; 6] = [
/*       R  O  Y  G  B  V */
/* R */ [6, 1, 2, 3, 4, 5],
/* O */ [5, 6, 1, 2, 3, 4],
/* Y */ [4, 5, 6, 1, 2, 3],
/* G */ [3, 4, 5, 6, 1, 2],
/* B */ [2, 3, 4, 5, 6, 1],
/* V */ [1, 2, 3, 4, 5, 6],
];

pub fn parse(input: &str) -> (Vec<Color>, [i32; 6]) {
    let mut local_counts = [0; 6];

    let res =
    input.chars().map(|c| match c {
        'r' => { local_counts[Color::Red as usize] += 1; Color::Red },
        'o' => { local_counts[Color::Orange as usize] += 1; Color::Orange },
        'y' => { local_counts[Color::Yellow as usize] += 1; Color::Yellow },
        'g' => { local_counts[Color::Green as usize] += 1; Color::Green },
        'b' => { local_counts[Color::Blue as usize] += 1; Color::Blue },
        'v' => { local_counts[Color::Violet as usize] += 1; Color::Violet },
        _ => panic!("Invalid color character"),
    }).collect();


    (res, local_counts)
}

pub fn part_1(input: &str) -> Result<i32> {
    let (program, _) = parse(input);

    // Always start at Red
    let mut cur_pos = Color::Red;
    let mut distance = 0;

    for next in program {
        let step = DISTANCE_BETWEEN_COLORS[cur_pos as usize][next as usize];
        distance += step;
        cur_pos = next;
    }

    Ok(distance)
}

pub fn part_2(input: &str) -> Result<i32> {
    let (_, mut counts) = parse(input);

    let mut distance = 0i32;
    let order = [Color::Red, Color::Violet, Color::Blue, Color::Green, Color::Yellow, Color::Orange];
    let mut old_color = Color::Red;

    counts[Color::Red as usize] += 1;

    for i in 0..order.len() {
        let color = order[i];

        if counts[color as usize] == 0 {
            continue;
        }

        /* Add dist from previous color */
        if i > 0 {

            // r -> v = 5
            // r -> b = 4
            // r -> g = 3
            // r -> y = 2
            // r -> o = 1

            // v -> b = 5
            // v -> g = 4
            // v -> y = 3
            // v -> o = 2

            // b -> g = 5
            // b -> y = 4
            // b -> o = 3

            // g -> y = 5
            // g -> o = 4

            // y -> o = 5

            if old_color as i32 > color as i32 {
                distance += (6 + color as i32) - old_color as i32;
            } else {
                distance += (old_color as i32) + color as i32;
            }
            old_color = color;
        }

        /* Add dist for current run of color */
        distance += 6 * (counts[color as usize] - 1);

    }

    Ok(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let inputs = vec![
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35)
        ];

        for (i, (input, expected)) in inputs.iter().enumerate() {
            println!("Testing input {}: {}", i, input);

            assert_eq!(part_1(input).unwrap(), *expected);
        }
    }

    #[test]
    fn test_part_2() {

        let inputs = vec![
            ("vrvbvg", 33), /* rvvvbg */
            ("groovyyoyo", 55), /* rvgyyyoooo */
            ("roygbvroygbvroygbv", 103)
        ];

        for (i, (input, expected)) in inputs.iter().enumerate() {
            println!("Testing input {}: {}", i, input);

            assert_eq!(part_2(input).unwrap(), *expected);
        }
    }
}
