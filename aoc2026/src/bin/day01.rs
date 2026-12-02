use std::collections::HashMap;
use std::fs;

fn part1(input: &str) -> i64 {
    let mut id_map: HashMap<String, usize> = HashMap::new();
    for line in input.lines() {
        id_map
            .entry(line.to_string()) // Get the value (counter)
            .and_modify(|counter| *counter += 1) // modify the value by incrementing by one using a closure , only if it exists already
            .or_insert(1); // if it doesnt exist, set the counter to 1
    }

    let mut max_values: Vec<i64> = vec![];
    for _ in 0..3 {
        let max_key = id_map
            .iter()
            .max_by(|p1, p2| p1.1.cmp(p2.1))
            .expect("No pair found")
            .0
            .clone(); // get max pair
        max_values.push(max_key.parse().expect("Error parsing")); // save max key
        id_map
            .remove_entry(&max_key)
            .expect("Error removing max pair"); // remove that pair to find next maximum
    }

    // println!("{:?}", max_values);
    max_values.iter().product()
}

fn part2(input: &str) -> i64 {
    // ...
    0
}

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("missing input");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
