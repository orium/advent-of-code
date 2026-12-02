use itertools::Itertools;
use std::collections::HashMap;

const INPUT: &str = include_str!("../../inputs/02");

fn main() {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let waypoints2 = waypoints.iter().chain(waypoints.iter()).collect_vec();
    let mut available: HashMap<char, usize> = INPUT.lines().next().unwrap().chars().counts();

    let mut now = 0;

    /*
    r (distance 6)
    y (distance 2)
    b (distance 4)
    */

    while available.values().any(|v| *v > 0) {
        // In order of preference.
        let mut candidates = waypoints2
            .iter()
            .dropping((now + 1) % waypoints.len())
            .take(waypoints.len())
            .rev()
            .zip((1..=waypoints.len()).rev());
        let (c, steps) =
            candidates.find(|(c, _)| available.get(c).is_some_and(|&v| v > 0)).unwrap();

        *available.entry(**c).or_insert(0) -= 1;

        now += steps;
    }

    println!("{now}");
}
