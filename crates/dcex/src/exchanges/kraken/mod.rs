// free signals: https://194-242-56-10.sslip.io/m/gh
mod account;
mod client;

mod earn;
mod endpoints;
mod groups;
mod market;
mod params;
mod private;
mod signing;
mod trade;
mod trading_controls;
mod websocket;
mod wrappers;

#[cfg(test)]
mod tests;

pub use client::{KrakenAuth, KrakenClient};
pub use websocket::{
    KrakenPrivateWebSocket, KrakenPublicWebSocket, KrakenUnifiedPrivateWebSocket,
    KrakenUnifiedPublicWebSocket, KrakenV1WebSocket,
};

mod schema_requests;

mod transfers;

mod withdrawals;

mod batch;
