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

pub fn parse(input: &str) -> Vec<Color> {
    input.chars().map(|c| match c {
        'r' => Color::Red,
        'o' => Color::Orange,
        'y' => Color::Yellow,
        'g' => Color::Green,
        'b' => Color::Blue,
        'v' => Color::Violet,
        _ => panic!("Invalid color character"),
    }).collect()
}

pub fn part_1(input: &str) -> Result<i32> {
    let program = parse(input);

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
    let _parsed = parse(input);
    // TODO: Solve Part 2
    Ok(input.len() as i32)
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
        let input = "test input";
        assert_eq!(part_2(input).unwrap(), 11);
    }
}
