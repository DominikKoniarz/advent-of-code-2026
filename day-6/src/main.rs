use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader, Write},
};

fn main() {
    let mut graph: HashMap<i32, HashSet<i32>> = HashMap::new();

    let file = File::open("input.txt").unwrap();
    let lines = BufReader::new(file).lines();

    for line in lines {
        let line = line.unwrap();

        let (node, neighbors) = line.split_once("-").unwrap();

        let node: i32 = node.parse().expect("Failed to parse node");
        let neighbors = neighbors
            .split(",")
            .collect::<Vec<&str>>()
            .iter()
            .map(|n| n.parse().unwrap())
            .collect::<HashSet<i32>>();

        graph.entry(node).or_default().extend(&neighbors);

        for n in neighbors {
            graph.entry(n).or_default().insert(node);
        }
    }

    let corners: Vec<i32> = get_corners(&graph);

    // println!("{corner}");
    // dbg!(neighbors);

    // Vec, HashMap for each corner, HashMap<node, distance>
    let from_corners: Vec<HashMap<i32, i32>> = corners
        .iter()
        .map(|corner| distances_from(&graph, *corner))
        .collect();

    for node in graph.keys() {
        let first = from_corners[0][node];
        let same = from_corners
            .iter()
            .all(|distances| distances[node] == first);

        if same {
            println!("Part1: {node}");
            break;
        }
    }

    // for c in &corners {
    //     let result = bfs(&graph, *c, 1).unwrap();

    //     println!("{result}");
    // }

    // for c in &corners {
    //     let result = bfs(&graph, *c, 2026).unwrap();

    //     println!("{result}");
    // }

    dbg!(corners);

    let grid = build_grid(&graph);

    let mut out = File::create("grid.txt").unwrap();
    for row in &grid {
        for (col, node) in row.iter().enumerate() {
            if col > 0 {
                write!(out, " ").unwrap();
            }
            write!(out, "{node:4}").unwrap();
        }
        writeln!(out).unwrap();
    }

    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.

    let position = find_node_position(&grid, 1).unwrap();
    let searched_for = (47, 30);
    dbg!(
        position,
        searched_for.0 - position.0,
        searched_for.1 - position.1
    );

    let position = find_node_position(&grid, 2).unwrap();
    let searched_for = (29, 59);
    dbg!(
        position,
        searched_for.0 - position.0,
        searched_for.1 - position.1
    );

    let position = find_node_position(&grid, 3).unwrap();
    let searched_for = (56, 35);
    dbg!(
        position,
        searched_for.0 - position.0,
        searched_for.1 - position.1
    );

    let x = searched_for.0 - position.0;
    let y = searched_for.1 - position.1;

    let position = find_node_position(&grid, 2026).unwrap();

    // It seams that sorting corners ASC and then using them to build a grid makes it work
    println!("{} {}", position.0 + x, position.1 + y);
}

fn distances_from(graph: &HashMap<i32, HashSet<i32>>, start: i32) -> HashMap<i32, i32> {
    let mut distance = HashMap::new();
    let mut queue = VecDeque::from([start]);
    distance.insert(start, 0);

    while let Some(node) = queue.pop_front() {
        let current = distance[&node];

        for neighbor in &graph[&node] {
            if distance.contains_key(neighbor) {
                continue;
            }

            distance.insert(*neighbor, current + 1);
            queue.push_back(*neighbor);
        }
    }

    distance
}

fn _bfs(graph: &HashMap<i32, HashSet<i32>>, from: i32, to: i32) -> Option<i32> {
    let mut visited = HashMap::new();
    let mut queue = VecDeque::from([from]);

    while let Some(node) = queue.pop_front() {
        let current_node_distance = *visited.entry(node).or_insert(0);

        if node == to {
            return Some(current_node_distance);
        }

        let neighbors = graph.get(&node).unwrap();

        for n in neighbors {
            if visited.contains_key(n) {
                continue;
            }

            queue.push_back(*n);
            visited.insert(*n, current_node_distance + 1);
        }
    }

    None
}

fn get_corners(graph: &HashMap<i32, HashSet<i32>>) -> Vec<i32> {
    let mut vec = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(node, _)| *node)
        .collect::<Vec<i32>>();

    vec.sort_by(|a, b| a.cmp(b));

    vec
}

fn build_grid(graph: &HashMap<i32, HashSet<i32>>) -> Vec<Vec<i32>> {
    let corners: Vec<i32> = get_corners(graph);

    let nodes_count = graph.keys().len() as f32;
    let sqrt = f32::sqrt(nodes_count) as usize;

    let mut grid: Vec<Vec<i32>> = vec![vec![0; sqrt]; sqrt];

    let mut visited: HashSet<i32> = HashSet::new();
    let mut queue = VecDeque::from([*corners.first().unwrap()]);

    'fill: for i in 0..sqrt {
        for j in 0..sqrt {
            let Some(node) = queue.pop_front() else {
                break 'fill;
            };

            grid[i][j] = node;
            visited.insert(node);

            let mut neighbors = graph
                .get(&node)
                .unwrap()
                .iter()
                .copied()
                .filter(|n| !visited.contains(n))
                .collect::<Vec<i32>>();

            neighbors.sort();

            // Smallest id seeds the first row. After that, the next cell in the
            // row is the unvisited neighbor that does not touch the cell below
            // the one on the left. Later rows already have that neighbor queued.
            let next_in_row = if i == 0 && j == 0 {
                neighbors.first().copied()
            } else if i == 0 && j + 1 < sqrt {
                let left = grid[0][j - 1];
                let below_left = graph[&left]
                    .iter()
                    .copied()
                    .find(|n| *n != node && (j == 1 || *n != grid[0][j - 2]))
                    .unwrap();
                neighbors
                    .iter()
                    .copied()
                    .find(|n| !graph[&below_left].contains(n))
            } else {
                None
            };

            if let Some(next) = next_in_row {
                queue.push_front(next);
                visited.insert(next);
            }

            for n in neighbors {
                if Some(n) == next_in_row {
                    continue;
                }
                queue.push_back(n);
                visited.insert(n);
            }
        }
    }

    grid
}

fn find_node_position(grid: &Vec<Vec<i32>>, node: i32) -> Option<(i32, i32)> {
    for (i, row) in grid.iter().enumerate() {
        for (j, n) in row.iter().enumerate() {
            if node == *n {
                return Some((i as i32, j as i32));
            }
        }
    }

    None
}
