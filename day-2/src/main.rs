const RING: u32 = 6;

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
enum Waypoint {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

impl Waypoint {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Waypoint::R,
            'o' => Waypoint::O,
            'y' => Waypoint::Y,
            'g' => Waypoint::G,
            'b' => Waypoint::B,
            'v' => Waypoint::V,
            _ => panic!("Unhandled char"),
        }
    }
}

const PART2_ORDER: [Waypoint; 6] = [
    Waypoint::R,
    Waypoint::V,
    Waypoint::B,
    Waypoint::G,
    Waypoint::Y,
    Waypoint::O,
];

fn get_input() -> Vec<Waypoint> {
    let input = "bgoogvbbggggbbbooovvbbggobroovrobbbbrgrbbgbgbvbbbgrvgbggvbvvrovorbgvbvbrbobvvobgbbgbgorvbgrgrgvgorbrrbroobgvgbbogvvrvvrbvoovorgovbvbbrvrrbvrvbrrbgbgbvrbggoroobbvovbgvvovvbovbvgoovbvvvovrrobobvovggbvrovvgbvovgrrovggbvggvrogorbogvoorbvvbvbovrrobbrorvgvggvrrgrogvorvorobbvrvrogovrgbobbrbbvgogogorgbbgvrvobvrvovbrvvrvoooovrrvgvgboobrgobbrbovorgbvbgbbbrbgbrorogrobobgbogvvrrovrrgrorvbrobgbvvoorbggbgrbvgbobovgbgrgbrgborroggorbogogvovgbrbrrroobovorobgorooggbgvorggrbbbboooovrbbrvbggbvrbbvovgobbbvvoovorbrgvrogbovvrbvbgbgvgvgbrobbgooogbrggorbrgbrgobbogvbgbgbbvobbgvbgrorgrogbvorborbrvgvobrbvoovbvvbvvrrgbgrvvbrbbobbvgvoororooooborrbbbgvovogogrgorbobrbggvoorgrovvogrrrbrgbvbrboobvobovvrrvbbvrvovbgrgvvbvvggovrobogvggobbvvbogbbvbvrvvbvvvogbbvorgggbgrrgvrrrbvogrbrbgggobvbgvgbbbbgborooobbrbrvobbbrgboorbrvvobvbrvovovrborvobbborbrobrrbgvvobooogbvbvovrvbvvbrvgvbbobovvvorbrrvvgrobvgbboogrbrbovgrovbrgbbggvgooovbrogogrgbbvogvggobogrgrrvvvbvbvbgobggvbbgrvbvrrorbgvvgogrbovogrorrgvrrvobbgvobbbvovrbbvggrobovvbbrvvgrrbgobbbgrrbgrgobbgrvgoborogvbgvgboogbbvovrgvbrorobbvvbvvoorvbbgvvborb";

    input.chars().map(Waypoint::from_char).collect()
}

fn get_distance(from: &Waypoint, to: &Waypoint) -> u32 {
    let diff = (*to as u32 + RING - *from as u32) % RING;

    if diff == 0 { RING } else { diff }
}

fn get_whole_distance(input: &Vec<Waypoint>) -> u32 {
    let mut current_waypoint = Waypoint::R;
    let mut whole_distance = 0;

    for item in input {
        let distance = get_distance(&current_waypoint, &item);

        whole_distance += distance;
        current_waypoint = item.clone();
    }

    return whole_distance;
}

fn part_2(input: &[Waypoint]) -> u32 {
    let mut counts = [0u32; RING as usize];

    for item in input {
        counts[*item as usize] += 1;
    }

    let mut total = 0;
    let mut current_waypoint = Waypoint::R;

    for waypoint in PART2_ORDER {
        let count = counts[waypoint as usize];
        if count == 0 {
            continue;
        }

        // first visit
        total += get_distance(&current_waypoint, &waypoint);

        // later visits multiplied by 6 (full laps)
        total += RING * (count - 1);
        current_waypoint = waypoint;
    }

    total
}

fn main() {
    let input = get_input();

    // PART 1
    let whole_distance = get_whole_distance(&input);

    println!("(PART 1) Distance {whole_distance}");
    // PART 1 END

    // PART 2
    let whole_distance = part_2(&input);

    println!("(PART 2) Distance {whole_distance}");
    // PART 2 END
}
