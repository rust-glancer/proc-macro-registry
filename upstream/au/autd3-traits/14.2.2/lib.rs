use autd3_core::error::AUTDInternalError;
use autd3_core::gain::Gain;
use autd3_core::geometry::{Geometry, Transducer};
use autd3_core::modulation::Modulation;
use autd3_core::{float, Drive};

#[derive(autd3_traits::Modulation)]
pub struct Wave {
    pub freq_div: u32,
}

impl Modulation for Wave {
    fn calc(&self) -> Result<Vec<float>, AUTDInternalError> {
        Ok(Vec::new())
    }
}

#[derive(autd3_traits::Gain)]
pub struct Fixed;

impl<T: Transducer> Gain<T> for Fixed {
    fn calc(&self, _geometry: &Geometry<T>) -> Result<Vec<Drive>, AUTDInternalError> {
        Ok(Vec::new())
    }
}
