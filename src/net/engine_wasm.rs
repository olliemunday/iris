//! The browser build has no host sockets, so the NAT gateway is a stand-in that accepts the
//! guest's frames and drops them: the guest sees a network card with nothing on the wire.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use super::wake::Wake;
use super::{GatewayConfig, NatControl, NetBackend};

pub struct NatEngine {
    tx_cons: rtrb::Consumer<Vec<u8>>,
    tx_wake: Arc<Wake>,
    running: Arc<AtomicBool>,
}

impl NatEngine {
    pub fn new(_config: GatewayConfig,
               tx_cons: rtrb::Consumer<Vec<u8>>,
               _rx_prod: rtrb::Producer<Vec<u8>>,
               _rx_wake: Arc<Wake>,
               tx_wake: Arc<Wake>,
               running: Arc<AtomicBool>,
               _ctl: Arc<NatControl>) -> Self {
        Self { tx_cons, tx_wake, running }
    }

    pub fn run(&mut self) {
        while self.running.load(Ordering::Relaxed) {
            self.tx_wake.wait(Duration::from_millis(200));
            while self.tx_cons.pop().is_ok() {}
        }
    }
}

impl NetBackend for NatEngine {
    fn run(&mut self) {
        NatEngine::run(self)
    }
}
