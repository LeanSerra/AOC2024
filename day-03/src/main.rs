use std::{
    io::{self, BufRead},
    ops::Range,
};

use regex::{Captures, Match, Regex};

fn main() {
    println!("Part1: {}", part_1());
    println!("Part2: {}", part_2());
}

fn part_1() -> i32 {
    let mut result = 0;
    let file = std::fs::File::open("input").unwrap();
    let reader = io::BufReader::new(file);
    let regex_expr = Regex::new(r"mul[(][0-9][0-9]*[0-9]*,[0-9][0-9]*[0-9]*[)]").unwrap();
    let regex_nums = Regex::new(r"([0-9]+),([0-9]+)").unwrap();
    for line in reader.lines().map_while(Result::ok) {
        for capture in regex_expr.captures_iter(&line) {
            let capture = capture.get(0).unwrap().as_str();
            let nums = regex_nums.captures(capture).unwrap();
            let first: i32 = nums.get(1).unwrap().as_str().parse().unwrap();
            let second: i32 = nums.get(2).unwrap().as_str().parse().unwrap();
            result += first * second;
        }
    }
    result
}

fn part_2() -> i32 {
    let mut result = 0;
    let input = std::fs::read_to_string("input").unwrap();
    let input = input.replace("\n", "");
    let regex_dont = Regex::new(r"[d][o][n]['][t][(][)]").unwrap();
    let regex_do = Regex::new(r"[d][o][(][)]").unwrap();
    let regex_mult = Regex::new(r"mul[(][0-9][0-9]*[0-9]*,[0-9][0-9]*[0-9]*[)]").unwrap();
    let regex_nums = Regex::new(r"([0-9]+),([0-9]+)").unwrap();
    let dont_ranges: Vec<Range<usize>> = regex_dont
        .captures_iter(&input)
        .collect::<Vec<Captures>>()
        .into_iter()
        .map(|capture| capture.get(0).unwrap().range())
        .collect();
    let do_ranges: Vec<Range<usize>> = regex_do
        .captures_iter(&input)
        .collect::<Vec<Captures>>()
        .into_iter()
        .map(|capture| capture.get(0).unwrap().range())
        .collect();
    let mult_matches: Vec<Match<'_>> = regex_mult
        .captures_iter(&input)
        .collect::<Vec<Captures>>()
        .into_iter()
        .map(|capture| capture.get(0).unwrap())
        .collect();

    for mult in mult_matches {
        let range_start = mult.range().start;
        let mult_str = mult.as_str();
        let prev_dont: Option<usize> = dont_ranges
            .iter()
            .rev()
            .map(|r| r.start)
            .find(|elem| elem < &range_start);
        let prev_do: Option<usize> = do_ranges
            .iter()
            .rev()
            .map(|r| r.start)
            .find(|elem| elem < &range_start);
        if prev_do.is_none() && prev_dont.is_none() || prev_do.is_some() && prev_dont.is_none() {
            let nums = regex_nums.captures(mult_str).unwrap();
            let first: i32 = nums.get(1).unwrap().as_str().parse().unwrap();
            let second: i32 = nums.get(2).unwrap().as_str().parse().unwrap();
            result += first * second;
        }
        if prev_do.is_some() && prev_dont.is_some() {
            let prev_do = prev_do.unwrap();
            let prev_dont = prev_dont.unwrap();
            if prev_do > prev_dont {
                let nums = regex_nums.captures(mult_str).unwrap();
                let first: i32 = nums.get(1).unwrap().as_str().parse().unwrap();
                let second: i32 = nums.get(2).unwrap().as_str().parse().unwrap();
                result += first * second;
            }
        }
    }
    result
}
