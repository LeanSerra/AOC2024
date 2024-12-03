use std::io::{self, BufRead};

fn main() {
    println!("Part1: {}", part_1());
    println!("Part2: {}", part_2());
}

fn part_1() -> i32 {
    let file = std::fs::File::open("input").unwrap();
    let reader = io::BufReader::new(file);
    let mut safe = 0;

    for line in reader.lines().map_while(Result::ok) {
        let values: Vec<i32> = line.split(" ").map(|val| val.parse().unwrap()).collect();
        if check_if_valid(&values) {
            safe += 1;
        }
    }
    safe
}

fn part_2() -> i32 {
    let file = std::fs::File::open("input").unwrap();
    let reader = io::BufReader::new(file);
    let mut safe = 0;

    for line in reader.lines().map_while(Result::ok) {
        let mut values: Vec<i32> = line.split(" ").map(|val| val.parse().unwrap()).collect();
        if check_if_valid(&values) {
            safe += 1;
            continue;
        }
        let values_len = values.len();
        for i in 0..values_len {
            let values_copy = values.clone();
            values.remove(i);
            if check_if_valid(&values) {
                safe += 1;
                break;
            }
            values = values_copy;
        }
    }
    safe
}

fn check_if_valid(values: &[i32]) -> bool {
    let mut iter = values.windows(2);
    let first_two = iter.next().unwrap();
    let (first, second) = (first_two[0], first_two[1]);
    let mut going_up = false;

    match first.cmp(&second) {
        std::cmp::Ordering::Equal => return false,
        std::cmp::Ordering::Greater => {}
        std::cmp::Ordering::Less => going_up = true,
    }

    if (second - first).abs() > 3 {
        return false;
    }

    for val in iter {
        let (prev, next) = (val[0], val[1]);
        if going_up {
            if prev > next {
                return false;
            }
        } else if prev < next {
            return false;
        }
        if prev == next {
            return false;
        }
        if (prev - next).abs() > 3 {
            return false;
        }
    }
    true
}
