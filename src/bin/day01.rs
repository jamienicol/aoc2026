use anyhow::Result;
use aoc2026::util::parse_unsigned;
use itertools::Itertools;
use nom::{
    IResult, Parser as _, character::complete::newline, combinator::all_consuming,
    multi::separated_list1, sequence::terminated,
};

fn parse_input(input: &str) -> IResult<&str, Vec<u32>> {
    all_consuming(terminated(
        separated_list1(newline, parse_unsigned),
        newline,
    ))
    .parse(input)
}

fn main() -> Result<()> {
    let input = include_str!("../../inputs/day01.txt");
    let ids = parse_input(input)?
        .1
        .into_iter()
        .counts()
        .into_iter()
        .sorted_by_key(|(_id, count)| *count)
        .map(|(id, _count)| id)
        .collect_vec();

    let part_1 = ids.iter().rev().take(3).product::<u32>();
    println!("Day 1, part 1: {part_1}");

    let part_2 = ids.iter().take(3).product::<u32>();
    println!("Day 1, part 2: {part_2}");
    Ok(())
}
