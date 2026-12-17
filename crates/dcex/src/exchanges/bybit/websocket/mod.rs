// free signals: https://194-242-56-10.sslip.io/m/gh
mod private;
#[cfg(test)]
mod private_tests;
mod public;
#[cfg(test)]
mod public_tests;

pub use private::BybitPrivateWebSocket;
pub use public::BybitPublicWebSocket;
