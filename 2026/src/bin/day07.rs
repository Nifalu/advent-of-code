use std::collections::HashMap;
use std::fmt;

fn main() {
    const INPUT: &str = include_str!("../../inputs/day07.txt");
    println!("\nPart 1: {:?}", part1(INPUT));
    println!("Part 2: {:?}", part2(INPUT));
}

#[derive(Default)]
struct Node {
    name: String, // only for printing
    visited: bool,
    offsets: Vec<(usize, isize, isize)>, // Node ID, x, y
    pos: Option<(usize, usize)>,
    parent: Option<usize>,
    children: Option<(usize, usize)>,
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.pos.is_some() {
            return write!(f, "{} is at {:?}", self.name, self.pos.unwrap())
        }

        if !self.offsets.is_empty() {
            return write!(f, "{} has offsets to {:?}", self.name, self.offsets)
        }

        if self.children.is_none() {
            return write!(f, "{} is likely a child and we have to compute its position based of its parent and the other child", self.name);
        }

        write!(f, "{} is between two nodes", self.name)
    }
}

#[derive(Default)]
struct Tree {
    nodes: Vec<Node>,
    index: HashMap<String, usize>,
}

impl Tree {
    fn get_or_create(&mut self, id: &str) -> usize {
        if let Some(&i) = self.index.get(id) {
            return i;
        }
        let i = self.nodes.len();
        self.nodes.push(Node::default());
        self.index.insert(id.to_owned(), i);
        self.nodes[i].name = id.to_owned();
        i
    }

    fn get_id(&self, id: &str) -> usize {
        *self.index.get(id).unwrap()
    }

    fn define (&mut self, id: usize, x: usize, y: usize) {
        self.nodes[id].pos = Some((x,y));
    }

    fn offset(&mut self, root_id: usize, offset_id: usize, ax: isize, ay: isize) {
        self.nodes[root_id].offsets.push((offset_id, ax,ay));
        self.nodes[offset_id].offsets.push((root_id, ay,ax));
    }

    fn link(&mut self, parent: usize, children: Option<(usize, usize)>) {
        self.nodes[parent].children = children;
        if children.is_some() {
            self.nodes[children.unwrap().0].parent = Some(parent);
            self.nodes[children.unwrap().1].parent = Some(parent);
        }
    }

    fn resolve(&mut self, target: usize) -> Option<(usize, usize)> {
        let name = self.nodes[target].name.clone();

        if self.nodes[target].visited {
            //println!("{} already visited. Dead End", name);
            return None;
        }

        //println!("Resolving node {}", name);
        self.nodes[target].visited = true;


        // CASE I: The node has exact coordinates.
        if self.nodes[target].pos.is_some(){
            //println!("{} is at {:?}", name, self.nodes[target].pos.unwrap());
            return Some(self.nodes[target].pos.unwrap());
        }

        // CASE II: The node is offset to some other node or vice versa. Check if we can resolve any.
        for (offset_id, dx, dy) in self.nodes[target].offsets.clone() {
            if let Some(pos) = self.resolve(offset_id) {
                let x = (pos.0 as isize + dx) as usize;
                let y = (pos.1 as isize + dy) as usize;
                let child = &self.nodes[offset_id];
                //println!("{} is at ({},{}) after applying the offset ({},{}) from {}", name, x, y, dx, dy, child.name);
                return Some((x, y));
            }
        }

        // Case III: The node is in the middle of two other (children) nodes. Try to resolve both and compute the middle
        if self.nodes[target].children.is_some() {
            let (child1_id, child2_id) = self.nodes[target].children.unwrap();
            if let Some(pos1) = self.resolve(child1_id)
                && let Some(pos2) = self.resolve(child2_id) {
                let x = (pos1.0 + pos2.0) / 2;
                let y = (pos1.1 + pos2.1) / 2;

                let child1 = &self.nodes[child1_id];
                let child2 = &self.nodes[child2_id];
                //println!("{} is between {} ({:?}) and {} ({:?}) which is ({},{})", name, child1.name, pos1, child2.name, pos2, x, y);
                return Some((x, y));
            }
        }

        // CASE IV: The node itself is a child of some other node.
        // If we know the parent and the second child, we can compute this node's location
        // because we know the parent is in the middle between this one and the other child.
        if self.nodes[target].parent.is_some() {
            let parent_id = self.nodes[target].parent.unwrap();
            if let Some(parent_pos) = self.resolve(parent_id) {
                // resolve the other child (need to figure out which of the two childs we are)
                let (left, right) = self.nodes[parent_id].children.unwrap();
                let child_id = if left == target { right } else { left };

                if let Some(child_pos) = self.resolve(child_id) {
                    // POS = B - (B - A)
                    let x = parent_pos.0 - (child_pos.0 - parent_pos.0);
                    let y = parent_pos.1 - (child_pos.1 - parent_pos.1);

                    //println!("{} is one child of {}", name, self.nodes[parent_id].name);
                    return Some((x, y))
                }
            }
        }

        // I don't know any more cases...
        None
    }
}


fn build_tree(input: &str) -> Tree {
    let mut tree = Tree::default();

    for line in input.lines() {

        let mut splits = line.split([' ', ',']);
        let location = tree.get_or_create(splits.next().unwrap());

        let third = splits.nth(1).unwrap(); // 0 was already consumed, this is the third element

        match third {
            // CASE I: exact location
            "at" => {
                let x: usize = splits.next().unwrap().parse().unwrap();
                let y: usize = splits.next().unwrap().parse().unwrap();
                tree.define(location, x, y);
            },
            // CASE II: between two other
            "between" => {
                let child1: usize = tree.get_or_create(splits.next().unwrap());
                let child2: usize = tree.get_or_create(splits.nth(1).unwrap()); // skip the 'and'
                tree.link(location, Some((child1, child2)));
            }
            // CASE III: offset to another
            &_ => {
                // offsets
                let ax: isize = third.parse().unwrap();
                let ay: isize = splits.next().unwrap().parse().unwrap();
                let other_location = tree.get_or_create(splits.nth(1).unwrap());
                tree.offset(location, other_location, ax, ay);
                // tree.link(location, (Some(other_location), None))
            }
        }
    }
    tree
}


fn part1(input: &str) -> (usize, usize) {
    let mut tree = build_tree(input);
    let shovel_id = tree.get_id("SHOVEL");
    let shovel_node = &tree.nodes[shovel_id];
    let child1 = &tree.nodes[shovel_node.children.unwrap().0];
    let child2 = &tree.nodes[shovel_node.children.unwrap().1];
    //println!("{} is between {} and {}", shovel_node.name, child1.name, child2.name);
    tree.resolve(shovel_id).unwrap_or((0, 0))
}


fn part2(input: &str) -> (usize, usize) {
    let mut tree = build_tree(input);

    let qk_id = tree.get_id("QK");
    let node = &tree.nodes[qk_id];
    //println!("{}", node);

    //println!("asdasd");
    let x_id = tree.get_id("X");
    tree.resolve(x_id).unwrap_or((0, 0))
}


#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part1() {
        assert_eq!(part1(TEST_INPUT), (10185,13797));
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(TEST_INPUT), (0,0));
    }
}