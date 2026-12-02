#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
enum Waypoint {
    R = 1,
    O = 2,
    Y = 3,
    G = 4,
    B = 5,
    V = 6,
}

fn get_input() -> Vec<Waypoint> {
    let input = "bgoogvbbggggbbbooovvbbggobroovrobbbbrgrbbgbgbvbbbgrvgbggvbvvrovorbgvbvbrbobvvobgbbgbgorvbgrgrgvgorbrrbroobgvgbbogvvrvvrbvoovorgovbvbbrvrrbvrvbrrbgbgbvrbggoroobbvovbgvvovvbovbvgoovbvvvovrrobobvovggbvrovvgbvovgrrovggbvggvrogorbogvoorbvvbvbovrrobbrorvgvggvrrgrogvorvorobbvrvrogovrgbobbrbbvgogogorgbbgvrvobvrvovbrvvrvoooovrrvgvgboobrgobbrbovorgbvbgbbbrbgbrorogrobobgbogvvrrovrrgrorvbrobgbvvoorbggbgrbvgbobovgbgrgbrgborroggorbogogvovgbrbrrroobovorobgorooggbgvorggrbbbboooovrbbrvbggbvrbbvovgobbbvvoovorbrgvrogbovvrbvbgbgvgvgbrobbgooogbrggorbrgbrgobbogvbgbgbbvobbgvbgrorgrogbvorborbrvgvobrbvoovbvvbvvrrgbgrvvbrbbobbvgvoororooooborrbbbgvovogogrgorbobrbggvoorgrovvogrrrbrgbvbrboobvobovvrrvbbvrvovbgrgvvbvvggovrobogvggobbvvbogbbvbvrvvbvvvogbbvorgggbgrrgvrrrbvogrbrbgggobvbgvgbbbbgborooobbrbrvobbbrgboorbrvvobvbrvovovrborvobbborbrobrrbgvvobooogbvbvovrvbvvbrvgvbbobovvvorbrrvvgrobvgbboogrbrbovgrovbrgbbggvgooovbrogogrgbbvogvggobogrgrrvvvbvbvbgobggvbbgrvbvrrorbgvvgogrbovogrorrgvrrvobbgvobbbvovrbbvggrobovvbbrvvgrrbgobbbgrrbgrgobbgrvgoborogvbgvgboogbbvovrgvbrorobbvvbvvoorvbbgvvborb";

    let mut vec: Vec<Waypoint> = Vec::new();

    for char in input.chars() {
        if char == 'r' {
            vec.push(Waypoint::R)
        } else if char == 'o' {
            vec.push(Waypoint::O)
        } else if char == 'y' {
            vec.push(Waypoint::Y)
        } else if char == 'g' {
            vec.push(Waypoint::G)
        } else if char == 'b' {
            vec.push(Waypoint::B)
        } else if char == 'v' {
            vec.push(Waypoint::V)
        } else {
            panic!("unhandled char")
        }
    }

    vec
}

fn get_distance(current_position: &Waypoint, travel_to: &Waypoint) -> u32 {
    let result = if travel_to == current_position {
        6
    } else if travel_to > current_position {
        *travel_to as u32 - *current_position as u32
    } else {
        6 - (*current_position as u32 - *travel_to as u32)
    };

    result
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

fn main() {
    let input = get_input();

    // PART 1
    let whole_distance = get_whole_distance(&input);

    println!("(PART 1) Distance {whole_distance}");
    // PART 1 END

    // PART 2
    let mut rearranged: Vec<Waypoint> = Vec::new();

    for n in 0..6 {
        let waypoint = if n == 0 {
            Waypoint::R
        } else if n == 1 {
            Waypoint::V
        } else if n == 2 {
            Waypoint::B
        } else if n == 3 {
            Waypoint::G
        } else if n == 4 {
            Waypoint::Y
        } else {
            Waypoint::O
        };

        for item in &input {
            if waypoint == *item {
                rearranged.push(*item)
            }
        }
    }

    let whole_distance = get_whole_distance(&rearranged);

    println!("(PART 2) Distance {whole_distance}");
}
