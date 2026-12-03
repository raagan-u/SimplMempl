pub const GENESIS: &str = "GENESIS_BLOCK";

pub struct Block {
    hash: String,
    parent_block_hash: String,
}

pub struct Blockchain {
    blocks: Vec<Block>,
}

impl Blockchain {
    pub fn new() -> Blockchain {
        Self { blocks: vec![] }
    }
}
