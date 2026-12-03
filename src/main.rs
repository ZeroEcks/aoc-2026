use std::{
    cmp::Ordering,
    fs::File,
    io::{BufRead, BufReader},
};

use itertools::Itertools;

fn descending(a: &usize, b: &usize) -> Ordering {
    Ord::cmp(a, b)
}

fn ascending(a: &usize, b: &usize) -> Ordering {
    descending(a, b).reverse()
}

fn product_of_top_three_ids<T: FnMut(&usize, &usize) -> Ordering>(
    ids: Vec<i32>,
    mut sortfn: T,
) -> i32 {
    ids.into_iter()
        .sorted()
        .chunk_by(|&value| value)
        .into_iter()
        .map(|(key, group)| (key, group.collect::<Vec<_>>().len()))
        .sorted_by(|(_, a), (_, b)| sortfn(a, b))
        .map(|(key, _)| key)
        .take(3)
        .product()
}

fn read_input(id: i32) -> BufReader<File> {
    BufReader::new(File::open(format!("inputs/{}", id)).expect("error reading input"))
}

fn read_input_to_string(id: i32) -> String {
    std::fs::read_to_string(format!("inputs/{}", id)).expect("Cant read input")
}

fn create_map(size: usize) -> String {
    "oygbvr".repeat(size).into()
}

fn robot_steps(instructions: String) -> usize {
    let mut map = create_map(1000);
    let mut counter = 0;
    for instruction in instructions.chars() {
        let next_beacon = map.find(instruction).expect("Ran out of map!") + 1;
        counter = counter + next_beacon;
        map = map.split_at(next_beacon).1.into();
    }
    return counter;
}

fn rearranage_robot_steps(instructions: String) -> usize {
    let mut final_instructions: String = "".into();
    let mut remaining_instructions: String = instructions.clone();
    for (_index, _instruction) in instructions.chars().enumerate() {
        let mut highest_score = 0;
        let mut worst_instruction = ' ';

        for potential_instruction in remaining_instructions.chars().unique() {
            let score = robot_steps(format!(
                "{}{}",
                final_instructions,
                potential_instruction.to_string(),
            ));
            if score > highest_score {
                worst_instruction = potential_instruction;
                highest_score = score;
            }
        }
        final_instructions.push(worst_instruction);
        remaining_instructions = remaining_instructions.replacen(worst_instruction, "", 1);
    }
    return robot_steps(final_instructions);
}

fn main() {
    let input: Vec<i32> = read_input(1)
        .lines()
        .map(|value| {
            value
                .expect("couldnt read line")
                .parse()
                .expect("couldnt read line as number")
        })
        .collect();

    println!(
        "answer 1:\n{:?}\n",
        product_of_top_three_ids(input.clone(), descending)
    );

    println!(
        "answer 2:\n{:?}\n",
        product_of_top_three_ids(input.clone(), ascending)
    );

    println!(
        "answer 3:\n{:?}\n",
        robot_steps(
            read_input(2)
                .lines()
                .take(1)
                .collect::<Vec<_>>()
                .first()
                .unwrap()
                .as_ref()
                .unwrap()
                .clone()
        )
    );

    println!(
        "answer 4:\n{:?}\n",
        rearranage_robot_steps(
            read_input(2)
                .lines()
                .take(1)
                .collect::<Vec<_>>()
                .first()
                .unwrap()
                .as_ref()
                .unwrap()
                .clone()
        )
    );

    println!("answer 5:\n{:?}\n", count_squares(read_input_to_string(3)));

    println!(
        "answer 6:\n{:?}\n",
        count_rotated_squares(read_input_to_string(3))
    );
}

fn how_many_squares_is_this(y: usize, x: usize, map: Vec<Vec<char>>) -> usize {
    let mut count = 0;
    let squares_to_check = how_many_to_check_on_the_right(
        x,
        map.get(y)
            .expect("is this a square called with wrong y value")
            .into_iter()
            .collect(),
    );
    for width in squares_to_check {
        let is_there_a_bottom_right = map
            .get(y + width)
            .and_then(|line| line.get(x + width))
            .is_some_and(|letter| letter == &'#');
        let is_there_a_bottom_left = map
            .get(y + width)
            .and_then(|line| line.get(x))
            .is_some_and(|letter| letter == &'#');
        if is_there_a_bottom_left && is_there_a_bottom_right {
            count = count + 1;
        }
    }
    return count;
}

fn how_many_to_check_on_the_right(start_idx: usize, line: String) -> Vec<usize> {
    let remaining_line = line.split_at(start_idx + 1).1;
    let mut potential_sizes = vec![];
    for (potential_size, letter) in remaining_line.chars().enumerate() {
        if letter == '#' {
            potential_sizes.push(potential_size + 1);
        }
    }
    return potential_sizes;
}

fn how_many_squares_is_this_rot(y: usize, x: usize, map: Vec<Vec<char>>) -> usize {
    let mut count = 0;
    let squares_to_check = how_many_to_check(y, x, map.clone());
    for ((last_y, last_x), (steps_down, steps_right)) in squares_to_check {
        if last_x < steps_down {
            continue;
        }
        let is_there_a_bottom_right = map
            .get(last_y + steps_right)
            .and_then(|line| line.get(last_x - steps_down))
            .is_some_and(|letter| letter == &'#');

        let another_last_y = last_y + steps_right;
        let another_last_x = last_x - steps_down;

        if another_last_y < steps_down {
            continue;
        }

        if another_last_x < steps_right {
            continue;
        }

        if (is_there_a_bottom_right) {
            let is_there_a_bottom_left = map
                .get(another_last_y - steps_down)
                .and_then(|line| line.get(another_last_x - steps_right))
                .is_some_and(|letter| letter == &'#');

            println!(
                "candidate: {:?}, found {} at {}, {}",
                ((another_last_x, another_last_y), (steps_down, steps_right)),
                is_there_a_bottom_left,
                another_last_y - steps_down,
                another_last_x - steps_right,
            );
            if is_there_a_bottom_left && is_there_a_bottom_right {
                count = count + 1;
            }
        }
    }
    return count;
}

fn how_many_to_check(
    y: usize,
    x: usize,
    map: Vec<Vec<char>>,
) -> Vec<((usize, usize), (usize, usize))> {
    let mut candidates = vec![];
    for (index, line) in map.iter().enumerate() {
        if index >= y {
            for (letter_idx, letter) in line.iter().enumerate() {
                if letter_idx >= x {
                    if letter_idx != x && index != y {
                        if letter == &'#' {
                            candidates.push(((index, letter_idx), (index - y, letter_idx - x)));
                        }
                    }
                }
            }
        }
    }
    println!("candidates {:?}", candidates);
    candidates
}

fn count_rotated_squares(input: String) -> usize {
    let mut count = 0;
    let map: Vec<Vec<char>> = input
        .lines()
        .into_iter()
        .map(|line| line.chars().collect_vec())
        .collect();
    for (line_idx, line) in input.lines().enumerate() {
        for (char_idx, letter) in line.chars().enumerate() {
            let amount = if letter == '#' {
                how_many_squares_is_this_rot(line_idx, char_idx, map.clone())
            } else {
                0
            };
            count = count + amount;
        }
    }
    count + count_squares(input)
}

fn count_squares(input: String) -> usize {
    let mut count = 0;
    let map: Vec<Vec<char>> = input
        .lines()
        .into_iter()
        .map(|line| line.chars().collect_vec())
        .collect();
    for (line_idx, line) in input.lines().enumerate() {
        for (char_idx, letter) in line.chars().enumerate() {
            let amount = if letter == '#' {
                how_many_squares_is_this(line_idx, char_idx, map.clone())
            } else {
                0
            };
            count = count + amount;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_ids() -> Vec<i32> {
        vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]
    }

    #[test]
    fn multiplies_three_most_common_example_ids() {
        assert_eq!(product_of_top_three_ids(example_ids(), ascending), 186276);
    }

    #[test]
    fn multiplies_three_least_common_example_ids() {
        assert_eq!(product_of_top_three_ids(example_ids(), descending), 193050);
    }

    #[test]
    fn robot_walk_example_1() {
        assert_eq!(robot_steps("roygbv".into()), 11)
    }

    #[test]
    fn robot_walk_example_2() {
        assert_eq!(robot_steps("vbgyor".into()), 30)
    }

    #[test]
    fn robot_walk_example_3() {
        assert_eq!(robot_steps("vvvvvv".into()), 35)
    }

    #[test]
    fn rearrange_robot_steps_1() {
        assert_eq!(rearranage_robot_steps("vrvbvg".into()), 33)
    }

    #[test]
    fn rearrange_robot_steps_2() {
        assert_eq!(rearranage_robot_steps("groovyyoyo".into()), 55)
    }

    #[test]
    fn rearrange_robot_steps_3() {
        println!("roygbvroygbvroygbv");
        assert_eq!(rearranage_robot_steps("roygbvroygbvroygbv".into()), 103)
    }

    #[test]
    fn count_squares_1() {
        let squares = vec![
            "#...#
            .....
            .....
            .....
            #...#",
            ".#..#
            .....
            .....
            .#..#
            .....",
            ".....
            .....
            .##..
            .##..
            .....",
            "#.###
            .##.#
            ##.##
            .#.#.
            .##.#",
        ];

        for square in squares {
            println!("Checking square equals 1:\n{:?}", square);
            assert_eq!(count_squares(square.replace(" ", "").into()), 1);
        }
    }

    #[test]
    fn count_squares_2() {
        let squares = vec![
            "#..#
             .##.
             .##.
             #..#",
            "#...#
             .....
             ..#.#
             .....
             #.#.#",
            "#...#..
             .......
             ..#...#
             .......
             #...#..
             .......
             ..#...#",
            ".##..
             .##.#
             .....
             #.##.
             ..##.",
        ];

        for square in squares {
            println!("Checking square equals 2:\n{:?}", square);
            assert_eq!(count_squares(square.replace(" ", "").into()), 2);
        }
    }

    #[test]
    fn count_squares_3() {
        let square = "#.#.#
        .....
        #.#.#
        .....
        #.#.#";
        assert_eq!(count_squares(square.replace(" ", "").into()), 5);
    }

    #[test]
    fn count_squares_4() {
        let square = "#####
        #####
        #####
        #####
        #####";
        assert_eq!(count_squares(square.replace(" ", "").into()), 30);
    }

    #[test]
    fn count_rotated_squares_1() {
        let squares = vec![
            "....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....",
            "..#..
        .....
        #...#
        .....
        ..#..",
            ".#...
        ....#
        .....
        #....
        ...#.",
            "#...#
        .....
        .....
        .....
        #...#",
        ];
        for square in squares {
            println!("Checking for one square in\n{}", square.replace(" ", ""));
            assert_eq!(count_rotated_squares(square.replace(" ", "").into()), 1);
        }
    }

    #[test]
    fn count_rotated_squares_2() {
        let squares = vec![
            "#..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#",
            "..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..",
        ];
        for square in squares {
            assert_eq!(count_rotated_squares(square.replace(" ", "").into()), 6);
        }
    }

    #[test]
    fn count_rotated_squares_3() {
        let square = "#.###
        .##.#
        ##.##
        .#.#.
        .##.#";
        assert_eq!(count_rotated_squares(square.replace(" ", "").into()), 5);
    }

    #[test]
    fn count_rotated_squares_4() {
        let square = "#######
            #######
            #######
            #######
            #######
            #######
            #######";
        assert_eq!(count_rotated_squares(square.replace(" ", "").into()), 196);
    }
}
