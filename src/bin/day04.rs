use itertools::Itertools;

fn min_repeat(barcode: &[char]) -> usize {
    (1..=barcode.len())
        .find(|&i| {
            let (pattern, barcode) = barcode.split_at(i);
            barcode
                .iter()
                .chunks(pattern.len())
                .into_iter()
                .all(|chunk| {
                    chunk
                        .zip(pattern)
                        .all(|(&a, &b)| a == b || a == '?' || b == '?')
                })
                && pattern.iter().positions(|&c| c == '?').all(|i| {
                    ['r', 'o', 'y', 'g', 'b', 'v'].iter().any(|&a| {
                        barcode
                            .iter()
                            .skip(i)
                            .step_by(pattern.len())
                            .all(|&b| a == b || b == '?')
                    })
                })
        })
        .unwrap()
}

fn main() {
    let input = include_str!("../../inputs/day04.txt");
    let barcodes = input
        .trim_end()
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();

    let part_1: usize = barcodes.iter().map(|barcode| min_repeat(barcode)).sum();
    println!("Day 4, part 1: {part_1}");

    let long_barcode = barcodes.into_iter().flatten().collect_vec();
    let part_2 = min_repeat(&long_barcode);
    println!("Day 4, part 2: {part_2}");
}
