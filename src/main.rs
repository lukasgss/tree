use crate::tree::{Item, Node, Tree};

mod tree;

fn main() {
    let items: Vec<Item<i32>> = vec![
        Item::new(String::from("name"), 5),
        Item::new(String::from("no way m8"), 22),
    ];

    let mut tree = Tree::new(Node::new(String::from("folders"), Some(items)));

    let node_items: Vec<Item<i32>> = vec![
        Item::new(String::from("item"), 12),
        Item::new(String::from("LOL"), 15),
    ];

    tree.add_node(Node::new(String::from("another node"), Some(node_items)));
    tree.display();

    let leaf = tree.get_leaf_node();
    let items = vec![Item::new(String::from("test"), 12)];
    leaf.add_child(Node::new(String::from("random node"), Some(items)));

    tree.display();
}
