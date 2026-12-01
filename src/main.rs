use std::{
    fs::File,
    io::{BufRead, BufReader},
};

use itertools::Itertools;

fn three_least_common_ids_multiplied_together(ids: Vec<i32>) -> i32 {
    ids.into_iter()
        // Get the three most common
        .sorted()
        .chunk_by(|&value| value)
        .into_iter()
        .map(|(k, g)| (k, g.collect::<Vec<_>>().len()))
        .sorted_by(|(_a_key, a_size), (_b_key, b_size)| Ord::cmp(a_size, b_size))
        .take(3)
        // Just get the number
        .map(|(a_key, _a_size)| a_key)
        // Multiply them all together
        .product()
}

fn three_most_common_ids_multiplied_together(ids: Vec<i32>) -> i32 {
    ids.into_iter()
        // Get the three most common
        .sorted()
        .chunk_by(|&x| x)
        .into_iter()
        .map(|(k, g)| (k, g.collect::<Vec<_>>().len()))
        .sorted_by(|(_a_key, a_size), (_b_key, b_size)| Ord::cmp(a_size, b_size).reverse())
        .take(3)
        // Just get the number
        .map(|(a_key, _a_size)| a_key)
        // Multiply them all together
        .product()
}

fn read_input(id: i32) -> BufReader<File> {
    BufReader::new(File::open(format!("inputs/{}", id)).expect("error reading input"))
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
        three_most_common_ids_multiplied_together(input.clone())
    );

    println!(
        "answer 2:\n{:?}\n",
        three_least_common_ids_multiplied_together(input.clone())
    );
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
        assert_eq!(
            three_most_common_ids_multiplied_together(example_ids()),
            186276
        );
    }

    #[test]
    fn multiplies_three_least_common_example_ids() {
        assert_eq!(
            three_least_common_ids_multiplied_together(example_ids()),
            193050
        );
    }
}
