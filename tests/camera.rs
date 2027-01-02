use std::f32::consts::FRAC_PI_2;

use ascirox::camera::{Camera, CameraError, CameraProjection, Perspective};
use ascirox::math::{
    ClipPosition, ClipSpace, Direction, LocalSpace, Point, Point3, Projection, Transform, UnitQuat,
    Vec3, Vec4, WorldSpace,
};

const EYE: Point<WorldSpace> = Point::new(0.0, 0.0, 5.0);
const ORIGIN: Point<WorldSpace> = Point::new(0.0, 0.0, 0.0);
const UP: Direction<WorldSpace> = Direction::new(0.0, 1.0, 0.0);

fn assert_near(clip: ClipPosition, expected: Vec4) {
    let d = clip.to_vec4() - expected;
    assert!(
        [d.x, d.y, d.z, d.w].into_iter().all(|v| v.abs() < 2e-6),
        "{clip:?} != {expected:?}"
    );
}

#[test]
fn world_positions_reach_clip_space_with_their_original_w() {
    let lens = Perspective::new(FRAC_PI_2, 1.0, 1.0, 11.0).unwrap();
    let camera = Camera::look_at(EYE, ORIGIN, UP, lens).unwrap();
    let point = Point::new(1.0, 0.0, 0.0);
    assert_eq!(camera.view() * point, Point::new(1.0, 0.0, -5.0));
    assert_near(camera.project(point), Vec4::new(1.0, 0.0, 4.4, 5.0));

    let near = Point::new(0.0, 0.0, 4.0);
    let far = Point::new(0.0, 0.0, -6.0);
    assert_near(camera.project(near), Vec4::new(0.0, 0.0, 0.0, 1.0));
    assert_near(camera.project(far), Vec4::new(0.0, 0.0, 11.0, 11.0));
}

#[test]
fn moving_the_camera_and_point_together_preserves_clip_depth() {
    let lens = Perspective::new(FRAC_PI_2, 1.0, 1.0, 11.0).unwrap();
    for z in [6.0, 100.0, 1_000_000.0] {
        let camera = Camera::from_pose(Point::new(0.0, 0.0, z), UnitQuat::IDENTITY, lens).unwrap();
        for distance in [0.5, 1.0, 5.0, 11.0, 12.0] {
            let point = Point::new(0.0, 0.0, z - distance);
            assert_eq!(
                camera.project(point),
                lens.projection() * Point::new(0.0, 0.0, -distance)
            );
        }
    }
}

#[test]
fn a_contracting_projection_can_recover_an_overflowing_view_coordinate() {
    let eye = Point::new(-f32::MAX, 0.0, 0.0);
    let lens = Perspective::new(FRAC_PI_2, 4.0, 1.0, 2.0).unwrap();
    let camera = Camera::from_pose(eye, UnitQuat::IDENTITY, lens).unwrap();
    let point = Point::new(f32::MAX, 0.0, -1.0);
    assert!((camera.view() * point).to_vec3().x.is_infinite());
    let clip = camera.project(point);
    assert!(clip.to_vec4().x.is_finite());
    assert_eq!(clip, camera.view_projection() * point);
}

#[test]
fn projection_preserves_outside_vertices_for_clipping() {
    let lens = Perspective::new(FRAC_PI_2, 1.0, 1.0, 11.0).unwrap();
    let camera = Camera::from_pose(EYE, UnitQuat::IDENTITY, lens).unwrap();
    let edge = camera.project(Point::new(5.0, 0.0, 0.0)).to_vec4();
    assert!((edge.x - edge.w).abs() < 1e-6);
    let outside = camera.project(Point::new(6.0, 0.0, 0.0)).to_vec4();
    assert!(outside.x > outside.w);
    assert_eq!(camera.project(EYE).to_vec4().w, 0.0);
    assert_eq!(camera.project(Point::new(0.0, 0.0, 6.0)).to_vec4().w, -1.0);
}

#[test]
fn local_to_clip_matches_a_rotated_camera_and_a_transformed_model() {
    let turn = UnitQuat::rotation_z(FRAC_PI_2).unwrap();
    let model = Transform::<LocalSpace, WorldSpace>::from_trs(
        Direction::new(2.0, -1.0, -3.0),
        turn,
        Vec3::new(2.0, 1.0, 1.0),
    )
    .unwrap();
    let eye = Point::new(4.0, 1.0, 0.0);
    let lens = Perspective::new(FRAC_PI_2, 2.0, 1.0, 2.0).unwrap();
    let yaw = UnitQuat::rotation_y(FRAC_PI_2).unwrap();
    let local = Point3::new(1.0, 0.0, 0.0);
    let world = model * local;
    // Local (1, 0, 0) becomes world (2, 1, -3), then view (3, 0, -2).
    let expected = Vec4::new(1.5, 0.0, 2.0, 2.0);
    for camera in [
        Camera::from_pose(eye, yaw, lens).unwrap(),
        Camera::look_at(eye, Point::new(3.0, 1.0, 0.0), UP, lens).unwrap(),
    ] {
        let mvp: Transform<LocalSpace, ClipSpace> = camera.view_projection() * model;
        assert_near(mvp * local, expected);
        assert_near(camera.project(world), expected);
        assert_near(camera.projection() * (camera.view() * world), expected);
    }
}

#[test]
fn camera_propagates_view_errors_and_checks_the_combined_matrix() {
    let lens = Perspective::new(FRAC_PI_2, 0.5, 1.0, 2.0).unwrap();
    let bad = Camera::look_at(EYE, EYE, UP, lens);
    assert_eq!(bad.unwrap_err(), CameraError::CoincidentEyeAndTarget);
    let bad = Camera::from_pose(Point::new(0.0, f32::NAN, 0.0), UnitQuat::IDENTITY, lens);
    assert_eq!(bad.unwrap_err(), CameraError::NonFiniteInput);

    // Both matrices fit individually, but the horizontal scale doubles the translation.
    let eye = Point::new(f32::MAX, 0.0, 0.0);
    let bad = Camera::from_pose(eye, UnitQuat::IDENTITY, lens);
    assert_eq!(bad.unwrap_err(), CameraError::UnrepresentableMatrix);
}

#[test]
fn replacing_the_lens_preserves_the_view_and_updates_both_projection_paths() {
    let eye = Point::new(4.0, 2.0, 1.0);
    let target = Point::new(3.0, 2.0, 1.0);
    let lens = Perspective::new(FRAC_PI_2, 1.0, 1.0, 11.0).unwrap();
    let camera = Camera::look_at(eye, target, UP, lens).unwrap();
    let wide = Perspective::new(FRAC_PI_2, 2.0, 1.0, 11.0).unwrap();
    let resized = camera.with_lens(wide).unwrap();

    assert_eq!(resized.view(), camera.view());
    assert_eq!(resized.projection(), wide.projection());
    // The camera looks along -X. This point is (2, 1, -5) in view space.
    let point = Point::new(-1.0, 3.0, -1.0);
    let expected = Vec4::new(1.0, 1.0, 4.4, 5.0);
    assert_near(resized.project(point), expected);
    assert_near(resized.view_projection() * point, expected);
    assert_near(camera.project(point), Vec4::new(2.0, 1.0, 4.4, 5.0));
}

#[test]
fn a_lens_that_overflows_the_combined_matrix_leaves_the_camera_usable() {
    let eye = Point::new(f32::MAX, 0.0, 0.0);
    let wide = Perspective::new(FRAC_PI_2, 2.0, 1.0, 2.0).unwrap();
    let camera = Camera::from_pose(eye, UnitQuat::IDENTITY, wide).unwrap();
    let narrow = Perspective::new(FRAC_PI_2, 0.5, 1.0, 2.0).unwrap();
    assert_eq!(
        camera.with_lens(narrow).unwrap_err(),
        CameraError::UnrepresentableMatrix
    );
    let point = Point::new(f32::MAX, 0.0, -1.0);
    assert_near(camera.project(point), Vec4::new(0.0, 0.0, 0.0, 1.0));
}

#[test]
fn a_custom_projection_can_shift_the_image_without_implementing_copy() {
    struct Shifted(Projection);

    impl CameraProjection for Shifted {
        fn projection(&self) -> Projection {
            self.0
        }
    }

    let lens = Perspective::new(FRAC_PI_2, 1.0, 1.0, 2.0).unwrap();
    let mut columns = lens.projection().to_mat4().to_cols();
    columns[2].x = -0.25;
    let shifted =
        Shifted(Projection::try_from_mat4(ascirox::math::Mat4::from_cols(columns)).unwrap());
    let camera = Camera::look_at(EYE, ORIGIN, UP, shifted).unwrap();
    let centered = camera.with_lens(Shifted(lens.projection())).unwrap();
    assert_eq!(centered.project(ORIGIN).to_vec4().x, 0.0);
    assert_eq!(camera.project(ORIGIN).to_vec4().x, 1.25);
    assert_eq!(camera.project(Point::new(0.0, 0.0, 1.0)).to_vec4().x, 1.0);
}
