use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Copy)]
enum Button {
    Number(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

impl Button {
    fn from_input(s: &str) -> Self {
        let mut s = String::from(s.replace("[", "").replace("]", ""));

        if s.starts_with("*") {
            s.remove(0);

            let num = s.parse::<u8>().expect("(Multiply) Failed to parse as u8");

            Self::Multiply(num)
        } else if s.starts_with("/") {
            s.remove(0);

            let num = s.parse::<u8>().expect("(Divide) Failed to parse as u8");

            Self::Divide(num)
        } else if s == "oct" {
            Self::Oct
        } else if s == "bksp" {
            Self::Bksp
        } else if s.contains("->") {
            let (from, to) = s.split_once("->").expect("Failed to split");

            let from: u8 = from.parse().expect("(Replace: from) Failed to parse from");
            let to: u8 = to.parse().expect("(Replace: to) Failed to parse from");

            Self::Replace(from, to)
        } else {
            let num: u8 = s.parse().expect("(Number) Failed to parse to u8");

            Self::Number(num)
        }
    }

    fn _to_string(&self) -> String {
        match self {
            Button::Number(n) => String::from(format!("[{n}]")),
            Button::Divide(n) => String::from(format!("[/{n}]")),
            Button::Multiply(n) => String::from(format!("[*{n}]")),
            Button::Replace(a, b) => String::from(format!("[{a}]->[{b}]")),
            Button::Oct => String::from("[oct]"),
            Button::Bksp => String::from("[bksp]"),
        }
    }

    fn evaluate(&self, acc: i32) -> i32 {
        // gets new acc
        let new_acc = match self {
            Button::Number(n) => acc * 10 + (*n as i32),
            Button::Divide(n) => acc / (*n as i32),
            Button::Multiply(n) => acc * (*n as i32),
            Button::Replace(a, b) => acc
                .to_string()
                .chars()
                .map(|c| {
                    if c == char::from(b'0' + *a) {
                        char::from(b'0' + *b)
                    } else {
                        c
                    }
                })
                .collect::<String>()
                .parse()
                .unwrap(),
            Button::Oct => i32::from_str_radix(&format!("{acc:o}"), 10).unwrap(),
            Button::Bksp => acc / 10,
        };

        new_acc
        // if new_acc >= 10000 { acc } else { new_acc }
    }
}

fn main() {
    let input = String::from("[*5] [oct] [7] [0->9] [bksp] [8] [1->9] [/3] [*6]");

    let buttons: Vec<Button> = input.split(" ").map(|s| Button::from_input(s)).collect();

    let permutations = get_permutations(&buttons, 3);

    let result = get_result(&permutations);

    println!("Part 1: {result}");

    let result = part_2(&buttons);

    println!("Part 2: {result}");
}

fn get_result(permutations: &Vec<Vec<Button>>) -> i32 {
    let mut nums: HashSet<i32> = HashSet::new();

    for p in permutations {
        // println!();
        let mut acc = 0;

        for button in p {
            let new_acc = button.evaluate(acc);
            // println!("{} {}", button.to_string(), new_acc);
            acc = if new_acc >= 10000 { acc } else { new_acc }
        }

        nums.insert(acc);
        // println!();
    }

    // dbg!(&nums);

    nums.iter().sum()
}

fn get_permutations(buttons: &[Button], upper_bound: usize) -> Vec<Vec<Button>> {
    let mut permutations: Vec<Vec<Button>> = Vec::new();

    for i in 1..=upper_bound {
        let sub = permutate(&buttons, i);

        permutations.extend(sub);
    }

    permutations
}

fn permutate(buttons: &[Button], length: usize) -> Vec<Vec<Button>> {
    if length == 0 {
        return vec![vec![]];
    }

    let mut permutations: Vec<Vec<Button>> = Vec::new();

    for i in 0..buttons.len() {
        let remaining = buttons.to_vec();
        let button = remaining[i];

        for mut rest in permutate(&remaining, length - 1) {
            let mut permutation = vec![button];
            permutation.append(&mut rest);

            permutations.push(permutation);
        }
    }

    permutations
}

fn part_2(buttons: &[Button]) -> i32 {
    let mut seen = HashSet::from([0]);
    // Could be Vec as well
    let mut queue = VecDeque::from([0]);

    while let Some(acc) = queue.pop_front() {
        for button in buttons {
            let next = button.evaluate(acc);
            if next >= 10000 {
                continue;
            }
            if seen.insert(next) {
                queue.push_back(next);
            }
        }
    }

    seen.iter().sum()
}
