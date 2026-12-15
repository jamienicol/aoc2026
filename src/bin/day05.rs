use anyhow::Result;
use aoc2026::util::parse_unsigned;
use arrayvec::ArrayVec;
use itertools::{FoldWhile, Itertools as _};
use nom::{
    IResult, Parser as _,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, newline},
    combinator::{all_consuming, map},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair, terminated},
};
use rustc_hash::FxHashSet as HashSet;

#[derive(Debug)]
enum Button {
    Num(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

fn parse_input(input: &str) -> IResult<&str, Vec<Button>> {
    all_consuming(terminated(
        separated_list1(
            char(' '),
            delimited(
                char('['),
                alt((
                    map(preceded(char('*'), parse_unsigned), Button::Mul),
                    map(preceded(char('/'), parse_unsigned), Button::Div),
                    map(
                        separated_pair(parse_unsigned, tag("->"), parse_unsigned),
                        |(from, to)| Button::Replace(from, to),
                    ),
                    map(parse_unsigned, Button::Num),
                    map(tag("oct"), |_| Button::Oct),
                    map(tag("bksp"), |_| Button::Bksp),
                )),
                char(']'),
            ),
        ),
        newline,
    ))
    .parse(input)
}

fn replace(mut acc: u32, from: u32, to: u32) -> u32 {
    if acc == 0 && from == 0 {
        return to;
    }
    let mut digits = ArrayVec::<u32, 4>::new();
    while acc > 0 {
        let rem = acc % 10;
        digits.push(rem);
        acc /= 10;
    }
    digits.iter().rev().fold(0, |acc, &digit| {
        acc * 10 + if digit == from { to } else { digit }
    })
}

fn oct(mut acc: u32) -> u32 {
    let mut digits = ArrayVec::<u32, 5>::new();
    while acc > 0 {
        digits.push(acc % 8);
        acc /= 8;
    }
    digits.iter().rev().fold(0, |acc, digit| acc * 10 + digit)
}

fn press(button: &Button, acc: u32) -> Option<u32> {
    let result = match *button {
        Button::Num(num) => acc * 10 + num,
        Button::Mul(num) => acc * num,
        Button::Div(num) => acc / num,
        Button::Replace(from, to) => replace(acc, from, to),
        Button::Oct => oct(acc),
        Button::Bksp => acc / 10,
    };
    (result <= 9999).then_some(result)
}

fn step(old_reachable: &HashSet<u32>, buttons: &[Button]) -> HashSet<u32> {
    old_reachable
        .iter()
        .cartesian_product(buttons)
        .filter_map(|(&acc, button)| press(button, acc))
        .collect()
}

fn main() -> Result<()> {
    let input = include_str!("../../inputs/day05.txt");
    let buttons = parse_input(input)?.1;

    let part_1: u32 = (0..3)
        .fold(HashSet::from_iter([0]), |reachable, _| {
            step(&reachable, &buttons)
        })
        .iter()
        .sum();
    println!("Day 5, part 1: {part_1}");

    let part_2: u32 = std::iter::repeat(())
        .fold_while(HashSet::from_iter([0]), |reachable, _| {
            let new_reachable = step(&reachable, &buttons);
            if new_reachable.is_subset(&reachable) {
                FoldWhile::Done(new_reachable)
            } else {
                FoldWhile::Continue(new_reachable)
            }
        })
        .into_inner()
        .iter()
        .sum();
    println!("Day 5, part 2: {part_2}");

    Ok(())
}
