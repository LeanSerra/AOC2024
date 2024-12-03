use std::{
    collections::HashMap,
    io::{self, BufRead},
    iter::zip,
};

fn main() {
    println!("Part1: {}", part_1());
    println!("Part2: {}", part_2());
}

fn part_1() -> i32 {
    let (vec1, vec2) = load_vecs();

    let mut count = 0;
    for (i, j) in zip(vec1, vec2) {
        count += (i - j).abs();
    }

    count
}

fn part_2() -> i32 {
    let (vec1, vec2) = load_vecs();
    let mut hash_map = HashMap::new();

    for val in vec2 {
        let new_val: i32 = if hash_map.contains_key(&val) {
            *hash_map.get(&val).unwrap() + 1
        } else {
            1
        };
        hash_map.insert(val, new_val);
    }

    let mut count = 0;
    for val in vec1 {
        let similarity = hash_map.get(&val).unwrap_or(&0);
        count += similarity * val;
    }

    count
}

fn load_vecs() -> (Vec<i32>, Vec<i32>) {
    let file = std::fs::File::open("input").unwrap();
    let reader = io::BufReader::new(file);

    let mut vec1 = vec![];
    let mut vec2 = vec![];

    for line in reader.lines().map_while(Result::ok) {
        let parts: Vec<&str> = line.split("   ").collect();
        vec1.push(parts[0].parse::<i32>().unwrap());
        vec2.push(parts[1].parse::<i32>().unwrap());
    }

    vec1.sort();
    vec2.sort();
    (vec1, vec2)
}
