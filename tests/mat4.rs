use ascirox::math::{Mat4, Vec4};

const A: Mat4 = Mat4::from_cols([
    Vec4::new(0.0, 1.0, 3.0, 1.0),
    Vec4::new(2.0, 1.0, 0.0, 5.0),
    Vec4::new(1.0, 0.0, 1.0, 6.0),
    Vec4::new(-1.0, 2.0, 4.0, 0.0),
]);

fn assert_near_identity(matrix: Mat4) {
    for (col, axis) in matrix.to_cols().into_iter().zip(Mat4::IDENTITY.to_cols()) {
        let diff = col - axis;
        for error in [diff.x, diff.y, diff.z, diff.w] {
            assert!(error.abs() < 1e-5, "expected identity, got {matrix:?}");
        }
    }
}

#[test]
fn identity_preserves_vectors_and_matrices() {
    let v = Vec4::new(2.0, -3.0, 5.0, -0.5);
    assert_eq!(Mat4::IDENTITY * v, v);
    assert_eq!(A * Mat4::IDENTITY, A);
    assert_eq!(Mat4::IDENTITY * A, A);
    assert_eq!(Mat4::IDENTITY.determinant(), 1.0);
    assert_eq!(Mat4::IDENTITY.try_inverse(), Some(Mat4::IDENTITY));
}

#[test]
fn columns_are_images_of_the_basis_vectors() {
    for (basis, column) in Mat4::IDENTITY.to_cols().into_iter().zip(A.to_cols()) {
        assert_eq!(A * basis, column);
    }
    assert_eq!(
        A * Vec4::new(1.0, 2.0, 3.0, 4.0),
        Vec4::new(3.0, 11.0, 22.0, 29.0)
    );
}

#[test]
fn transpose_interchanges_rows_and_columns() {
    assert_eq!(A.transpose().to_cols()[0], Vec4::new(0.0, 2.0, 1.0, -1.0));
    assert_eq!(A.transpose().transpose(), A);
    assert_eq!(A.transpose().determinant(), A.determinant());
}

#[test]
fn multiplication_matches_the_full_non_symmetric_product() {
    let b = Mat4::from_cols([
        Vec4::new(1.0, 0.0, 2.0, 0.0),
        Vec4::new(2.0, 2.0, 1.0, 1.0),
        Vec4::new(-1.0, 0.0, 4.0, 0.0),
        Vec4::new(0.0, 3.0, -1.0, 2.0),
    ]);
    assert_eq!(
        (A * b).to_cols(),
        [
            Vec4::new(2.0, 1.0, 5.0, 13.0),
            Vec4::new(4.0, 6.0, 11.0, 18.0),
            Vec4::new(4.0, -1.0, 1.0, 23.0),
            Vec4::new(3.0, 7.0, 7.0, 9.0),
        ]
    );
    assert_eq!((A * b).transpose(), b.transpose() * A.transpose());
}

#[test]
fn multiplication_retains_small_terms_when_large_products_cancel() {
    let rows = Mat4::from_cols([
        Vec4::new(1.0, 1e20, 2.0, -1e20),
        Vec4::new(4097.0, -4096.0, 0.0, 0.0),
        Vec4::new(f32::MAX, -f32::MAX, 1.0, 0.0),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    ])
    .transpose();
    assert_eq!((rows * Vec4::new(1.0, 1.0, 1.0, 1.0)).x, 3.0);
    assert_eq!((rows * Vec4::new(4097.0, 4098.0, 0.0, 0.0)).y, 1.0);
    assert_eq!((rows * Vec4::new(2.0, 2.0, 7.0, 0.0)).z, 7.0);
}

#[test]
fn pivoting_handles_a_zero_leading_entry_and_tracks_row_swaps() {
    assert_eq!(A.determinant(), -28.0);
    let mut swapped = A.transpose().to_cols();
    swapped.swap(0, 2);
    assert_eq!(Mat4::from_cols(swapped).transpose().determinant(), 28.0);
    let inverse = A.try_inverse().unwrap();
    assert_near_identity(A * inverse);
    assert_near_identity(inverse * A);
}

#[test]
fn linearly_dependent_rows_fail_even_after_roundoff() {
    let a = Vec4::new(-8.0, 10.0, 2.0, 4.0);
    let b = Vec4::new(-6.0, 7.0, 5.0, 5.0);
    let c = Vec4::new(-1.0, 4.0, 1.0, -2.0);
    let matrix = Mat4::from_cols([a, b, c, a + c]).transpose();
    assert_eq!(matrix.try_inverse(), None);
    assert_eq!(matrix.determinant(), 0.0);
    assert_eq!(matrix.transpose().try_inverse(), None);

    // Eliminating the first column also introduces error in later multipliers.
    let rows = [
        Vec4::new(-5.0, -1.0, 8.0, 9.0),
        Vec4::new(-10.0, 5.0, 7.0, -1.0),
        Vec4::new(-6.0, 0.0, 8.0, -7.0),
        Vec4::new(-11.0, -1.0, 16.0, 2.0),
    ];
    let matrix = Mat4::from_cols(rows).transpose();
    assert_eq!(matrix.try_inverse(), None);
    assert_eq!(matrix.determinant(), 0.0);
}

#[test]
fn a_small_nonzero_pivot_survives_cancellation() {
    let mut columns = Mat4::IDENTITY.to_cols();
    columns[0] = Vec4::new(4097.0, 4096.0, 0.0, 0.0);
    columns[1] = Vec4::new(4098.0, 4097.0, 0.0, 0.0);
    let matrix = Mat4::from_cols(columns);
    assert_eq!(matrix.determinant(), 1.0);
    assert_near_identity(matrix * matrix.try_inverse().unwrap());
}

#[test]
fn backward_substitution_retains_translation_after_cancellation() {
    let large = 2.0_f32.powi(80);
    let matrix = Mat4::from_cols([
        Vec4::new(1.0, large, 1.0, large),
        Vec4::new(0.0, 1.0, 0.0, 1.0),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    ])
    .transpose();
    let inverse = matrix.try_inverse().unwrap();
    // The inverse translation along X is large + 1 - large.
    assert_eq!(inverse.to_cols()[3].x, 1.0);
    assert_eq!(matrix * inverse, Mat4::IDENTITY);
    assert_eq!(inverse * matrix, Mat4::IDENTITY);
}

#[test]
fn forward_substitution_keeps_the_residual_before_division() {
    let tiny = 2.0_f32.powi(-80);
    let matrix = Mat4::from_cols([
        Vec4::new(1.0, 1.0, 1.0, 1.0),
        Vec4::new(0.0, 1.0, 0.0, tiny),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::new(0.0, 0.0, 0.0, tiny),
    ]);
    let inverse = matrix.try_inverse().unwrap();
    // The last component solves tiny * x = -1 + tiny + 1.
    assert_eq!(inverse.to_cols()[0].w, 1.0);
    assert_eq!(matrix * inverse, Mat4::IDENTITY);
    assert_eq!(inverse * matrix, Mat4::IDENTITY);
}

#[test]
fn inversion_does_not_depend_on_the_rounded_determinant() {
    for factor in [1e-20_f32, 1e20] {
        let matrix = Mat4::from_cols(Mat4::IDENTITY.to_cols().map(|col| col * factor));
        assert_eq!(
            matrix.determinant(),
            if factor < 1.0 { 0.0 } else { f32::INFINITY }
        );
        assert_near_identity(matrix * matrix.try_inverse().unwrap());
    }
}

#[test]
fn non_finite_input_and_unrepresentable_inverses_are_rejected() {
    let mut columns = Mat4::IDENTITY.to_cols();
    for value in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        columns[0].x = value;
        let matrix = Mat4::from_cols(columns);
        assert_eq!(matrix.try_inverse(), None);
        assert!(matrix.determinant().is_nan());
    }
    columns[0].x = f32::from_bits(1);
    assert_eq!(Mat4::from_cols(columns).try_inverse(), None);
}
