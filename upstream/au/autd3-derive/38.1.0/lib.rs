use autd3_core::derive::*;

#[derive(Gain)]
pub struct LocalGain;

pub struct Calculator;

impl<'a> GainCalculator<'a> for Calculator {
    fn calc(&self, _: &'a Transducer) -> Drive {
        unimplemented!()
    }
}

impl<'a> GainCalculatorGenerator<'a> for Calculator {
    type Calculator = Self;

    fn generate(&mut self, _: &'a Device) -> Self::Calculator {
        Self
    }
}

impl<'a> Gain<'a> for LocalGain {
    type G = Calculator;

    fn init(
        self,
        _: &'a Geometry,
        _: &Environment,
        _: &TransducerMask,
    ) -> Result<Self::G, GainError> {
        Ok(Calculator)
    }
}

#[derive(Modulation)]
pub struct LocalModulation;

impl Modulation for LocalModulation {
    fn calc(self) -> Result<Vec<u8>, ModulationError> {
        unimplemented!()
    }

    fn sampling_config(&self) -> SamplingConfig {
        unimplemented!()
    }
}
