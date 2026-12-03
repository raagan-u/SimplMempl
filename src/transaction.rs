#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Transaction {
    pub id: String,
    pub fee: u64,
    pub weight: u64,
}
