use std::{
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug, PartialEq)]
enum Entry {
    Hash,
    Dot,
}

impl Entry {
    fn from_char(c: char) -> Self {
        match c {
            '#' => Entry::Hash,
            '.' => Entry::Dot,
            _ => panic!("Unhandled char"),
        }
    }
}

fn get_input() -> Vec<Vec<Entry>> {
    let file = File::open("input.txt").unwrap();
    let lines = BufReader::new(file).lines();

    let mut matrix: Vec<Vec<Entry>> = Vec::new();

    for l in lines {
        let line = l.unwrap();

        matrix.push(line.chars().map(Entry::from_char).collect())
    }

    matrix
}
fn main() {
    let matrix = get_input();

    let matrix_size = matrix.len();
    let mut squares_count = 0;

    for square_size in 1..matrix_size {
        let cutoff = matrix_size - square_size;

        for i in 0..cutoff {
            for j in 0..cutoff {
                let rotations = 0..square_size;

                for rotation in rotations {
                    if [
                        &matrix[i][j + rotation],
                        &matrix[i + rotation][j + square_size],
                        &matrix[i + square_size - rotation][j],
                        &matrix[i + square_size][j + square_size - rotation],
                    ]
                    .into_iter()
                    .all(|entry| *entry == Entry::Hash)
                    {
                        // dbg!(i, i + square_size);
                        // print_found_square(matrix_size, i, i + square_size);
                        squares_count += 1;
                    }
                }
            }
        }
    }

    dbg!(squares_count);
}

fn _print_found_square(matrix_size: usize, x: usize, y: usize) {
    println!();

    for i in 0..matrix_size {
        for j in 0..matrix_size {
            if (i == x || i == y) && (j == x || j == y) {
                print!("#");
            } else {
                print!(".");
            }
        }

        println!();
    }

    println!();
}
