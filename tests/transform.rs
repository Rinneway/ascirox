use std::f32::consts::FRAC_PI_2;

use ascirox::math::{
    ClipPosition, ClipSpace, Direction, Direction3, LocalSpace, Mat4, Normal, Point, Point3,
    Projection, Transform, UnitQuat, Vec3, Vec4, ViewSpace, WorldSpace,
};

type Model = Transform<LocalSpace, WorldSpace>;
type View = Transform<WorldSpace, ViewSpace>;

fn assert_within_one_ulp(a: Vec4, b: Vec4) {
    for (x, y) in [(a.x, b.x), (a.y, b.y), (a.z, b.z), (a.w, b.w)] {
        assert!(
            x == y || x == y.next_down() || x == y.next_up(),
            "{x} vs {y}"
        );
    }
}

#[test]
fn space_labels_do_not_add_storage() {
    assert_eq!(size_of::<Point<WorldSpace>>(), size_of::<Vec3>());
    assert_eq!(size_of::<Model>(), size_of::<Mat4>());
    assert_eq!(size_of::<Mat4>(), 16 * size_of::<f32>());
}

#[test]
fn typed_translation_only_moves_points() {
    let model = Model::translation(Direction::new(5.0, 0.0, 0.0)).unwrap();
    let p: Point<WorldSpace> = model * Point3::new(2.0, 1.0, 0.0);
    let d: Direction<WorldSpace> = model * Direction3::new(2.0, 1.0, 0.0);
    assert_eq!(p, Point::new(7.0, 1.0, 0.0));
    assert_eq!(d, Direction::new(2.0, 1.0, 0.0));
    assert_eq!(p - d, Point::new(5.0, 0.0, 0.0));
    assert_eq!(Transform::<WorldSpace, WorldSpace>::IDENTITY * p, p);
    let normal: Normal<WorldSpace> =
        Normal::try_from_edges(d, Direction::new(0.0, 1.0, 0.0)).unwrap();
    assert_eq!(normal.to_vec3(), Vec3::Z);
}

#[test]
fn trs_scales_then_rotates_then_translates() {
    let model = Model::from_trs(
        Direction::new(5.0, 0.0, 1.0),
        UnitQuat::rotation_z(FRAC_PI_2).unwrap(),
        Vec3::new(2.0, 3.0, 1.0),
    )
    .unwrap();
    let local = Point3::new(2.0, 1.0, 0.0);
    let world = model * local;
    // (2,1,0) -> (4,3,0) -> (-3,4,0) -> (2,4,1).
    assert!((world.to_vec3() - Vec3::new(2.0, 4.0, 1.0)).length() < 1e-6);
    let back: Transform<WorldSpace, LocalSpace> = model.try_inverse().unwrap();
    assert!(((back * world) - local).to_vec3().length() < 1e-6);
}

#[test]
fn direct_trs_matches_typed_matrix_composition_and_a_reference_point() {
    let offset = Direction::<WorldSpace>::new(5.0, -2.0, 7.0);
    let [x, y, z] = [30.0_f32, -45.0, 60.0].map(f32::to_radians);
    let q = UnitQuat::from_euler(x, y, z).unwrap();
    let factors = Vec3::new(2.0, 3.0, 0.5);
    let model = Model::from_trs(offset, q, factors).unwrap();
    let t = Transform::<WorldSpace, WorldSpace>::translation(offset).unwrap();
    let r = Model::rotation(q);
    let s = Transform::<LocalSpace, LocalSpace>::scale(factors).unwrap();
    // Explicit composition rounds R before scaling. The direct path rounds once.
    let direct = model.to_mat4().to_cols();
    let composed = (t * r * s).to_mat4().to_cols();
    for (a, b) in direct.into_iter().zip(composed) {
        assert_within_one_ulp(a, b);
    }
    let point = model * Point3::new(2.0, -1.0, 3.0);
    let expected = Vec3::new(9.384_783, -1.101_484_9, 9.686_326);
    assert!((point.to_vec3() - expected).length() < 2e-6);
    let direction = Direction3::new(2.0, -1.0, 3.0);
    assert_within_one_ulp(
        Vec4::direction(model * direction),
        Vec4::direction(r * s * direction),
    );
    let inverse = model.try_inverse().unwrap();
    assert!(((inverse * point).to_vec3() - direction.to_vec3()).length() < 3e-6);
}

#[test]
fn direct_trs_scales_before_rounding_rotation_coefficients() {
    let tiny = 2.0_f32.powi(-100);
    let q = UnitQuat::try_new(tiny, tiny, 0.0, 1.0).unwrap();
    let scale = Vec3::new(tiny.recip(), 1.0, 1.0);
    let model = Model::from_trs(Direction::new(0.0, 0.0, 0.0), q, scale).unwrap();
    // The rotation coefficient 2 * tiny^2 underflows f32 before scaling.
    assert_eq!(q.to_mat4().to_cols()[0].y, 0.0);
    assert_eq!(model.to_mat4().to_cols()[0].y, 2.0 * tiny);
}

#[test]
fn signed_scale_reflects_and_zero_scale_collapses_an_axis() {
    let point = Point3::new(1.0, 2.0, 3.0);
    let reflected = Model::scale(Vec3::new(-2.0, 1.0, 0.5)).unwrap();
    assert_eq!(reflected.to_mat4().determinant(), -1.0);
    assert_eq!(reflected * point, Point::new(-2.0, 2.0, 1.5));
    let collapsed = Model::scale(Vec3::new(0.0, 2.0, 1.0)).unwrap();
    assert_eq!(collapsed * point, Point::new(0.0, 4.0, 3.0));
    assert!(collapsed.try_inverse().is_none());
    assert_eq!(
        Model::uniform_scale(2.0).unwrap() * point,
        Point::new(2.0, 4.0, 6.0)
    );
    assert!(Model::uniform_scale(0.0).unwrap().try_inverse().is_none());
}

#[test]
fn all_constructors_agree_on_identity() {
    let origin = Direction::new(0.0, 0.0, 0.0);
    let q = UnitQuat::IDENTITY;
    for transform in [
        Model::translation(origin).unwrap(),
        Model::rotation(q),
        Model::scale(Vec3::ONE).unwrap(),
        Model::uniform_scale(1.0).unwrap(),
        Model::from_trs(origin, q, Vec3::ONE).unwrap(),
    ] {
        assert_eq!(transform.to_mat4(), Mat4::IDENTITY);
    }
}

#[test]
fn invalid_offsets_and_scales_are_rejected() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let offset = Direction::new(0.0, bad, 0.0);
        let scale = Vec3::new(1.0, 2.0, bad);
        assert!(Model::translation(offset).is_none());
        assert!(Model::scale(scale).is_none());
        assert!(Model::uniform_scale(bad).is_none());
        assert!(Model::from_trs(offset, UnitQuat::IDENTITY, Vec3::ONE).is_none());
        assert!(
            Model::from_trs(Direction::new(1.0, 2.0, 0.0), UnitQuat::IDENTITY, scale).is_none()
        );
    }
}

#[test]
fn model_view_projection_keeps_w_until_clipping() {
    let model = Model::translation(Direction::new(5.0, 0.0, 0.0)).unwrap();
    let view = View::translation(Direction::new(-5.0, 0.0, -2.0)).unwrap();
    // Test projection with near = 1 and far = 2, using w = -z.
    let projection = Projection::try_from_mat4(Mat4::from_cols([
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 1.0, 0.0, 0.0),
        Vec4::new(0.0, 0.0, -2.0, -1.0),
        Vec4::new(0.0, 0.0, -2.0, 0.0),
    ]))
    .unwrap();
    let model_view: Transform<LocalSpace, ViewSpace> = view * model;
    let mvp: Transform<LocalSpace, ClipSpace> = projection * view * model;
    let local = Point3::new(1.0, 0.0, 0.0);
    let clip: ClipPosition = mvp * local;
    assert_eq!(clip, projection * (model_view * local));
    assert_eq!(clip, projection * (view * (model * local)));
    assert_eq!(clip.to_vec4(), Vec4::new(1.0, 0.0, 2.0, 2.0));
    for z in [0.0, 1.0, -0.5] {
        assert_eq!((projection * Point::new(1.0, 0.0, z)).to_vec4().w, -z);
    }
}

#[test]
fn an_affine_transform_must_preserve_w_and_can_be_singular() {
    for index in 0..4 {
        let mut columns = Mat4::IDENTITY.to_cols();
        columns[index].w += 0.5;
        assert!(Model::try_from_affine(Mat4::from_cols(columns)).is_none());
    }
    let mut columns = Mat4::IDENTITY.to_cols();
    columns[0].x = 0.0;
    let flat = Model::try_from_affine(Mat4::from_cols(columns)).unwrap();
    assert!(flat.try_inverse().is_none());
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        columns[1].y = bad;
        let matrix = Mat4::from_cols(columns);
        assert!(Model::try_from_affine(matrix).is_none());
        assert!(Projection::try_from_mat4(matrix).is_none());
    }
}
