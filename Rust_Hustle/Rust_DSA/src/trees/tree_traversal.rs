/// A binary tree node for expression trees.
/// Each node holds a character (operator or operand) and optional left/right children.
#[derive(Debug)]
pub struct Node {
    pub data: char,
    pub left: Option<Box<Node>>,
    pub right: Option<Box<Node>>,
}

impl Node {
    /// Constructor for a new node with given character.
    pub fn new(data: char) -> Self {
        Node {
            data,
            left: None,
            right: None,
        }
    }
}

/// Postorder traversal: left → right → root
pub fn print_postorder(current: &Option<Box<Node>>) {
//current is an Option<Box<Node>>.
//if let Some(node) = current safely unwraps the Some case without panicking.
//If current is None (no child), the block is skipped — 
// exactly like your C++ if (!current) return;.

    if let Some(node) = current {
//	node is a borrowed reference to the inner Box<Node> 
// (because current was passed as &Option<Box<Node>>).
//	This avoids moving ownership out of current.
//	You can then safely recurse on &node.left and &node.right.
        print_postorder(&node.left);
        print_postorder(&node.right);
        print!("{} ", node.data);
    }
}

/// Inorder traversal: left → root → right
pub fn print_inorder(current: &Option<Box<Node>>) {
    if let Some(node) = current {
        print_inorder(&node.left);
        print!("{} ", node.data);
        print_inorder(&node.right);
    }
}

/// Preorder traversal: root → left → right
pub fn print_preorder(current: &Option<Box<Node>>) {
    if let Some(node) = current {
        print!("{} ", node.data);
        print_preorder(&node.left);
        print_preorder(&node.right);
    }
}

/// Builds the expression tree for (2 + 3) * (9 - 8 / 4)
/// and prints it in postorder, inorder, and preorder.
pub fn run_expression_tree_demo() {
    // Build subtree: (2 + 3)
    let mut plus = Box::new(Node::new('+'));
    plus.left = Some(Box::new(Node::new('2')));
    plus.right = Some(Box::new(Node::new('3')));

    // Build subtree: (8 / 4)
    let mut div = Box::new(Node::new('/'));
    div.left = Some(Box::new(Node::new('8')));
    div.right = Some(Box::new(Node::new('4')));

    // Build subtree: (9 - (8 / 4))
    let mut minus = Box::new(Node::new('-'));
    minus.left = Some(Box::new(Node::new('9')));
    minus.right = Some(div);

    // Build root: ((2 + 3) * (9 - 8 / 4))
    let mut multiply = Box::new(Node::new('*'));
    multiply.left = Some(plus);
    multiply.right = Some(minus);

    let root = Some(multiply);

    println!("Postorder:");
    print_postorder(&root);
    println!();

    println!("Inorder:");
    print_inorder(&root);
    println!();

    println!("Preorder:");
    print_preorder(&root);
    println!();
}