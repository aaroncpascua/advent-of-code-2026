use std::fs;

fn main() {
    let color_string = "roygbv";

    let color_char: Vec<char> = color_string.repeat(90000000).chars().collect();

    let program = fs::read_to_string("C:\\Programming\\adventofcode\\day2\\input.txt")
        .expect("Failed to read file");

    let characters: Vec<char> = program.chars().collect();

    let distance = step_through_me_boi(&color_char, &characters);    
    
    let program2 = fs::read_to_string("C:\\Programming\\adventofcode\\day2\\input.txt")
        .expect("Failed to read file");

    let characters2: Vec<char> = program2.trim().chars().collect();

    let new_characters = big_distance(&characters2);
    
    let distance2 = step_through_me_boi(&color_char, &new_characters);
    
    println!("Total distance travelled = {}", distance);
    println!("Total new distance travelled = {}", distance2);
    println!("{} {}", characters2.len(), new_characters.len());
}

fn step_through_me_boi(color_char: &Vec<char>, characters: &Vec<char>) -> usize {
    let mut distance = 0;
    let mut temp_start = 0;
    let mut temp_start_move = 0;
    for (i, c) in characters.iter().enumerate() {
        for j in temp_start_move..color_char.len() {
            if *c == color_char[j] {
                let dist_trav = j - temp_start;
                distance += dist_trav;
                temp_start = j;
                temp_start_move = j + 1;
                println!("color_char[{}]={}, characters[{}]={}, distance traveled={}"
                    , j
                    , color_char[j]
                    , i
                    , characters[i]
                    , dist_trav);
                break;
            }
        }
    }

    distance
}

fn big_distance(characters: &Vec<char>) -> Vec<char>{
    let algo = vec!['r', 'v', 'b', 'g', 'y', 'o'];

    let mut new_characters = vec!['r'];

    for a in algo {
        let count = characters.iter().filter(|&&c| c == a).count();
        new_characters.extend(std::iter::repeat_n(a, count));
    }

    new_characters
}