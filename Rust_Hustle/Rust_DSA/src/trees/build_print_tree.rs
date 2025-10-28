/// A simple binary tree node.
/// Each node holds an integer value and optional left/right children.
/// We use `Option<Box<Node>>` to represent nullable child pointers safely.
#[derive(Debug)]
pub struct Node {
    pub data: i32,

    // `Option<Box<Node>>` means:
    // - `Box<Node>`: heap-allocated child node (like `new Node()` in C++).
    // - `Option`: allows the child to be absent (`None`) or present (`Some(Box<Node>)`).
    pub left: Option<Box<Node>>,
    pub right: Option<Box<Node>>,
}

impl Node {
    /// Constructor for a new node with given data.
    /// Returns a `Node` with no children (`None` for left and right).
    pub fn new(data: i32) -> Self {
        Node {
            data,
            left: None,
            right: None,
        }
    }
}

/// Builds a manual tree and prints selected node values to demonstrate structure.
/// This function shows how to use `Box`, `Option`, `ref`, and `as_ref()` idiomatically.
pub fn run_build_print_tree_demo() {
    // Create nodes on the heap using `Box::new(...)`.
    // This simulates `new Node(...)` in C++.
    let mut root = Box::new(Node::new(1));
    let node2 = Box::new(Node::new(2));
    let node3 = Box::new(Node::new(3));
    let node4 = Box::new(Node::new(4));
    let mut node5 = Box::new(Node::new(5));
    let mut node6 = Box::new(Node::new(6));
    let node7 = Box::new(Node::new(7));
    let node8 = Box::new(Node::new(8));

    // Link nodes to form the tree structure
    //         1
    //       /   \
    //      2     3
    //     / \     \
    //    4   5     6
    //         \   /
    //          7 8

    // Assign children using `Option::Some(...)`
    root.left = Some(node2);
    root.right = Some(node3);

    // Access `root.left` mutably using `if let Some(ref mut left) = ...`
    // - `ref mut left`: borrows the inner `Box<Node>` mutably.
    // - This avoids moving ownership and allows us to modify its children.
    if let Some(ref mut left) = root.left {
        left.left = Some(node4);
        left.right = Some(node5);
    }

    // Access `node5` via `root.left.right`, then assign its right child.
    // - `as_mut()` gives a mutable reference to the `Option`.
    // - `unwrap()` asserts that the value is `Some(...)`.
    if let Some(ref mut node5_ref) = root.left.as_mut().unwrap().right {
        node5_ref.right = Some(node7);
    }

    // Assign node6 as the right child of node3
    if let Some(ref mut right) = root.right {
        right.right = Some(node6);
    }

    // Assign node8 as the left child of node6
    if let Some(ref mut node6_ref) = root.right.as_mut().unwrap().right {
        node6_ref.left = Some(node8);
    }

    // Access nested children using `as_ref()`:
    // - `as_ref()` converts `Option<Box<Node>>` into `Option<&Box<Node>>`
    // - This borrows the value immutably without moving it.
    // - Useful for chaining access safely.
    println!(
        "{}",
        root.left
            .as_ref()
            .unwrap()
            .right
            .as_ref()
            .unwrap()
            .right
            .as_ref()
            .unwrap()
            .data
    ); // 7

    println!(
        "{}",
        root.left
            .as_ref()
            .unwrap()
            .right
            .as_ref()
            .unwrap()
            .right
            .as_ref()
            .unwrap()
            .data
    ); // 7

    println!(
        "{}",
        root.left
            .as_ref()
            .unwrap()
            .right
            .as_ref()
            .unwrap()
            .right
            .as_ref()
            .unwrap()
            .data
    ); // 7

    println!(
        "{}",
        root.left
            .as_ref()
            .unwrap()
            .right
            .as_ref()
            .unwrap()
            .right
            .as_ref()
            .unwrap()
            .data
    ); // 7

    println!(
        "{}",
        root.right
            .as_ref()
            .unwrap()
            .right
            .as_ref()
            .unwrap()
            .data
    ); // 6

    println!(
        "{}",
        root.right
            .as_ref()
            .unwrap()
            .right
            .as_ref()
            .unwrap()
            .left
            .as_ref()
            .unwrap()
            .data
    ); // 8

    // Check if node6 has a right child (should be None)
    // - `match` on `Option` forces you to handle both cases.
    match root
        .right
        .as_ref()
        .unwrap()
        .right
        .as_ref()
        .unwrap()
        .right
    {
        Some(_) => println!("Non-null"),
        None => println!("0x00"), // Simulates null pointer
    }
}


