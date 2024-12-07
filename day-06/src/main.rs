use std::io::{self, BufRead};

type Position = (usize, usize);

#[derive(Default, Debug, Clone, Copy)]
struct Guard {
    pos: Position,
    facing: Direction,
}

#[derive(Default, Debug, Clone)]
struct Map {
    grid: Vec<Vec<MapPosition>>,
}

impl Map {
    fn visit(&mut self, (row, col): Position) {
        self.grid[row][col].visited = true;
        self.grid[row][col].visited_count += 1;
    }
}
#[derive(Clone, Copy, Debug)]
struct MapPosition {
    value: char,
    pos: Position,
    visited: bool,
    visited_count: u32,
}

#[derive(Default, Debug, Clone, Copy)]
enum Direction {
    #[default]
    Up,
    Down,
    Left,
    Right,
}

fn main() {
    println!("Part1: {}", part_1());
    println!("Part2: {}", part_2());
}

fn part_1() -> u32 {
    let (mut map, mut guard) = read_file();
    let (mut row_pos, mut col_pos) = guard.pos;
    loop {
        map.visit((row_pos, col_pos));
        match guard.facing {
            Direction::Right => col_pos = col_pos.wrapping_add(1),
            Direction::Up => row_pos = row_pos.wrapping_sub(1),
            Direction::Down => row_pos = row_pos.wrapping_add(1),
            Direction::Left => col_pos = col_pos.wrapping_sub(1),
        }
        if let Some(new_row) = map.grid.get(row_pos) {
            if let Some(map_pos) = new_row.get(col_pos) {
                if map_pos.value == '#' {
                    guard.facing = match guard.facing {
                        Direction::Down => {
                            row_pos -= 1;
                            Direction::Left
                        }
                        Direction::Left => {
                            col_pos += 1;
                            Direction::Up
                        }
                        Direction::Right => {
                            col_pos -= 1;
                            Direction::Down
                        }
                        Direction::Up => {
                            row_pos += 1;
                            Direction::Right
                        }
                    }
                }
            } else {
                break;
            }
        } else {
            break;
        };
    }
    map.grid
        .iter()
        .flatten()
        .fold(0, |ac, map_pos| ac + u32::from(map_pos.visited))
}

fn part_2() -> i32 {
    let (mut map, mut guard) = read_file();
    let guard_copy = guard;
    let (mut row_pos, mut col_pos) = guard.pos;
    loop {
        map.visit((row_pos, col_pos));
        match guard.facing {
            Direction::Right => col_pos = col_pos.wrapping_add(1),
            Direction::Up => row_pos = row_pos.wrapping_sub(1),
            Direction::Down => row_pos = row_pos.wrapping_add(1),
            Direction::Left => col_pos = col_pos.wrapping_sub(1),
        }
        if let Some(new_row) = map.grid.get(row_pos) {
            if let Some(map_pos) = new_row.get(col_pos) {
                if map_pos.value == '#' {
                    guard.facing = match guard.facing {
                        Direction::Down => {
                            row_pos -= 1;
                            Direction::Left
                        }
                        Direction::Left => {
                            col_pos += 1;
                            Direction::Up
                        }
                        Direction::Right => {
                            col_pos -= 1;
                            Direction::Down
                        }
                        Direction::Up => {
                            row_pos += 1;
                            Direction::Right
                        }
                    }
                }
            } else {
                break;
            }
        } else {
            break;
        };
    }

    map.grid
        .iter()
        .flatten()
        .filter_map(|map_pos| {
            if map_pos.visited {
                Some(map_pos.pos)
            } else {
                None
            }
        })
        .fold(0, |ac, value| {
            ac + run_loop_with_new_obstacle(&map, value, guard_copy)
        })
}

fn read_file() -> (Map, Guard) {
    let file = std::fs::File::open("input").unwrap();
    let reader = io::BufReader::new(file);
    let mut map = Map::default();
    let mut guard = Guard::default();
    for (i, line) in reader.lines().map_while(Result::ok).enumerate() {
        let v: Vec<MapPosition> = line
            .chars()
            .enumerate()
            .map(|(j, ch)| MapPosition {
                value: ch,
                pos: (i, j),
                visited: false,
                visited_count: 0,
            })
            .collect();
        if let Some(guard_j) = v
            .iter()
            .position(|mp| matches!(mp.value, '^' | '<' | '>' | 'v'))
        {
            guard = Guard {
                facing: match v[guard_j].value {
                    '^' => Direction::Up,
                    '<' => Direction::Left,
                    '>' => Direction::Right,
                    'v' => Direction::Down,
                    _ => panic!(),
                },
                pos: (i, guard_j),
            }
        };
        map.grid.push(v);
    }
    (map, guard)
}

fn run_loop_with_new_obstacle(
    map: &Map,
    (obstacle_row, obstacle_col): Position,
    guard: Guard,
) -> i32 {
    let mut new_map = map.clone();
    let mut new_guard = guard;
    new_map.grid[obstacle_row][obstacle_col].value = '#';
    let (mut row_pos, mut col_pos) = new_guard.pos;
    loop {
        new_map.visit((row_pos, col_pos));
        if new_map.grid[row_pos][col_pos].visited_count > 10 {
            return 1;
        }
        match new_guard.facing {
            Direction::Right => col_pos = col_pos.wrapping_add(1),
            Direction::Up => row_pos = row_pos.wrapping_sub(1),
            Direction::Down => row_pos = row_pos.wrapping_add(1),
            Direction::Left => col_pos = col_pos.wrapping_sub(1),
        }
        if let Some(new_row) = new_map.grid.get(row_pos) {
            if let Some(map_pos) = new_row.get(col_pos) {
                if map_pos.value == '#' {
                    new_guard.facing = match new_guard.facing {
                        Direction::Down => {
                            row_pos -= 1;
                            Direction::Left
                        }
                        Direction::Left => {
                            col_pos += 1;
                            Direction::Up
                        }
                        Direction::Right => {
                            col_pos -= 1;
                            Direction::Down
                        }
                        Direction::Up => {
                            row_pos += 1;
                            Direction::Right
                        }
                    }
                }
            } else {
                break;
            }
        } else {
            break;
        };
    }
    0
}
