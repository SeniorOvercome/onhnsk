// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Batch requests.

mod wrappers {
    use crate::exchanges::lighter::LighterClient;
    crate::exchanges::impl_exchange_method_wrappers! {
     @extend; LighterClient;
     public [

     ];
     private [
    send_tx_batch(tx_types => "tx_types", tx_infos => "tx_infos")
     ];
    }
}
