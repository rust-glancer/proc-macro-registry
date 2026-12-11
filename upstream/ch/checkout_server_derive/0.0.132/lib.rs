use async_trait::async_trait;
use checkout_core::context::{ClientContext, ClientContextProvider};
use checkout_core::error::Error;
use checkout_core::invoice::InvoiceCalculator;
use checkout_core::money::Currency;
use checkout_core::order::OrderEvents;
use checkout_core::payment::{CancellationResult, Payment, PaymentProcessor, ProcessingResult};
use checkout_core::price::PriceCalculator;
use checkout_core::product::{Product, ProductResolver};
use checkout_core::shipping::ShippingCalculator;

pub struct Client;

impl ClientContext for Client {}
impl InvoiceCalculator for Client {}
impl OrderEvents for Client {}
impl PriceCalculator for Client {}
impl ShippingCalculator for Client {}

#[async_trait]
impl ProductResolver for Client {
    async fn resolve_product(
        &mut self,
        _currency: &Currency,
        _sku: &str,
    ) -> Result<Product, Error> {
        unimplemented!()
    }
}

#[async_trait]
impl PaymentProcessor for Client {
    type Data = ();
    type InitArgs = ();
    type ProcessArgs = ();

    async fn process_payment(
        &mut self,
        _payment: &Payment<Self::Data>,
        _args: &Self::ProcessArgs,
    ) -> Result<ProcessingResult<Self::Data>, Error> {
        unimplemented!()
    }

    async fn cancel_payment(
        &mut self,
        _payment: &Payment<Self::Data>,
    ) -> Result<CancellationResult, Error> {
        unimplemented!()
    }
}

#[derive(checkout_server_derive::Server)]
#[context_type(Client)]
pub struct App;

#[async_trait]
impl<'a> ClientContextProvider<'a, Client> for App {
    async fn new_context(&'a self) -> Result<Client, Error> {
        Ok(Client)
    }
}
