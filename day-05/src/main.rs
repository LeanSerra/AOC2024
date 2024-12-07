use std::{
    collections::{hash_map::Entry, HashMap, HashSet},
    io::{self, BufRead},
};

struct Page {
    num: i32,
    prev: HashSet<i32>,
    next: HashSet<i32>,
}

impl PartialEq for Page {
    fn eq(&self, other: &Self) -> bool {
        self.num == other.num
    }
}

impl PartialOrd for Page {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Eq for Page {}

impl Ord for Page {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.prev.contains(&other.num) {
            std::cmp::Ordering::Less
        } else if self.next.contains(&other.num) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    }
}

fn main() {
    println!("Part1: {}", part_1());
    println!("Part2: {}", part_2());
}

fn part_1() -> i32 {
    let mut result = 0;
    let (updates, pages) = read_file();
    for update in updates {
        let mut valid = true;
        for (i, num) in update.iter().enumerate() {
            let page = pages.get(num).unwrap();
            let prev_slice = &update[0..i];
            let next_slice = &update[i..update.len()];
            let valid_prev = page
                .prev
                .iter()
                .fold(true, |ac, value| !next_slice.contains(value) & ac);
            let valid_next = page
                .next
                .iter()
                .fold(true, |ac, value| !prev_slice.contains(value) & ac);
            if !valid_next || !valid_prev {
                valid = false;
            }
        }
        if valid {
            result += update[update.len() / 2];
        }
    }
    result
}

fn part_2() -> i32 {
    let mut result = 0;
    let (updates, pages) = read_file();
    for update in updates {
        let mut valid = true;
        for (i, num) in update.iter().enumerate() {
            let page = pages.get(num).unwrap();
            let prev_slice = &update[0..i];
            let next_slice = &update[i..update.len()];
            let valid_prev = page
                .prev
                .iter()
                .fold(true, |ac, value| !next_slice.contains(value) & ac);
            let valid_next = page
                .next
                .iter()
                .fold(true, |ac, value| !prev_slice.contains(value) & ac);
            if !valid_next || !valid_prev {
                valid = false;
            }
        }

        if valid {
            continue;
        }
        let mut sorted: Vec<&Page> = update
            .clone()
            .iter()
            .map(|n| pages.get(n).unwrap())
            .collect();

        // println!("{:?}", sorted);
        sorted.sort();
        // println!("{:?}", sorted);
        result += sorted[sorted.len() / 2].num;
    }
    result
}

fn read_file() -> (Vec<Vec<i32>>, HashMap<i32, Page>) {
    let file = std::fs::File::open("input").unwrap();
    let reader = io::BufReader::new(file);
    let mut updates: Vec<Vec<i32>> = vec![];
    let mut pages: HashMap<i32, Page> = HashMap::new();
    let mut mode = false;
    for line in reader.lines().map_while(Result::ok) {
        if line.is_empty() {
            mode = true;
            continue;
        }
        if mode {
            updates.push(
                line.split(",")
                    .map(|num| num.parse::<i32>().unwrap())
                    .collect(),
            );
        } else {
            let parts: Vec<i32> = line
                .split("|")
                .map(|num| num.parse::<i32>().unwrap())
                .collect();
            let pre = parts[0];
            let next = parts[1];
            if let Entry::Vacant(e) = pages.entry(pre) {
                e.insert(Page {
                    num: pre,
                    next: HashSet::from([next]),
                    prev: HashSet::new(),
                });
            } else {
                let page = pages.get_mut(&pre).unwrap();
                page.next.insert(next);
            }

            if let Entry::Vacant(e) = pages.entry(next) {
                e.insert(Page {
                    num: next,
                    prev: HashSet::from([pre]),
                    next: HashSet::new(),
                });
            } else {
                let page = pages.get_mut(&next).unwrap();
                page.prev.insert(pre);
            }
        }
    }
    (updates, pages)
}
