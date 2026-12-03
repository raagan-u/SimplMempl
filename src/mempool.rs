use crate::transaction::Transaction;

#[derive(Debug, Clone)]
pub struct Mempool {
    accepted_txs: Vec<Transaction>,
}

impl Mempool {
    pub fn new() -> Mempool {
        Self {
            accepted_txs: Vec::new(),
        }
    }

    pub fn submit_tx(&mut self, tx: Transaction) {
        self.accepted_txs.push(tx);
    }

    pub fn tx_status(&self, id: &str) -> Option<TxStatus> {
        let result = self.accepted_txs.iter().find(|i| i.id == id);
        if result.is_some() {
            return Some(TxStatus::Accpeted);
        }

        Some(TxStatus::Dropped)
    }
}

#[derive(Debug)]
pub enum TxStatus {
    Accpeted,
    Rejected,
    Pending,
    Confirmed,
    Dropped,
}
