use anyhow::Result;
use aoc2026::util::parse_unsigned;
use arrayvec::ArrayVec;
use nom::{
    IResult, Parser as _,
    character::complete::{char, newline},
    combinator::{all_consuming, map},
    multi::separated_list1,
    sequence::{separated_pair, terminated},
};
use rustc_hash::FxHashMap as HashMap;

type Connections = HashMap<usize, ArrayVec<usize, 4>>;

fn parse_input(input: &str) -> IResult<&str, Connections> {
    all_consuming(terminated(
        map(
            separated_list1(
                newline,
                separated_pair(
                    parse_unsigned,
                    char('-'),
                    separated_list1(char(','), parse_unsigned),
                ),
            ),
            |rows| {
                let mut connections = Connections::default();
                for (a, b) in rows
                    .into_iter()
                    .flat_map(|(a, bs)| bs.into_iter().map(move |b| (a, b)))
                {
                    connections.entry(a).or_default().push(b);
                    connections.entry(b).or_default().push(a);
                }
                connections
            },
        ),
        newline,
    ))
    .parse(input)
}

fn untangle(connections: &Connections) -> (Vec<usize>, HashMap<usize, (usize, usize)>) {
    let mut grid = vec![0; connections.len()];
    let mut positions = HashMap::default();
    let size = connections.len().isqrt();

    for y in 0..size {
        for x in 0..size {
            let known_neighbours = [
                (x > 0).then(|| grid[y * size + x - 1]),
                (y > 0).then(|| grid[(y - 1) * size + x]),
            ];
            let num_neighbours =
                2 + usize::from(x > 0 && x < size - 1) + usize::from(y > 0 && y < size - 1);

            let id = connections
                .iter()
                .find_map(|(id, neighbours)| {
                    if !positions.contains_key(id)
                        && neighbours.len() == num_neighbours
                        && known_neighbours
                            .iter()
                            .flatten()
                            .all(|n| neighbours.contains(n))
                    {
                        Some(*id)
                    } else {
                        None
                    }
                })
                .unwrap();
            grid[y * size + x] = id;
            positions.insert(id, (x, y));
        }
    }
    (grid, positions)
}

fn reorientated_position(
    light: usize,
    positions: &HashMap<usize, (usize, usize)>,
    anchors: [(usize, (usize, usize)); 3],
) -> (usize, usize) {
    let (anchor_id, new_origin) = anchors[0];
    let old_origin = positions[&anchor_id];

    let rotations = [
        |(x, y): (isize, isize)| (x, y),
        |(x, y): (isize, isize)| (-y, x),
        |(x, y): (isize, isize)| (-x, -y),
        |(x, y): (isize, isize)| (y, -x),
        |(x, y): (isize, isize)| (-x, y),
        |(x, y): (isize, isize)| (-y, -x),
        |(x, y): (isize, isize)| (x, -y),
        |(x, y): (isize, isize)| (y, x),
    ];
    let transforms = rotations.map(|transform| {
        move |(x, y): (usize, usize)| {
            let (dx, dy) = transform((
                x as isize - old_origin.0 as isize,
                y as isize - old_origin.1 as isize,
            ));
            (
                (new_origin.0 as isize + dx) as usize,
                (new_origin.1 as isize + dy) as usize,
            )
        }
    });

    let transform = transforms
        .into_iter()
        .find(|transform| {
            anchors[1..]
                .iter()
                .all(|&(id, pos)| transform(positions[&id]) == pos)
        })
        .expect("no grid orientation matches the anchors");

    transform(positions[&light])
}

fn main() -> Result<()> {
    let input = include_str!("../../inputs/day06.txt");
    let connections = parse_input(input)?.1;

    let (grid, positions) = untangle(&connections);

    let part_1 = grid[connections.len() / 2];
    println!("Day 6, part 1: {part_1}");

    let part_2 = reorientated_position(
        2026,
        &positions,
        [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
    );
    println!("Day 6, part 2: {},{}", part_2.0, part_2.1);

    Ok(())
}
