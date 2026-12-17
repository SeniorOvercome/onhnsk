// free signals: https://194-242-56-10.sslip.io/m/gh
pub mod arcus;
#[cfg(test)]
mod arcus_tests;
pub mod aster;
pub mod backpack;
pub mod binance;
pub mod bingx;
pub mod bitget;
pub mod bybit;
pub mod connection;
#[cfg(test)]
mod connection_tests;
pub mod extended;
pub mod hyperliquid;
pub mod kraken;
pub mod lighter;
pub mod okx;
pub mod ondo;
#[cfg(test)]
pub(crate) mod test_peer;

pub use connection::{WebSocketConfig, WebSocketConnection};
