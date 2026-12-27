use ascirox::mesh::{MeshError, Triangle};

#[test]
fn triangle_stores_three_u32_indices_in_the_given_order() {
    let indices = [u32::MAX, 0, 65_536];
    let face = Triangle::new(indices).unwrap();
    assert_eq!(size_of::<Triangle>(), size_of::<[u32; 3]>());
    assert_eq!(face.indices(), indices);
    for index in indices {
        assert!(face.contains_index(index));
    }
    assert!(!face.contains_index(1));
}

#[test]
fn reversing_twice_restores_the_original_winding() {
    let face = Triangle::new([4, 2, 8]).unwrap();
    assert_eq!(face.reversed().indices(), [4, 8, 2]);
    assert_eq!(face.reversed().reversed(), face);
}

#[test]
fn repeated_indices_are_rejected_in_any_pair_of_corners() {
    for indices in [[7, 7, 1], [1, 7, 7], [7, 1, 7], [7, 7, 7]] {
        assert_eq!(
            Triangle::new(indices),
            Err(MeshError::RepeatedIndex { index: 7 })
        );
    }
}
