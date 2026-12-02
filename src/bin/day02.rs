use itertools::Itertools;

fn index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn dist(start: char, end: char) -> usize {
    6 - (index(start) + 6 - index(end)) % 6
}

fn main() {
    let input = include_str!("../../inputs/day02.txt");
    let program = input.trim_end().chars().collect_vec();

    let part_1: usize = std::iter::once('r')
        .chain(program.iter().copied())
        .tuple_windows()
        .map(|(from, to)| dist(from, to))
        .sum();
    println!("Day 2, part 1: {part_1}");

    let part_2 = {
        let min_dist = program.iter().map(|c| dist('r', *c)).min().unwrap_or(0);
        6 * program.len().saturating_sub(1) + min_dist
    };
    println!("Day 2, part 2: {part_2}");
}
