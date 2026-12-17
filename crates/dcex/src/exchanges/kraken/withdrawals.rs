// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Fund and batch request implementations.

impl super::client::KrakenClient {
    pub(in crate::exchanges::kraken) async fn withdrawals_table_request(
        &self,
        name: &str,
        params: &super::params::KrakenParams,
        public: bool,
    ) -> crate::Result<Option<crate::exchange::ValidatedResponse>> {
        self.table_request_transport(name, params, public).await
    }
}

impl super::client::KrakenClient {
    pub(in crate::exchanges::kraken) async fn withdrawals_field_schema_request(
        &self,
        name: &str,
        params: &super::params::KrakenParams,
    ) -> crate::Result<Option<crate::exchange::ValidatedResponse>> {
        self.field_schema_request_transport(name, params).await
    }
}
