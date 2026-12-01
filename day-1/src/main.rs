use std::{collections::HashMap, fs, io::Read};

fn main() {
    let mut file = fs::File::open("input.txt").unwrap();

    // key: id (from input.txt), value: count
    let mut map: HashMap<i32, i32> = HashMap::new();

    let mut buffer = String::new();
    file.read_to_string(&mut buffer).unwrap();

    let parts = buffer.split("\n");
    let collection = parts.collect::<Vec<&str>>();

    for item in collection {
        let parsed: i32 = item.parse().unwrap();

        *map.entry(parsed).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = map.iter().collect();
    // sort descending
    entries.sort_by(|a, b| b.1.cmp(a.1));

    let result = entries[0].0 * entries[1].0 * entries[2].0;

    println!("Three most common multiplied: {result}");

    let len = entries.len();
    let result = entries[len - 1].0 * entries[len - 2].0 * entries[len - 3].0;

    println!("Three least common multiplied: {result}");
}
