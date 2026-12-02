use std::collections::BTreeMap;

// const INPUT_1_TEST: &'static str = include_str!("./input-test.txt");
const INPUT_1: &'static str = include_str!("./input.txt");

pub fn part1() {
    let ids = get_ids_sorted();
    let product = ids[..3].into_iter().fold(1, |acc, (id, _)| acc * id);
    println!("{product}");
}

pub fn part2() {
    let ids = get_ids_sorted();
    let product = ids[ids.len() - 3..]
        .into_iter()
        .fold(1, |acc, (id, _)| acc * id);
    println!("{product}");
}

fn get_ids_sorted() -> Vec<(isize, isize)> {
    let input = INPUT_1
        .split_terminator('\n')
        .map(|x| x.parse::<isize>().expect("Cannot parse number"));

    let mut ids: BTreeMap<isize, isize> = BTreeMap::new();
    for id in input {
        ids.entry(id).and_modify(|x| *x += 1).or_insert(0);
    }

    let mut ids_vec: Vec<(isize, isize)> = ids.into_iter().map(|(id, count)| (id, count)).collect();
    ids_vec.sort_unstable_by(|a, b| Ord::cmp(&b.1, &a.1));

    ids_vec
}
