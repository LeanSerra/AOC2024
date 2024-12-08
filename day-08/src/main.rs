use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    io::{self, BufRead},
};

type Position = (i64, i64);

#[derive(Default, Debug)]
struct Map {
    antenas: HashMap<char, Vec<Antenna>>,
    width: usize,
    height: usize,
    antinodes: HashSet<Position>,
}

#[derive(Debug, PartialEq)]
struct Antenna {
    freq: char,
    pos: Position,
}

impl Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for i in 0..self.height {
            for j in 0..self.width {
                let antenna_op = self
                    .antenas
                    .values()
                    .flatten()
                    .find(|v| v.pos == (i as i64, j as i64));
                let antinode_op = self.antinodes.iter().find(|v| **v == (i as i64, j as i64));
                if antinode_op.is_some() {
                    write!(f, "#")?;
                } else if let Some(antenna) = antenna_op {
                    write!(f, "{}", antenna.freq)?;
                } else {
                    write!(f, ".")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn main() {
    println!("Part1: {}", part_1());
    println!("Part2: {}", part_2());
}

fn part_1() -> usize {
    let mut map = read_file();
    for antennas in map.antenas.values() {
        for antenna_1 in antennas {
            let (row_1, col_1) = antenna_1.pos;
            for antenna_2 in antennas {
                if antenna_1 == antenna_2 {
                    continue;
                }
                let (row_2, col_2) = antenna_2.pos;
                let (diff_row, diff_col) = (((row_1 - row_2) * 2), (col_1 - col_2) * 2);
                let (new_row, new_col) = (row_1 - diff_row, col_1 - diff_col);
                if new_row >= 0
                    && new_row < map.height as i64
                    && new_col >= 0
                    && new_col < map.width as i64
                {
                    map.antinodes.insert((new_row, new_col));
                }
            }
        }
    }
    map.antinodes.len()
}

fn part_2() -> usize {
    let mut map = read_file();
    for antennas in map.antenas.values() {
        for antenna_1 in antennas {
            let (row_1, col_1) = antenna_1.pos;
            for antenna_2 in antennas {
                if antenna_1 == antenna_2 {
                    continue;
                }
                let (row_2, col_2) = antenna_2.pos;
                let (diff_row, diff_col) = ((row_1 - row_2), (col_1 - col_2));
                let (mut new_row, mut new_col) = (row_1 - diff_row, col_1 - diff_col);
                while new_row >= 0
                    && new_row < map.height as i64
                    && new_col >= 0
                    && new_col < map.width as i64
                {
                    map.antinodes.insert((new_row, new_col));
                    (new_row, new_col) = (new_row - (diff_row), new_col - (diff_col));
                }
            }
        }
    }
    map.antinodes.len()
}

fn read_file() -> Map {
    let file = std::fs::File::open("input").unwrap();
    let reader = io::BufReader::new(file);
    let mut map = Map::default();
    let mut lines_read = 0;
    for (i, line) in reader.lines().map_while(Result::ok).enumerate() {
        lines_read += 1;
        map.width = line.len();
        for (j, ch) in line.chars().enumerate() {
            if ch == '.' {
                continue;
            }
            map.antenas.entry(ch).or_default().push(Antenna {
                freq: ch,
                pos: (i as i64, j as i64),
            });
        }
    }
    map.height = lines_read;
    map
}
