use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let file = File::open("input.txt").expect("failed to open input.txt");
    let lines: Vec<String> = BufReader::new(file)
        .lines()
        .collect::<Result<_, _>>()
        .expect("Failed to read the file");

    let ops: usize = lines.iter().map(|line| check_ds(line)).sum();

    println!("Part 1: {ops}");

    let line = lines.join("");
    let ops = check_ds(&line);

    println!("Part 2: {ops}");
}

fn check_ds(line: &String) -> usize {
    let len = line.chars().count();

    for d in 1..(len + 1) {
        let mut ok = true;
        let mut chars_at_pos: Vec<HashSet<char>> = (1..(d + 1)).map(|_| HashSet::new()).collect();

        for (index, char) in line.chars().enumerate() {
            if char != '?' {
                chars_at_pos[index % d].insert(char);
            }
        }

        for set in chars_at_pos {
            if set.len() > 1 {
                ok = false;
            }
        }

        if ok {
            return d;
        }
    }

    0
}
