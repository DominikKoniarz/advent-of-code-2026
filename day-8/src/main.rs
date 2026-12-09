fn main() {
    let seed = "mvgwqphb";
    // let password_start = 1000000000000001350;
    let password_start = 1350;
    let password_length = 16;

    // let seed = "abcde";
    // let password_start = 4;
    // let password_length = 8;

    // let seed = "abcde";
    // let password_start = 60;
    // let password_length = 8;

    let stop = password_start + password_length;

    dbg!(stop);

    let pattern = build_password(seed, 1, stop);

    // dbg!(&pattern, pattern.len(), stop);

    let mut iter = pattern.char_indices();
    let (start_index, _) = iter.nth(password_start).unwrap();
    let (end_index, _) = iter.nth(password_length - 1).unwrap();

    let password = &pattern[start_index - 1..end_index - 1];

    // let password = &pattern[password_start - 1..password_start + password_length - 1];

    dbg!(password);

    assert_eq!("vgqwghpqwmbhpqvq", password);
}

fn build_password(seed: &str, step: usize, stop: usize) -> String {
    if seed.len() >= stop {
        return String::from(seed);
    }

    let mut seed = String::from(seed);

    let start_index: usize = step - 1;

    let cloned = seed.clone();
    let mut iter = cloned.char_indices();
    let (start_index, _) = iter.nth(start_index).unwrap();
    let (end_index, _) = iter.nth(step - 1).unwrap();

    let copied = &cloned[start_index..end_index];

    // let stop_index = start_index + step;
    // let copied = &cloned[start_index..stop_index];

    // dbg!(&copied);

    seed.extend(copied.chars().rev());

    // dbg!(&seed);

    build_password(&seed, step + 1, stop)
}
