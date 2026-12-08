use core::panic;
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
};

const SHOVEL: &str = "SHOVEL";
const X: &str = "X";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Instruction {
    Exact {
        loc: String,
        x: i32,
        y: i32,
    },
    Relative {
        loc: String,
        x: i32,
        y: i32,
        from: String,
    },
    Between {
        loc: String,
        a: String,
        b: String,
    },
}

struct Exact {
    x: i32,
    y: i32,
}

impl Instruction {
    fn from_string(str: &String) -> Self {
        if str.contains("at") {
            let splitted: Vec<&str> = str.split(" ").collect();

            if splitted.len() != 4 {
                panic!("Invalid items count while parsing \"at\" pattern");
            }

            let loc = splitted[0];
            let (x, y) = splitted[3].split_once(",").unwrap();

            let x: i32 = x.parse().expect("Cannot parse x to i32");
            let y: i32 = y.parse().expect("Cannot parse y to i32");

            Self::Exact {
                loc: String::from(loc),
                x,
                y,
            }
        } else if str.contains("from") {
            let splitted: Vec<&str> = str.split(" ").collect();

            if splitted.len() != 5 {
                panic!("Invalid items count while parsing \"from\" pattern");
            }

            let loc = splitted[0];
            let (x, y) = splitted[2].split_once(",").unwrap();
            let from_loc = splitted[4];

            let x: i32 = x.parse().expect("Cannot parse x to i32");
            let y: i32 = y.parse().expect("Cannot parse y to i32");

            Self::Relative {
                loc: String::from(loc),
                x,
                y,
                from: String::from(from_loc),
            }
        } else if str.contains("between") {
            let splitted: Vec<&str> = str.split(" ").collect();

            if splitted.len() != 6 {
                panic!("Invalid items count while parsing \"between\" pattern");
            }

            let loc = splitted[0];
            let a = splitted[3];
            let b = splitted[5];

            Self::Between {
                loc: String::from(loc),
                a: String::from(a),
                b: String::from(b),
            }
        } else {
            panic!("Failed to build Instruction. Unknown pattern");
        }
    }

    fn get_loc(&self) -> String {
        match self {
            Instruction::Between { loc, a: _, b: _ } => loc.clone(),
            Instruction::Exact { loc, x: _, y: _ } => loc.clone(),
            Instruction::Relative {
                loc,
                x: _,
                y: _,
                from: _,
            } => loc.clone(),
        }
    }
}

#[derive(Debug, Clone)]
enum TreeNode {
    Exact {
        loc: String,
        x: i32,
        y: i32,
    },
    Relative {
        loc: String,
        x: i32,
        y: i32,
        from: Box<TreeNode>,
    },
    Between {
        loc: String,
        a: Box<TreeNode>,
        b: Box<TreeNode>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ExactTreeNode {
    loc: String,
    x: i32,
    y: i32,
}

#[derive(Debug, Clone)]
struct BetweenWithOneUnresolved {
    between: String,
    between_x: i32,
    between_y: i32,
    unresolved: String,
    resolved: String,
    resolved_x: i32,
    resolved_y: i32,
}

fn main() {
    let file = File::open("input.txt").unwrap();
    let lines = BufReader::new(file).lines();

    let mut instructions: HashMap<String, HashSet<Instruction>> = HashMap::new();

    for line in lines {
        let line = line.unwrap();

        let i = Instruction::from_string(&line);
        instructions
            .entry(i.get_loc())
            .or_insert(HashSet::from([i.clone()]))
            .extend(HashSet::from([i.clone()]));
    }

    // dbg!(&instructions);

    let shovel = instructions.get(SHOVEL).unwrap().clone();

    for instruction in shovel {
        let tree = build_tree(&instructions, instruction.clone());

        if let Some(t) = tree {
            let shovel_position = walk_tree(t);

            println!("Part 1: {},{}", shovel_position.x, shovel_position.y);

            assert_eq!(shovel_position.x, 17193);
            assert_eq!(shovel_position.y, 13857);
        } else {
            panic!("Tree is expected for the SHOVEL");
        }
    }

    let mut resolved_nodes = HashSet::new();
    let mut not_resolved = HashSet::new();

    for (_, ins) in &instructions {
        for instruction in ins {
            let tree = build_tree(&instructions, instruction.clone());

            if let Some(t) = tree {
                resolve_tree(t, &mut resolved_nodes);
            } else {
                not_resolved.insert(instruction.clone());
            }
        }
    }

    dbg!(resolved_nodes.len(), not_resolved.len());

    // let mut queue: VecDeque<Instruction> = not_resolved.clone().into_iter().collect();

    for r in &resolved_nodes {
        instructions
            .entry(r.loc.clone())
            .or_default()
            .insert(Instruction::Exact {
                loc: r.loc.clone(),
                x: r.x,
                y: r.y,
            });
    }

    // let x = instructions.get(X).unwrap().clone();

    // for instruction in x {
    //     let tree = build_tree(&instructions, instruction.clone());

    //     if let Some(t) = tree {
    //         let shovel_position = walk_tree(t);

    //         println!("Part 2: {},{}", shovel_position.x, shovel_position.y);
    //     } else {
    //         panic!("Tree is expected for the X");
    //     }
    // }

    let resolved_locs: HashSet<&str> = resolved_nodes.iter().map(|n| n.loc.as_str()).collect();
    let mut not_resolved_deps_of_not_resolved = HashSet::new();
    let mut resolved_deps_of_not_resolved = HashSet::new();

    let mut dependants_of_htn = HashSet::new();

    for r in &not_resolved {
        let mut keep = |name: &String| {
            if !resolved_locs.contains(name.as_str()) {
                not_resolved_deps_of_not_resolved.insert(name.clone());
            } else {
                resolved_deps_of_not_resolved.insert(name.clone());

                if name.as_str() == String::from("HTN") {
                    dependants_of_htn.insert(r.clone());
                }
            }
        };

        match r {
            Instruction::Between { a, b, .. } => {
                keep(a);
                keep(b);
            }
            Instruction::Relative { from, .. } => keep(from),
            Instruction::Exact { .. } => (),
        }
    }

    // let resolved_but_not_on_the_left = resolved_nodes
    //     .iter()
    //     .find(|n| !instructions.contains_key(&n.loc));

    // dbg!(resolved_but_not_on_the_left);

    let mut betweens_with_one_unresolved =
        find_betweens_with_one_unresolved(&instructions, &resolved_locs, &resolved_nodes);

    dbg!(betweens_with_one_unresolved.len());

    drop(resolved_locs);

    let mut i = 0;
    while i < betweens_with_one_unresolved.len() {
        let b = betweens_with_one_unresolved[i].clone();
        i += 1;

        let new_resolved_x = 2 * b.between_x - b.resolved_x;
        let new_resolved_y = 2 * b.between_y - b.resolved_y;

        resolved_nodes.insert(ExactTreeNode {
            loc: b.unresolved.clone(),
            x: new_resolved_x,
            y: new_resolved_y,
        });

        let resolved_locs: HashSet<&str> = resolved_nodes.iter().map(|n| n.loc.as_str()).collect();
        let new_betweens_with_one_unresolved =
            find_betweens_with_one_unresolved(&instructions, &resolved_locs, &resolved_nodes);

        for candidate in new_betweens_with_one_unresolved {
            let already_queued = betweens_with_one_unresolved.iter().any(|existing| {
                existing.between == candidate.between && existing.unresolved == candidate.unresolved
            });

            if !already_queued {
                betweens_with_one_unresolved.push(candidate);
            }
        }
    }

    dbg!(resolved_nodes.len());

    let (x, y) = solve_position(&instructions, X);
    println!("Part 2: {x},{y}");
}

fn solve_position(
    instructions: &HashMap<String, HashSet<Instruction>>,
    target: &str,
) -> (i32, i32) {
    let mut neighbors: HashMap<String, Vec<String>> = HashMap::new();
    let mut link = |neighbors: &mut HashMap<String, Vec<String>>, a: &str, b: &str| {
        neighbors.entry(a.to_string()).or_default().push(b.to_string());
        neighbors.entry(b.to_string()).or_default().push(a.to_string());
    };

    for instruction in instructions.values().flatten() {
        match instruction {
            Instruction::Relative { loc, from, .. } => link(&mut neighbors, loc, from),
            Instruction::Between { loc, a, b } => {
                link(&mut neighbors, loc, a);
                link(&mut neighbors, loc, b);
            }
            Instruction::Exact { loc, .. } => {
                neighbors.entry(loc.clone()).or_default();
            }
        }
    }

    let mut component = Vec::new();
    let mut index = HashMap::new();
    let mut queue = vec![target.to_string()];
    let mut head = 0;

    while head < queue.len() {
        let name = queue[head].clone();
        head += 1;

        if index.contains_key(&name) {
            continue;
        }

        index.insert(name.clone(), component.len());
        component.push(name.clone());

        if let Some(next) = neighbors.get(&name) {
            queue.extend(next.iter().cloned());
        }
    }

    let x = solve_axis(instructions, &component, &index, target, true);
    let y = solve_axis(instructions, &component, &index, target, false);
    (x, y)
}

fn solve_axis(
    instructions: &HashMap<String, HashSet<Instruction>>,
    component: &[String],
    index: &HashMap<String, usize>,
    target: &str,
    axis_x: bool,
) -> i32 {
    let n = component.len();
    let mut rows = Vec::new();

    for instruction in instructions.values().flatten() {
        let mut row = vec![0i128; n + 1];

        match instruction {
            Instruction::Exact { loc, x, y } => {
                let Some(&i) = index.get(loc) else { continue };
                row[i] = 1;
                row[n] = if axis_x { *x } else { *y } as i128;
            }
            Instruction::Relative { loc, x, y, from } => {
                let (Some(&loc_i), Some(&from_i)) = (index.get(loc), index.get(from)) else {
                    continue;
                };
                row[loc_i] = 1;
                row[from_i] -= 1;
                row[n] = if axis_x { *x } else { *y } as i128;
            }
            Instruction::Between { loc, a, b } => {
                let (Some(&loc_i), Some(&a_i), Some(&b_i)) =
                    (index.get(loc), index.get(a), index.get(b))
                else {
                    continue;
                };
                row[loc_i] = 2;
                row[a_i] -= 1;
                row[b_i] -= 1;
            }
        }

        normalize(&mut row);
        if row.iter().any(|coeff| *coeff != 0) {
            rows.push(row);
        }
    }

    let mut used = vec![false; rows.len()];

    for col in 0..n {
        let Some(pivot_at) = rows
            .iter()
            .enumerate()
            .find(|(r, row)| !used[*r] && row[col] != 0)
            .map(|(r, _)| r)
        else {
            continue;
        };
        used[pivot_at] = true;

        let pivot_row = rows[pivot_at].clone();
        let pivot = pivot_row[col];

        for r in 0..rows.len() {
            if r == pivot_at || rows[r][col] == 0 {
                continue;
            }

            let factor = rows[r][col];
            for c in 0..=n {
                rows[r][c] = pivot * rows[r][c] - factor * pivot_row[c];
            }
            normalize(&mut rows[r]);
        }
    }

    let target_i = index[target];
    rows.iter()
        .find_map(|row| {
            let terms: Vec<usize> = (0..n).filter(|col| row[*col] != 0).collect();
            if terms == [target_i] && row[n] % row[target_i] == 0 {
                Some((row[n] / row[target_i]) as i32)
            } else {
                None
            }
        })
        .expect("target coordinate was not determined")
}

fn normalize(row: &mut [i128]) {
    let mut divisor = 0i128;
    for coeff in row.iter() {
        divisor = gcd(divisor, coeff.abs());
    }

    if divisor > 1 {
        for coeff in row {
            *coeff /= divisor;
        }
    }
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let rest = a % b;
        a = b;
        b = rest;
    }
    a
}

fn build_tree(
    instructions: &HashMap<String, HashSet<Instruction>>,
    i: Instruction,
) -> Option<TreeNode> {
    match i {
        Instruction::Between { a, b, loc } => {
            let a = instructions
                .get(&a)?
                .iter()
                .find_map(|i| build_tree(instructions, i.clone()))?;
            let b = instructions
                .get(&b)?
                .iter()
                .find_map(|i| build_tree(instructions, i.clone()))?;

            Some(TreeNode::Between {
                loc,
                a: Box::new(a),
                b: Box::new(b),
            })
        }
        Instruction::Exact { x, y, loc } => Some(TreeNode::Exact { loc, x, y }),
        Instruction::Relative { from, x, y, loc } => {
            let from = instructions
                .get(&from)?
                .iter()
                .find_map(|i| build_tree(instructions, i.clone()))?;

            Some(TreeNode::Relative {
                loc,
                x,
                y,
                from: Box::new(from),
            })
        }
    }
}

fn walk_tree(tree_node: TreeNode) -> Exact {
    match tree_node {
        TreeNode::Between { a, b, .. } => {
            let exact1 = walk_tree(*a);
            let exact2 = walk_tree(*b);

            let x = (exact1.x + exact2.x) / 2;
            let y = (exact1.y + exact2.y) / 2;

            Exact { x, y }
        }
        TreeNode::Relative { x, y, from, .. } => {
            let exact = walk_tree(*from);

            Exact {
                x: exact.x + x,
                y: exact.y + y,
            }
        }
        TreeNode::Exact { x, y, .. } => Exact { x, y },
    }
}

fn resolve_tree(tree_node: TreeNode, resolved_nodes: &mut HashSet<ExactTreeNode>) -> ExactTreeNode {
    let exact = match tree_node {
        TreeNode::Between { a, b, loc } => {
            let exact1 = resolve_tree(*a, resolved_nodes);
            let exact2 = resolve_tree(*b, resolved_nodes);

            let x = (exact1.x + exact2.x) / 2;
            let y = (exact1.y + exact2.y) / 2;

            ExactTreeNode { loc, x, y }
        }
        TreeNode::Relative { x, y, from, loc } => {
            let exact = resolve_tree(*from, resolved_nodes);

            ExactTreeNode {
                loc,
                x: exact.x + x,
                y: exact.y + y,
            }
        }
        TreeNode::Exact { x, y, loc } => ExactTreeNode { loc, x, y },
    };

    resolved_nodes.insert(exact.clone());

    exact
}

fn find_betweens_with_one_unresolved(
    instructions: &HashMap<String, HashSet<Instruction>>,
    resolved_locs: &HashSet<&str>,
    resolved_nodes: &HashSet<ExactTreeNode>,
) -> Vec<BetweenWithOneUnresolved> {
    instructions
        .values()
        .flatten()
        .filter_map(|instruction| {
            let Instruction::Between { loc, a, b } = instruction else {
                return None;
            };

            if !resolved_locs.contains(loc.as_str()) {
                return None;
            }

            let a_resolved = resolved_locs.contains(a.as_str());
            let b_resolved = resolved_locs.contains(b.as_str());

            if a_resolved == b_resolved {
                return None;
            }

            let between = resolved_nodes.iter().find(|n| n.loc == *loc)?;
            let (resolved_end, unresolved) = if a_resolved { (a, b) } else { (b, a) };
            let resolved_end = resolved_nodes.iter().find(|n| n.loc == *resolved_end)?;

            Some(BetweenWithOneUnresolved {
                between: loc.clone(),
                between_x: between.x,
                between_y: between.y,
                unresolved: unresolved.clone(),
                resolved: resolved_end.loc.clone(),
                resolved_x: resolved_end.x,
                resolved_y: resolved_end.y,
            })
        })
        .collect()
}
