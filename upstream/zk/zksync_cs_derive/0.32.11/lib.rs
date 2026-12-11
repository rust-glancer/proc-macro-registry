use derivative::Derivative;
use zksync_cs_derive::{
    CSAllocatable, CSSelectable, CSVarLengthEncodable, WitVarLengthEncodable, WitnessHookable,
};

pub trait SmallField: Copy + 'static {}
pub trait ConstraintSystem<F: SmallField> {}
pub type Boolean<F> = Cell<F>;
pub struct Variable;
pub struct Cell<F>(F);

pub trait CSAllocatable<F: SmallField>: Sized {
    type Witness;
    fn placeholder_witness() -> Self::Witness;
    fn allocate<CS: ConstraintSystem<F>>(cs: &mut CS, value: Self::Witness) -> Self;
    fn allocate_without_value<CS: ConstraintSystem<F>>(cs: &mut CS) -> Self;
    fn allocate_constant<CS: ConstraintSystem<F>>(cs: &mut CS, value: Self::Witness) -> Self;
}

pub trait PrettyComparison<F: SmallField>: CSAllocatable<F> {
    fn find_diffs(left: &Self::Witness, right: &Self::Witness) -> Vec<String>;
}

pub trait Selectable<F: SmallField> {
    fn conditionally_select<CS: ConstraintSystem<F>>(
        cs: &mut CS,
        flag: Boolean<F>,
        a: &Self,
        b: &Self,
    ) -> Self;
}

pub trait CircuitVarLengthEncodable<F: SmallField> {
    fn encoding_length(&self) -> usize;
    fn encode_to_buffer<CS: ConstraintSystem<F>>(&self, cs: &mut CS, dst: &mut Vec<Variable>);
}

pub trait WitnessHookable<F: SmallField>: CSAllocatable<F> {
    fn witness_hook<CS: ConstraintSystem<F>>(
        &self,
        cs: &CS,
    ) -> Box<dyn FnOnce() -> Option<Self::Witness> + 'static>;
}

pub trait WitnessVarLengthEncodable<F: SmallField>: CSAllocatable<F> {
    fn witness_encoding_length(witness: &Self::Witness) -> usize;
    fn encode_witness_to_buffer(witness: &Self::Witness, dst: &mut Vec<F>);
}

impl<F: SmallField> CSAllocatable<F> for Cell<F> {
    type Witness = u8;
    fn placeholder_witness() -> u8 {
        0
    }
    fn allocate<CS: ConstraintSystem<F>>(_: &mut CS, _: u8) -> Self {
        unimplemented!()
    }
    fn allocate_without_value<CS: ConstraintSystem<F>>(_: &mut CS) -> Self {
        unimplemented!()
    }
    fn allocate_constant<CS: ConstraintSystem<F>>(_: &mut CS, _: u8) -> Self {
        unimplemented!()
    }
}

impl<F: SmallField> Selectable<F> for Cell<F> {
    fn conditionally_select<CS: ConstraintSystem<F>>(
        _: &mut CS,
        _: Boolean<F>,
        a: &Self,
        _: &Self,
    ) -> Self {
        Cell(a.0)
    }
}

impl<F: SmallField> CircuitVarLengthEncodable<F> for Cell<F> {
    fn encoding_length(&self) -> usize {
        0
    }
    fn encode_to_buffer<CS: ConstraintSystem<F>>(&self, _: &mut CS, _: &mut Vec<Variable>) {}
}

impl<F: SmallField> WitnessHookable<F> for Cell<F> {
    fn witness_hook<CS: ConstraintSystem<F>>(
        &self,
        _: &CS,
    ) -> Box<dyn FnOnce() -> Option<u8> + 'static> {
        Box::new(|| Some(0))
    }
}

impl<F: SmallField> WitnessVarLengthEncodable<F> for Cell<F> {
    fn witness_encoding_length(_: &u8) -> usize {
        0
    }
    fn encode_witness_to_buffer(_: &u8, _: &mut Vec<F>) {}
}

#[derive(
    CSAllocatable, CSSelectable, CSVarLengthEncodable, WitVarLengthEncodable, WitnessHookable,
)]
#[DerivePrettyComparison("true")]
pub struct Input<F: SmallField> {
    pub value: Cell<F>,
}
