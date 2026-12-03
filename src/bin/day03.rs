use itertools::Itertools;
use rustc_hash::FxHashSet as HashSet;

fn parse_input(input: &str) -> HashSet<(isize, isize)> {
    let mut trees = HashSet::default();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert((x as isize, y as isize));
            }
        }
    }
    trees
}

fn square_at(top: (isize, isize), right: (isize, isize), trees: &HashSet<(isize, isize)>) -> bool {
    let length = (right.0 - top.0, right.1 - top.1);
    let bottom = (right.0 - length.1, right.1 + length.0);
    let left = (top.0 - length.1, top.1 + length.0);
    trees.contains(&bottom) && trees.contains(&left)
}

fn num_squares(trees: &HashSet<(isize, isize)>, allow_rotated: bool) -> usize {
    trees
        .iter()
        .array_combinations()
        .filter(|&[a, b]| {
            let (a, b) = if a.0 <= b.0 { (a, b) } else { (b, a) };
            a.0 < b.0 && a.1 <= b.1 && (allow_rotated || a.1 == b.1) && square_at(*a, *b, trees)
        })
        .count()
}

fn main() {
    let input = include_str!("../../inputs/day03.txt");
    let trees = parse_input(input);

    let part_1 = num_squares(&trees, false);
    println!("Day 3, part 1: {part_1}");

    let part_2 = num_squares(&trees, true);
    println!("Day 3, part 2: {part_2}");
}
