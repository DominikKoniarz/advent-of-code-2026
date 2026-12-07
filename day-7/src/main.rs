use core::panic;
use std::{
    collections::{HashMap, HashSet, VecDeque},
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

    // let mut instructions = instructions.clone();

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

    dbg!(
        not_resolved_deps_of_not_resolved.len(),
        resolved_deps_of_not_resolved
    );

    dbg!(dependants_of_htn);

    // let found = resolved_nodes.iter().find(|n| n.loc == String::from("HTN"));

    // dbg!(found);

    // while let Some(node) = queue.pop_front() {
    //     match node {
    //         Instruction::Between { .. } => {
    //             let tree = build_tree(&instructions, node.clone());

    //             if let Some(t) = tree {
    //                 resolve_tree(t, &mut resolved_nodes);
    //             } else {
    //                 // queue.push_back(node);
    //             };
    //         }
    //         Instruction::Relative { .. } => {
    //             let tree = build_tree(&instructions, node.clone());

    //             if let Some(t) = tree {
    //                 resolve_tree(t, &mut resolved_nodes);
    //             } else {
    //                 // queue.push_back(node);
    //             };
    //         }
    //         Instruction::Exact { x, y, loc } => {
    //             resolved_nodes.insert(ExactTreeNode { loc, x, y });
    //         }
    //     };
    // }

    // dbg!(&not_resolved);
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
