use std::{cmp::Ordering, io::BufRead};

use itertools::Itertools;

use crate::input::read_input;

pub(crate) fn run() {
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
        product_of_top_three_ids(&input, descending)
    );

    println!(
        "answer 2:\n{:?}\n",
        product_of_top_three_ids(&input, ascending)
    );
}

fn descending(a: &usize, b: &usize) -> Ordering {
    Ord::cmp(a, b)
}

fn ascending(a: &usize, b: &usize) -> Ordering {
    descending(a, b).reverse()
}

fn product_of_top_three_ids<T: FnMut(&usize, &usize) -> Ordering>(
    ids: &[i32],
    mut sortfn: T,
) -> i32 {
    ids.iter()
        .copied()
        .sorted()
        .chunk_by(|&value| value)
        .into_iter()
        .map(|(key, group)| (key, group.count()))
        .sorted_by(|(_, a), (_, b)| sortfn(a, b))
        .map(|(key, _)| key)
        .take(3)
        .product()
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
        assert_eq!(product_of_top_three_ids(&example_ids(), ascending), 186276);
    }

    #[test]
    fn multiplies_three_least_common_example_ids() {
        assert_eq!(product_of_top_three_ids(&example_ids(), descending), 193050);
    }
}
