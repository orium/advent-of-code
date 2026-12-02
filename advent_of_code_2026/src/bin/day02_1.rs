use itertools::Itertools;
use std::collections::VecDeque;

const INPUT: &str = include_str!("../../inputs/02");

fn main() {
    let waypoints = "roygbv".chars().cycle();

    let mut program: VecDeque<char> = INPUT.lines().next().unwrap().chars().collect();
    let mut waypoints = waypoints.dropping(1).enumerate();

    while let Some(target) = program.pop_front() {
        while waypoints.next().unwrap().1 != target {}
    }

    println!("{}", waypoints.next().map(|(i, _)| i).unwrap());
}
