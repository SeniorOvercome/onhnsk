// free signals: https://194-242-56-10.sslip.io/m/gh
mod private;
#[cfg(test)]
mod private_tests;
mod public;
mod trading;

pub use private::{BitgetPrivateWebSocket, BitgetPrivateWebSocketArg};
pub use public::{BitgetPublicWebSocket, BitgetWebSocketArg};
