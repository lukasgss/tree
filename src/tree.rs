#[derive(Debug)]
pub struct Tree<T> {
    root: Node<T>,
}

impl<T> Tree<T>
where
    T: std::fmt::Display,
{
    pub fn new(root: Node<T>) -> Self {
        Self { root }
    }

    pub fn add_node(&mut self, node: Node<T>) {
        let leaf_node = self.get_leaf_node();

        leaf_node.child = Some(Box::new(node));
    }

    pub fn display(&self) {
        const INDENTATION: &str = "    ";

        let mut current_node: Option<&Node<T>> = Some(&self.root);
        let mut nested_level = 0;

        while let Some(current) = current_node {
            println!("{}|—— {}", INDENTATION.repeat(nested_level), current.name);
            nested_level += 1;

            for item in &current.items {
                println!("{}| {}", INDENTATION.repeat(nested_level), item.name);
            }

            current_node = current.child.as_deref();
        }
    }

    pub fn get_leaf_node(&mut self) -> &mut Node<T> {
        let mut current_node = &mut self.root;

        while let Some(ref mut child) = current_node.child {
            current_node = child;
        }

        current_node
    }
}

#[derive(Debug)]
pub struct Item<T> {
    name: String,
    content: T,
}

impl<T> Item<T> {
    pub fn new(name: String, content: T) -> Self {
        Self { name, content }
    }
}

#[derive(Debug)]
pub struct Node<T> {
    child: Option<Box<Node<T>>>,
    name: String,
    items: Vec<Item<T>>,
}

impl<T> Node<T> {
    pub fn new(name: String, items: Option<Vec<Item<T>>>) -> Self {
        Self {
            child: None,
            name,
            items: items.unwrap_or_default(),
        }
    }

    pub fn add_child(&mut self, child: Node<T>) {
        self.child = Some(Box::new(child));
    }
}
