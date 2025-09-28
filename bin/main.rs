use demo_bindings::demo_testnet::*;
use leo_bindings::utils::*;
use snarkvm::prelude::TestnetV0;
use std::str::FromStr;

fn main() {
    const ENDPOINT: &str = "http://localhost:3030";
    let alice: Account<TestnetV0> =
        Account::from_str("APrivateKey1zkp8CZNn3yeCseEtxuVPbDCwSyhGW6yZKUYKfgXmcpoGPWH").unwrap();
    let demo = demo::new(&alice, ENDPOINT).unwrap();

    let result = demo.main(&alice, 10, 10).unwrap();
    dbg!(result);
}
