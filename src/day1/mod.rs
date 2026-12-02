// https://adventofcode.com/2026/day/1

use std::collections::BTreeMap;

pub fn part1(input: &str) {
    let ids = get_ids_sorted(input);
    let product = ids[..3].iter().fold(1, |acc, (id, _)| acc * id);
    println!("{product}");
}

pub fn part2(input: &str) {
    let ids = get_ids_sorted(input);
    let product = ids[ids.len() - 3..].iter().fold(1, |acc, (id, _)| acc * id);
    println!("{product}");
}

fn get_ids_sorted(input: &str) -> Vec<(isize, isize)> {
    let input = input.split_terminator('\n').map(|x| {
        x.parse::<isize>()
            .unwrap_or_else(|_| panic!("Cannot parse number `{x}`"))
    });

    let mut ids: BTreeMap<isize, isize> = BTreeMap::new();
    for id in input {
        ids.entry(id).and_modify(|x| *x += 1).or_insert(0);
    }

    let mut ids_vec: Vec<(isize, isize)> = ids.into_iter().collect();
    ids_vec.sort_unstable_by(|a, b| Ord::cmp(&b.1, &a.1));

    ids_vec
}
