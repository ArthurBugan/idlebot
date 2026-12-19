use anyhow::Result;

#[derive(Debug, Clone)]
pub struct ContractCall {
    pub contract_address: String,
    pub method: String,
    pub params: Vec<String>,
}

impl ContractCall {
    pub fn new(contract_address: &str, method: &str) -> Self {
        Self {
            contract_address: contract_address.to_string(),
            method: method.to_string(),
            params: Vec::new(),
        }
    }

    pub fn param(mut self, param: &str) -> Self {
        self.params.push(param.to_string());
        self
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        Ok(Vec::new())
    }
}

#[derive(Debug, Clone)]
pub struct Transaction {
    pub tx_hash: String,
    pub from: String,
    pub to: String,
    pub value: u64,
    pub data: Vec<u8>,
    pub timestamp: u64,
    pub status: TxStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxStatus {
    Pending,
    Confirmed,
    Failed,
}

#[derive(Debug, Clone)]
pub struct ContractEvent {
    pub contract_address: String,
    pub event_name: String,
    pub params: Vec<String>,
    pub block_number: u64,
    pub tx_hash: String,
}
