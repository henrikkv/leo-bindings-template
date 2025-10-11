use demo_bindings::demo::*;
use leo_bindings::utils::*;
use std::str::FromStr;

fn main() {
    const ENDPOINT: &str = "http://localhost:3030";
    let alice =
        Account::from_str("APrivateKey1zkp8CZNn3yeCseEtxuVPbDCwSyhGW6yZKUYKfgXmcpoGPWH").unwrap();
    let demo = DemoTestnet::new(&alice, ENDPOINT).unwrap();

    let result = demo.main(&alice, 10, 10).unwrap();
    dbg!(result);
}
