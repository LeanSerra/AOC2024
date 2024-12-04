use std::io::{self, BufRead};

fn main() {
    println!("Part1: {}", part_1());
    println!("Part2: {}", part_2());
}

fn part_1() -> i32 {
    let mut result = 0;
    let words = read_file();
    for (i, line) in words.iter().enumerate() {
        for (j, c) in line.iter().enumerate() {
            if *c == 'X' {
                if i >= 3 {
                    let m = words[i - 1][j] == 'M';
                    let a = words[i - 2][j] == 'A';
                    let s = words[i - 3][j] == 'S';
                    if m && a && s {
                        result += 1;
                    }
                    if j >= 3 {
                        let m = words[i - 1][j - 1] == 'M';
                        let a = words[i - 2][j - 2] == 'A';
                        let s = words[i - 3][j - 3] == 'S';
                        if m && a && s {
                            result += 1;
                        }
                    }
                    if j + 3 < line.len() {
                        let m = words[i - 1][j + 1] == 'M';
                        let a = words[i - 2][j + 2] == 'A';
                        let s = words[i - 3][j + 3] == 'S';
                        if m && a && s {
                            result += 1;
                        }
                    }
                }
                if i + 3 < words.len() {
                    let m = words[i + 1][j] == 'M';
                    let a = words[i + 2][j] == 'A';
                    let s = words[i + 3][j] == 'S';
                    if m && a && s {
                        result += 1;
                    }
                    if j >= 3 {
                        let m = words[i + 1][j - 1] == 'M';
                        let a = words[i + 2][j - 2] == 'A';
                        let s = words[i + 3][j - 3] == 'S';
                        if m && a && s {
                            result += 1;
                        }
                    }
                    if j + 3 < line.len() {
                        let m = words[i + 1][j + 1] == 'M';
                        let a = words[i + 2][j + 2] == 'A';
                        let s = words[i + 3][j + 3] == 'S';
                        if m && a && s {
                            result += 1;
                        }
                    }
                }
                if j + 3 < line.len() {
                    let m = words[i][j + 1] == 'M';
                    let a = words[i][j + 2] == 'A';
                    let s = words[i][j + 3] == 'S';
                    if m && a && s {
                        result += 1;
                    }
                }
                if j >= 3 {
                    let m = words[i][j - 1] == 'M';
                    let a = words[i][j - 2] == 'A';
                    let s = words[i][j - 3] == 'S';
                    if m && a && s {
                        result += 1;
                    }
                }
            }
        }
    }
    result
}

fn part_2() -> i32 {
    let mut result = 0;
    let words = read_file();
    for (i, line) in words.iter().enumerate() {
        for (j, c) in line.iter().enumerate() {
            if *c == 'A' {
                let tl = if i >= 1 && j >= 1 {
                    let c1 = words[i - 1][j - 1];
                    if c1 == 'M' || c1 == 'S' {
                        Some(c1)
                    } else {
                        None
                    }
                } else {
                    None
                };
                let tr = if i >= 1 && j + 1 < line.len() {
                    let c1 = words[i - 1][j + 1];
                    if c1 == 'M' || c1 == 'S' {
                        Some(c1)
                    } else {
                        None
                    }
                } else {
                    None
                };
                let bl = if i + 1 < words.len() && j >= 1 {
                    let c1 = words[i + 1][j - 1];
                    if c1 == 'M' || c1 == 'S' {
                        Some(c1)
                    } else {
                        None
                    }
                } else {
                    None
                };
                let br = if i + 1 < words.len() && j + 1 < line.len() {
                    let c1 = words[i + 1][j + 1];
                    if c1 == 'M' || c1 == 'S' {
                        Some(c1)
                    } else {
                        None
                    }
                } else {
                    None
                };
                if tl.is_none() || tr.is_none() || bl.is_none() || br.is_none() {
                    continue;
                }
                if tl != br && tr != bl {
                    result += 1;
                }
            }
        }
    }
    result
}

fn read_file() -> Vec<Vec<char>> {
    let file = std::fs::File::open("input").unwrap();
    let reader = io::BufReader::new(file);
    let mut words: Vec<Vec<char>> = vec![];

    for line in reader.lines().map_while(Result::ok) {
        words.push(line.chars().collect());
    }

    words
}
