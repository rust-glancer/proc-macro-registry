use iterate_and_spike_traits::{
    CurrentVoltage, IsSpiking, IterateAndSpikeBase, LastFiringTime, SpikeTrainBase, Timestep,
};

pub trait CurrentVoltage {
    fn get_current_voltage(&self) -> f32;
}

pub trait IsSpiking {
    fn is_spiking(&self) -> bool;
}

pub trait LastFiringTime {
    fn get_last_firing_time(&self) -> Option<usize>;
    fn set_last_firing_time(&mut self, timestep: Option<usize>);
}

pub trait GapConductance {
    fn get_gap_conductance(&self) -> f32;
}

pub trait Timestep {
    fn get_dt(&self) -> f32;
    fn set_dt(&mut self, dt: f32);
}

#[derive(IterateAndSpikeBase)]
pub struct Neuron<T>
where
    T: Clone,
{
    pub current_voltage: f32,
    pub gap_conductance: f32,
    pub dt: f32,
    pub is_spiking: bool,
    pub last_firing_time: Option<usize>,
    pub metadata: T,
}

#[derive(SpikeTrainBase)]
pub struct Train {
    pub current_voltage: f32,
    pub is_spiking: bool,
    pub last_firing_time: Option<usize>,
}

#[derive(CurrentVoltage, IsSpiking, LastFiringTime, Timestep)]
pub struct Individual {
    pub current_voltage: f32,
    pub is_spiking: bool,
    pub last_firing_time: Option<usize>,
    pub dt: f32,
}
