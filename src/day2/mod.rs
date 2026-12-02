// https://adventofcode.com/2026/day/2

// const INPUT_TEST: &str = include_str!("./input-test.input");
// const INPUT_TEST_2: &str = include_str!("./input-test-2.input");
const INPUT: &str = include_str!("./input.input");

pub fn part1() {
    for input in INPUT.split_terminator('\n') {
        let mut idx = COL_IDX[b'r' as usize];
        let mut dist: isize = 0;
        for next in input.bytes() {
            let next_idx = COL_IDX[next as usize];
            dist += next_idx as isize - idx as isize;
            // next_idx <= idx means we jump to the next iteration of the sequence
            // therefore, we need to add 6 (the number of colors in the sequence)
            if next_idx <= idx {
                dist += 6;
            }
            idx = next_idx;
        }
        println!("{dist}");
    }
}

pub fn part2() {
    for input in INPUT.split_terminator('\n') {
        let mut count: [usize; 6] = [0; _];
        for col in input.bytes() {
            count[COL_IDX[col as usize] - 1] += 1;
        }

        // initial position is always 'r', thus the next furthest possible move is 'r'
        // then it's just the remaining colors in reverse order
        const COLS: [u8; 6] = *b"rvbgyo";
        let mut prev_col_idx = COL_IDX[b'r' as usize];
        let mut dist: isize = 0;
        for col in COLS.into_iter() {
            let col_idx = COL_IDX[col as usize];
            for _ in 0..count[col_idx - 1] {
                if prev_col_idx == col_idx {
                    // if the color doesn't change, always increase distance by 6
                    dist += 6;
                } else {
                    dist += col_idx as isize - prev_col_idx as isize;
                }
                // if the color changes and we jump to the next iteration of the sequence
                // we add 6 to the distance
                if col_idx < prev_col_idx {
                    dist += 6;
                }

                prev_col_idx = col_idx;
            }
        }

        println!("{dist}");
    }
}

const COL_IDX: [usize; 127] = {
    let mut arr = [0; 127];
    arr[b'r' as usize] = 1;
    arr[b'o' as usize] = 2;
    arr[b'y' as usize] = 3;
    arr[b'g' as usize] = 4;
    arr[b'b' as usize] = 5;
    arr[b'v' as usize] = 6;
    arr
};
