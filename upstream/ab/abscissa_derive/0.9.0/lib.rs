use abscissa_core::{Command, Component, Injectable, Runnable};

#[derive(clap::Parser, Command, Debug, Runnable)]
pub struct Run {}

#[derive(Component, Debug)]
pub struct Service;

#[derive(Debug, Injectable)]
pub struct Worker;
