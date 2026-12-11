#![feature(test)]

extern crate test;

use nuclei::task;

#[nuclei_attributes::bench]
async fn measured() {
    core::future::ready(()).await;
}
