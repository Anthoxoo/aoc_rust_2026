use std::{collections::HashMap, fs};

fn parse_input() -> Vec<char> {
    let file_path = "inputs/d2.txt";
    let content =
        fs::read_to_string(file_path).expect(&format!("Error reading through {}", file_path));
    let content_vec: Vec<char> = content.trim().chars().collect();

    content_vec
}

fn solve_part1(input: Vec<char>) -> i32 {
    let position = HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);
    let mut current_letter: char = 'r'; // default position
    let mut res = 0;

    for element in input {
        println!("{}", element);
        if element == current_letter {
            res += 6;
        } else if position.get(&element).unwrap() < position.get(&current_letter).unwrap() {
            // on dépasse -> on revient à r
            // ajouter la diff entre le actuel et le dernier puis ajouter a nouveau ce qu'il manque de 1 jusqu'à element.
            res += (position[&'v'] - position.get(&current_letter).unwrap())
                + (position.get(&element).unwrap()); // vérifier si erreur ici
            current_letter = element;
        } else {
            // cas classique
            res += position.get(&element).unwrap() - position.get(&current_letter).unwrap();
            current_letter = element;
        }
    }

    res
}

fn main() {
    let part1 = solve_part1(parse_input());
    println!("{}", part1);
}
