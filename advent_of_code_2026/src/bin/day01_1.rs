use itertools::Itertools;

const INPUT: &str = include_str!("../../inputs/01");

fn main() {
    let v: u64 = INPUT
        .lines()
        .map(|l| l.parse::<u64>().unwrap())
        .counts()
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .map(|(id, _)| id)
        .rev()
        .take(3)
        .product();

    println!("{v}");
}
