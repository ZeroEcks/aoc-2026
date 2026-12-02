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

    println!("answer 3:\n{:?}\n", "incomplete");

    println!("answer 4:\n{:?}\n", "incomplete");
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
}
