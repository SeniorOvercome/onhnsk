// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
mod account;
mod client;
mod endpoints;
mod market;
mod params;
mod private;
mod signing;
mod trade;
pub mod websocket;
mod wrappers;

pub use client::ExtendedClient;

#[cfg(test)]
mod tests;

mod portfolio;

mod interest;

mod vault;

mod rewards;

mod withdrawals;

mod transfers;
