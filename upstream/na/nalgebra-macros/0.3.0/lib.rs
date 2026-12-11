#[cfg(test)]
mod tests {
    use nalgebra::{
        DMatrix, DVector, Point2, SMatrix, SVector, dmatrix, dvector, matrix as static_matrix,
        point, stack, vector,
    };

    const GRID: SMatrix<i32, 2, 3> = static_matrix![1, 2, 3; 4, 5, 6];

    #[test]
    fn matrix_and_vector_shapes_follow_literal_dimensions() {
        assert_eq!(GRID.as_slice(), &[1, 4, 2, 5, 3, 6]);
        let dynamic: DMatrix<_> = dmatrix![1, 2; 3, 4;];
        assert_eq!(dynamic.as_slice(), &[1, 3, 2, 4]);
        let column: DMatrix<_> = dmatrix![1; 2; 3];
        assert_eq!(column.shape(), (3, 1));

        let vector: SVector<_, 3> = vector![1, 2, 3];
        assert_eq!(vector.as_slice(), &[1, 2, 3]);
        let longer: SVector<_, 5> = vector![1, 2, 3, 4, 5];
        assert_eq!(longer.as_slice(), &[1, 2, 3, 4, 5]);
        let dynamic_vector: DVector<_> = dvector![7, 8];
        assert_eq!(dynamic_vector.as_slice(), &[7, 8]);
        let point: Point2<_> = point![7, 8];
        assert_eq!(point.coords.as_slice(), &[7, 8]);
    }

    #[test]
    fn stacks_blocks_and_implicit_zeroes() {
        let left = static_matrix![1];
        let right = static_matrix![2];
        let stacked: SMatrix<i32, 2, 2> = stack![left, 0; 0, right];
        assert_eq!(stacked.as_slice(), &[1, 0, 0, 2]);
        let empty: SMatrix<i32, 0, 0> = stack![];
        assert_eq!(empty.shape(), (0, 0));
    }
}
