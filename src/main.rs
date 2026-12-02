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
    for (index, instruction) in instructions.chars().enumerate() {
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

    println!("answer 3:\n{:?}\n", robot_steps("ryvgrvvyoovvoyygyrvogorovroogoyoryyyrgvovrvoyovgovovorygvggooogrryvygrvggrgroyvvgvoyororooyroorroygvvrrryyyvgvvooyvvyvgrgogoorrvvgvyvooyvgrvovoygrryroovoogvrgyyogrryyyoovvoyyyyyvyovvooyvvoyggyoooryyryoyoyryygrovoovrooyrgogorovvrovgrvyoorvoyyovyoyroorrrvgvogyyoovoovgryrgoogovrgvoyvvoorvoovvrgyroogrovoyooyvrvgryorgyoogyvgrryggrggrvovovvroygovgyvororvgrgyroorvgvyrgvoorryroyoygovovygoorryyoooggoooyoygvgvrgooovoyovoryvrorrorgygyrgogyrgggyyooovvygoyogvvoogrgoorrovvovovggvroyrvgvvvooyvovrooyroorvyyyyoygoyooogyogvvoygyrvrrroyrvoooooryovvyryovoyvgvrroooyvvvgyrgoooyooogrrorvroyyvroyvogvyvyorovooyroyrogoooryryyrrogogrgorrgrovyoyovvvvygovovovvrogggvvovrogoyvvorooyyryvoyvvrgooyvvvygrvrggvrorogvvovoorvyyvoogrgoroorvoorgvyryorvgggvyyogogyooovgrvvoovyyrrryryyroovyryvryovrgrorvrvvogoovoryoyoyrvvoorgyogvvvgogyrrvgrrvoogyrgggorvoorovrvyovyroroyoygyoyroyovyyvogoyygryvorgroyyygryvryrgrygvggvggryyyoovvyovyyygyorvvyyyorvgrrvrvyrvooooryooooogogvyrgvvggyrogovorryvvoyoorrvryyyrooroooogrogryvvvgggr".into()));

    println!("answer 4:\n{:?}\n", rearranage_robot_steps("ryvgrvvyoovvoyygyrvogorovroogoyoryyyrgvovrvoyovgovovorygvggooogrryvygrvggrgroyvvgvoyororooyroorroygvvrrryyyvgvvooyvvyvgrgogoorrvvgvyvooyvgrvovoygrryroovoogvrgyyogrryyyoovvoyyyyyvyovvooyvvoyggyoooryyryoyoyryygrovoovrooyrgogorovvrovgrvyoorvoyyovyoyroorrrvgvogyyoovoovgryrgoogovrgvoyvvoorvoovvrgyroogrovoyooyvrvgryorgyoogyvgrryggrggrvovovvroygovgyvororvgrgyroorvgvyrgvoorryroyoygovovygoorryyoooggoooyoygvgvrgooovoyovoryvrorrorgygyrgogyrgggyyooovvygoyogvvoogrgoorrovvovovggvroyrvgvvvooyvovrooyroorvyyyyoygoyooogyogvvoygyrvrrroyrvoooooryovvyryovoyvgvrroooyvvvgyrgoooyooogrrorvroyyvroyvogvyvyorovooyroyrogoooryryyrrogogrgorrgrovyoyovvvvygovovovvrogggvvovrogoyvvorooyyryvoyvvrgooyvvvygrvrggvrorogvvovoorvyyvoogrgoroorvoorgvyryorvgggvyyogogyooovgrvvoovyyrrryryyroovyryvryovrgrorvrvvogoovoryoyoyrvvoorgyogvvvgogyrrvgrrvoogyrgggorvoorovrvyovyroroyoygyoyroyovyyvogoyygryvorgroyyygryvryrgrygvggvggryyyoovvyovyyygyorvvyyyorvgrrvrvyrvooooryooooogogvyrgvvggyrogovorryvvoyoorrvryyyrooroooogrogryvvvgggr".into()));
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
}
