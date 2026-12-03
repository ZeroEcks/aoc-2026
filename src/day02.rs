use std::io::BufRead;

use itertools::Itertools;

use crate::input::read_input;

pub(crate) fn run() {
    let instructions = read_input(2)
        .lines()
        .next()
        .expect("expected robot instructions")
        .expect("couldnt read line");

    println!("answer 3:\n{:?}\n", robot_steps(&instructions));
    println!("answer 4:\n{:?}\n", rearranage_robot_steps(&instructions));
}

fn create_map(size: usize) -> String {
    "oygbvr".repeat(size)
}

fn robot_steps(instructions: &str) -> usize {
    let map = create_map(1000);
    let mut remaining_map = map.as_str();
    let mut counter = 0;
    for instruction in instructions.chars() {
        let next_beacon = remaining_map.find(instruction).expect("Ran out of map!") + 1;
        counter += next_beacon;
        remaining_map = &remaining_map[next_beacon..];
    }
    counter
}

fn rearranage_robot_steps(instructions: &str) -> usize {
    let mut final_instructions = String::with_capacity(instructions.len());
    let mut remaining_instructions = instructions.to_owned();
    for _ in instructions.chars() {
        let mut highest_score = 0;
        let mut worst_instruction = ' ';

        for potential_instruction in remaining_instructions.chars().unique() {
            final_instructions.push(potential_instruction);
            let score = robot_steps(&final_instructions);
            final_instructions.pop();
            if score > highest_score {
                worst_instruction = potential_instruction;
                highest_score = score;
            }
        }
        final_instructions.push(worst_instruction);
        remaining_instructions = remaining_instructions.replacen(worst_instruction, "", 1);
    }
    robot_steps(&final_instructions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robot_walk_example_1() {
        assert_eq!(robot_steps("roygbv"), 11)
    }

    #[test]
    fn robot_walk_example_2() {
        assert_eq!(robot_steps("vbgyor"), 30)
    }

    #[test]
    fn robot_walk_example_3() {
        assert_eq!(robot_steps("vvvvvv"), 35)
    }

    #[test]
    fn rearrange_robot_steps_1() {
        assert_eq!(rearranage_robot_steps("vrvbvg"), 33)
    }

    #[test]
    fn rearrange_robot_steps_2() {
        assert_eq!(rearranage_robot_steps("groovyyoyo"), 55)
    }

    #[test]
    fn rearrange_robot_steps_3() {
        println!("roygbvroygbvroygbv");
        assert_eq!(rearranage_robot_steps("roygbvroygbvroygbv"), 103)
    }
}
