// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Batch requests.

mod wrappers {
    use crate::exchanges::ondo::OndoClient;
    crate::exchanges::impl_exchange_method_wrappers! {
     @extend; OndoClient;
     public [

     ];
     private [
    place_batch_orders(orders => "orders")
     ];
    }
}
