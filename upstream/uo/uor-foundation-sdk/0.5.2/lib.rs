use uor_foundation::pipeline::{ConstrainedTypeShape, ConstraintRef};
use uor_foundation_sdk::{
    axis, cartesian_product_shape, coproduct_shape, output_shape, partition_coproduct,
    partition_product, product_shape, register_shape,
};

output_shape! {
    pub struct Left;
    impl ConstrainedTypeShape for Left {
        const IRI: &'static str = "urn:shape:left";
        const SITE_COUNT: usize = 1;
        const CONSTRAINTS: &'static [ConstraintRef] = &[];
    }
}

output_shape! {
    pub struct Right;
    impl ConstrainedTypeShape for Right {
        const IRI: &'static str = "urn:shape:right";
        const SITE_COUNT: usize = 1;
        const CONSTRAINTS: &'static [ConstraintRef] = &[];
        const CYCLE_SIZE: u64 = 1;
    }
}

product_shape!(Product, Left, Right);
coproduct_shape!(Coproduct, Left, Right);
cartesian_product_shape!(Cartesian, Left, Right);
partition_coproduct!(PartitionedCoproduct, Left, Right);
partition_product!(PartitionedProduct, Left, Right);

register_shape!(Registry, Left, Right, Product);

axis! {
    pub trait Reader: ::uor_foundation::pipeline::AxisExtension {
        const AXIS_ADDRESS: &'static str = "urn:axis:reader";
        const MAX_OUTPUT_BYTES: usize = 1;
        fn read(
            input: &[u8],
            output: &mut [u8],
        ) -> Result<usize, uor_foundation::enforcement::ShapeViolation>;
    }
}
