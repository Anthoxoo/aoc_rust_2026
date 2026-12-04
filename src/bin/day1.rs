use std::{collections::HashMap, fs};

fn parse_input() -> Vec<i32> {
    let file_path = "inputs/d1.txt";
    let content =
        fs::read_to_string(file_path).expect(&format!("Error reading through {}", file_path));
    let mut content_vec = Vec::new();
    for line in content.lines() {
        content_vec.push(line.parse().unwrap());
    }

    content_vec
}

fn solve_part1(input: Vec<i32>) -> i32 {
    let mut res = 1;
    let mut items: HashMap<i32, i32> = HashMap::new();

    for elem in input {
        if !items.contains_key(&elem) {
            items.insert(elem, 1);
        } else {
            *items.get_mut(&elem).unwrap() += 1;
        }
    }
    let mut count: Vec<(i32, i32)> = items.into_iter().collect();
    count.sort_by(|a, b| b.1.cmp(&a.1));
    for i in 0..3 {
        res *= count.get(i).unwrap().0;
    }

    res
}

fn solve_part2(input: Vec<i32>) -> i32 {
    let mut res = 1;
    let mut items: HashMap<i32, i32> = HashMap::new();

    for elem in input {
        if !items.contains_key(&elem) {
            items.insert(elem, 1);
        } else {
            *items.get_mut(&elem).unwrap() += 1;
        }
    }
    let mut count: Vec<(i32, i32)> = items.into_iter().collect();
    count.sort_by(|a, b| b.1.cmp(&a.1));
    let lenght = count.len();
    for i in (lenght - 3..lenght).rev() {
        res *= count.get(i).unwrap().0;
    }

    res
}

fn main() {
    let s1 = solve_part1(parse_input());
    println!("{}", s1);
    let s2 = solve_part2(parse_input());
    println!("{s2}")
}
