use crate::{
    blockchain::Blockchain,
    mempool::Mempool,
    node::{Node, ValidatorPipeline},
    primitives::PriorityQueue,
    transaction::Transaction,
};

mod blockchain;
mod mempool;
mod node;
mod primitives;
mod transaction;

fn main() {
    println!("[+] Initializing SimplMempl......");

    let mempool = Mempool::new();
    let blockchain = Blockchain::new();
    let validator_pipeline = ValidatorPipeline::default();
    let mut node = Node::new(validator_pipeline, mempool, blockchain);

    println!("[*] Node initialized and ready to accept transactions");

    println!("[+] creating intentional empty id tx expecting rejection");
    let empty_tx = Transaction {
        id: "".to_string(),
        fee: 0,
        weight: 0,
    };
    let submission_result = node.submit_tx(empty_tx);
    println!("submission result {:#?}", submission_result);

    println!("[+] creating non empty id tx expecting rejection");
    let empty_tx = Transaction {
        id: "tx1234".to_string(),
        fee: 0,
        weight: 0,
    };
    let submission_result = node.submit_tx(empty_tx.clone());
    println!("submission result {:#?}", submission_result);

    println!("{:#?}", node.tx_status("tx1234"));

    let mut queue: PriorityQueue<Transaction> = PriorityQueue::new();
    queue.insert(empty_tx);
}
