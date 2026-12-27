use ascirox::math::{
    ClipPosition, ClipSpace, Direction, Direction3, LocalSpace, Mat4, Normal, Point, Point3,
    Projection, Transform, Vec3, Vec4, ViewSpace, WorldSpace,
};

type Model = Transform<LocalSpace, WorldSpace>;
type View = Transform<WorldSpace, ViewSpace>;

fn translation(x: f32, y: f32, z: f32) -> Mat4 {
    let mut columns = Mat4::IDENTITY.to_cols();
    columns[3] = Vec4::new(x, y, z, 1.0);
    Mat4::from_cols(columns)
}

#[test]
fn space_labels_do_not_add_storage() {
    assert_eq!(size_of::<Point<WorldSpace>>(), size_of::<Vec3>());
    assert_eq!(size_of::<Model>(), size_of::<Mat4>());
    assert_eq!(size_of::<Mat4>(), 16 * size_of::<f32>());
}

#[test]
fn typed_translation_only_moves_points() {
    let model = Model::try_from_affine(translation(5.0, 0.0, 0.0)).unwrap();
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
    let mut columns = Mat4::IDENTITY.to_cols();
    columns[0].x = 2.0;
    columns[1].y = 3.0;
    let scale = Mat4::from_cols(columns);
    // A positive quarter turn about Z maps +X to +Y.
    let rotation = Mat4::from_cols([
        Vec4::new(0.0, 1.0, 0.0, 0.0),
        Vec4::new(-1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 0.0, 1.0, 0.0),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    ]);
    let t = translation(5.0, 0.0, 1.0);
    let model = Model::try_from_affine(t * rotation * scale).unwrap();
    let local = Point3::new(2.0, 1.0, 0.0);
    let world = model * local;
    assert_eq!(world, Point::new(2.0, 4.0, 1.0));
    assert_ne!(model.to_mat4(), scale * rotation * t);
    let back: Transform<WorldSpace, LocalSpace> = model.try_inverse().unwrap();
    assert!(((back * world) - local).to_vec3().length() < 1e-6);
}

#[test]
fn model_view_projection_keeps_w_until_clipping() {
    let model = Model::try_from_affine(translation(5.0, 0.0, 0.0)).unwrap();
    let view = View::try_from_affine(translation(-5.0, 0.0, -2.0)).unwrap();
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
