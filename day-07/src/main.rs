use std::io::{self, BufRead};

#[derive(Debug)]
struct Equation {
    result: u64,
    values: Vec<u64>,
}

enum Operator {
    Mul,
    Add,
    Concat,
}

impl Operator {
    fn operate(&self, lhs: u64, rhs: u64) -> u64 {
        match self {
            Operator::Mul => lhs * rhs,
            Operator::Add => lhs + rhs,
            Operator::Concat => format!("{lhs}{rhs}").parse().unwrap(),
        }
    }
}

impl Equation {
    fn validate(&self) -> bool {
        let x = self.recursive_validate(Operator::Mul, 1, 0);
        let y = self.recursive_validate(Operator::Add, 0, 0);
        x == self.result || y == self.result
    }

    fn validate_part_2(&self) -> bool {
        let x = self.recursive_validate_part_2(Operator::Mul, 1, 0);
        let y = self.recursive_validate_part_2(Operator::Add, 0, 0);
        let z = self.recursive_validate_part_2(Operator::Concat, 0, 0);
        x == self.result || y == self.result || z == self.result
    }

    fn recursive_validate(&self, operator: Operator, mut ac: u64, depth: usize) -> u64 {
        if depth >= self.values.len() || ac > self.result {
            return ac;
        }
        ac = operator.operate(ac, self.values[depth]);
        let mul = self.recursive_validate(Operator::Mul, ac, depth + 1);
        let add = self.recursive_validate(Operator::Add, ac, depth + 1);
        if mul == self.result {
            mul
        } else {
            add
        }
    }

    fn recursive_validate_part_2(&self, operator: Operator, mut ac: u64, depth: usize) -> u64 {
        if depth >= self.values.len() || ac > self.result {
            return ac;
        }
        ac = operator.operate(ac, self.values[depth]);
        let mul = self.recursive_validate_part_2(Operator::Mul, ac, depth + 1);
        let add = self.recursive_validate_part_2(Operator::Add, ac, depth + 1);
        let concat = self.recursive_validate_part_2(Operator::Concat, ac, depth + 1);
        if mul == self.result {
            mul
        } else if add == self.result {
            add
        } else {
            concat
        }
    }
}

fn main() {
    println!("Part1: {}", part_1());
    println!("Part2: {}", part_2());
}

fn part_1() -> u64 {
    let equations = read_file();
    let mut result = 0;
    equations.iter().for_each(|v| {
        if v.validate() {
            result += v.result;
        };
    });
    result
}

fn part_2() -> u64 {
    let equations = read_file();
    let mut result = 0;
    equations.iter().for_each(|eq| {
        if eq.validate_part_2() {
            result += eq.result;
        };
    });
    result
}

fn read_file() -> Vec<Equation> {
    let file = std::fs::File::open("input").unwrap();
    let reader = io::BufReader::new(file);
    let mut equations = vec![];
    for line in reader.lines().map_while(Result::ok) {
        if line.is_empty() {
            break;
        }
        let parts: Vec<&str> = line.split(": ").collect();
        equations.push(Equation {
            result: parts[0].parse::<u64>().unwrap(),
            values: parts[1]
                .split(" ")
                .map(|num| num.parse::<u64>().unwrap())
                .collect(),
        });
    }
    equations
}
