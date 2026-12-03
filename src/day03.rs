use itertools::Itertools;

pub(crate) fn run() {
    let input = crate::input::read_input_to_string(3);
    println!("answer 5:\n{:?}\n", count_squares(&input));
    println!("answer 6:\n{:?}\n", count_rotated_squares(&input));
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

        if is_there_a_bottom_right {
            let is_there_a_bottom_left = map
                .get(another_last_y - steps_down)
                .and_then(|line| line.get(another_last_x - steps_right))
                .is_some_and(|letter| letter == &'#');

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
    candidates
}

fn count_rotated_squares(input: &str) -> usize {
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

fn count_squares(input: &str) -> usize {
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
            assert_eq!(count_squares(&square.replace(" ", "")), 1);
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
            assert_eq!(count_squares(&square.replace(" ", "")), 2);
        }
    }

    #[test]
    fn count_squares_3() {
        let square = "#.#.#
        .....
        #.#.#
        .....
        #.#.#";
        assert_eq!(count_squares(&square.replace(" ", "")), 5);
    }

    #[test]
    fn count_squares_4() {
        let square = "#####
        #####
        #####
        #####
        #####";
        assert_eq!(count_squares(&square.replace(" ", "")), 30);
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
            assert_eq!(count_rotated_squares(&square.replace(" ", "")), 1);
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
            assert_eq!(count_rotated_squares(&square.replace(" ", "")), 6);
        }
    }

    #[test]
    fn count_rotated_squares_3() {
        let square = "#.###
        .##.#
        ##.##
        .#.#.
        .##.#";
        assert_eq!(count_rotated_squares(&square.replace(" ", "")), 5);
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
        assert_eq!(count_rotated_squares(&square.replace(" ", "")), 196);
    }
}
