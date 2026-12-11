use actix::{Actor, Context};
use bean_factory::{
    bean, ActorComponent, BeanFactory, Component, FactoryData, Inject, InjectComponent,
};

#[derive(Default, Component)]
pub struct Settings;

#[derive(Default, ActorComponent)]
pub struct Worker;

impl Actor for Worker {
    type Context = Context<Self>;
}

#[derive(Default, InjectComponent)]
pub struct Runner;

impl Actor for Runner {
    type Context = Context<Self>;
}

impl Inject for Runner {
    type Context = Context<Self>;

    fn inject(&mut self, _: FactoryData, _: BeanFactory, _: &mut Self::Context) {}
}

#[bean(register)]
#[derive(Default)]
pub struct AdditionalSettings;
