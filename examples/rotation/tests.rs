use std::collections::HashSet;

use super::*;

#[test]
fn models_share_vertices_and_close_every_edge_including_both_tube_seams() {
    for (mesh, vertices, triangles) in [
        (geometry::cube().unwrap(), 8, 12),
        (geometry::torus().unwrap(), 48 * 16, 2 * 48 * 16),
        (geometry::trefoil().unwrap(), 96 * 12, 2 * 96 * 12),
    ] {
        assert_eq!(mesh.positions().len(), vertices);
        assert_eq!(mesh.triangles().len(), triangles);
        assert_closed(&mesh);
    }
    assert_closed(&tesseract::mesh(FRAC_PI_4).unwrap());
}

fn assert_closed(mesh: &Mesh) {
    let mut used = HashSet::new();
    let mut edges = HashSet::new();
    for face in mesh.triangles() {
        let [a, b, c] = face.indices();
        used.extend([a, b, c]);
        for edge in [(a, b), (b, c), (c, a)] {
            assert!(edges.insert(edge), "repeated directed edge {edge:?}");
        }
    }
    assert_eq!(used.len(), mesh.positions().len());
    for &(a, b) in &edges {
        assert!(edges.contains(&(b, a)), "open edge ({a}, {b})");
    }
}

#[test]
fn closed_models_have_outward_winding() {
    for model in models().unwrap() {
        let mesh = model.mesh(0.0).unwrap();
        // Each oriented triangle contributes a signed tetrahedron relative
        // to the origin. Their volumes sum to a positive value for outward faces.
        let mut volume_times_six = 0.0;
        for i in 0..mesh.triangles().len() {
            let [a, b, c] = mesh.triangle_positions(i).unwrap().map(|p| p.to_vec3());
            volume_times_six += f64::from(a.dot(b.cross(c)));
        }
        assert!(volume_times_six > 0.0, "{}", model.name);
    }
}

fn snapshot(demo: &mut Demo, seconds: u64) -> String {
    let mut bytes = Vec::new();
    demo.draw(Duration::from_secs(seconds), &mut bytes).unwrap();
    String::from_utf8(bytes).unwrap()
}

fn shade_count(image: &[u8]) -> usize {
    image
        .iter()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect::<HashSet<_>>()
        .len()
}

#[test]
fn all_models_use_the_selected_ramp() {
    let mut demo = Demo::new().unwrap();
    demo.ramp = GlyphRamp::new("!").unwrap();
    for i in 0..demo.models.len() {
        let frame = snapshot(&mut demo, i as u64 * SECONDS_PER_MODEL);
        let image = &frame.as_bytes()[..HEIGHT * (WIDTH + 1)];
        assert!(image.contains(&b'!'));
        assert!(image.iter().all(|b| matches!(b, b'!' | b' ' | b'\n')));
    }
}

#[test]
fn opposite_lights_swap_the_shades_of_the_two_visible_cube_faces() {
    let mut demo = Demo::new().unwrap();
    demo.models[0].rotation = |_| UnitQuat::rotation_y(FRAC_PI_4).unwrap();
    demo.ramp = GlyphRamp::new(".#").unwrap();
    for (x, left, right) in [(1.0, b'.', b'#'), (-1.0, b'#', b'.')] {
        demo.light = DirectionalLight::new(Direction::new(x, 0.0, 0.0), 0.0).unwrap();
        let frame = snapshot(&mut demo, 0);
        let row = frame.lines().nth(HEIGHT / 2).unwrap().as_bytes();
        assert_eq!(row[WIDTH / 2 - 1], left);
        assert_eq!(row[WIDTH / 2], right);
    }
}

#[test]
fn full_ambient_light_preserves_coverage_and_selects_the_brightest_glyph() {
    let mut demo = Demo::new().unwrap();
    let original = demo.light;
    for i in 0..demo.models.len() {
        let time = i as u64 * SECONDS_PER_MODEL;
        demo.light = original;
        let shaded = snapshot(&mut demo, time);
        demo.light = DirectionalLight::new(original.direction(), 1.0).unwrap();
        let flat = snapshot(&mut demo, time);
        for (before, after) in shaded.bytes().zip(flat.bytes()).take(HEIGHT * (WIDTH + 1)) {
            assert_eq!(
                after,
                if before.is_ascii_whitespace() {
                    before
                } else {
                    b'@'
                }
            );
        }
    }
}

#[test]
fn every_model_rotates_and_has_multiple_shades() {
    let mut demo = Demo::new().unwrap();
    for (i, name) in ["CUBE", "TORUS", "TREFOIL KNOT", "TESSERACT (4D -> 3D)"]
        .iter()
        .enumerate()
    {
        let start = i as u64 * SECONDS_PER_MODEL;
        let first = snapshot(&mut demo, start);
        let second = snapshot(&mut demo, start + 1);
        let rows: Vec<_> = first.lines().collect();
        assert_eq!(rows.len(), HEIGHT + 1);
        assert!(rows.iter().all(|row| row.len() == WIDTH));
        assert!(rows[HEIGHT].trim_end().ends_with(name));
        let image = &first.as_bytes()[..HEIGHT * (WIDTH + 1)];
        assert!(shade_count(image) >= 3);
        assert_ne!(image, &second.as_bytes()[..image.len()]);
    }
}

#[test]
fn cube_keeps_contrasting_faces_throughout_the_turn() {
    let mut demo = Demo::new().unwrap();
    let mut bytes = Vec::new();
    for step in 0..SECONDS_PER_MODEL * 10 {
        bytes.clear();
        demo.draw(Duration::from_millis(step * 100), &mut bytes)
            .unwrap();
        let image = &bytes[..HEIGHT * (WIDTH + 1)];
        assert!(shade_count(image) >= 2);
    }
}

#[test]
fn the_tesseract_stays_visible_and_clear_of_the_frame_border() {
    let mut demo = Demo::new().unwrap();
    let start = Duration::from_secs(3 * SECONDS_PER_MODEL);
    let mut bytes = Vec::new();
    for step in 0..SECONDS_PER_MODEL * FPS {
        bytes.clear();
        let time = start + Duration::from_secs_f64(step as f64 / FPS as f64);
        demo.draw(time, &mut bytes).unwrap();
        let image = &bytes[..HEIGHT * (WIDTH + 1)];
        assert!(shade_count(image) >= 3, "frame {step}");
        for (y, row) in image.chunks_exact(WIDTH + 1).enumerate() {
            if y == 0 || y == HEIGHT - 1 {
                assert_eq!(&row[..WIDTH], &[b' '; WIDTH], "frame {step}");
            }
            assert_eq!((row[0], row[WIDTH - 1]), (b' ', b' '), "frame {step}");
        }
    }
}

#[test]
fn loop_starts_with_a_clean_frame() {
    let mut demo = Demo::new().unwrap();
    let first = snapshot(&mut demo, 0);
    let period = demo.models.len() as u64 * SECONDS_PER_MODEL;
    snapshot(&mut demo, period - 1);
    assert_eq!(first, snapshot(&mut demo, period));
}
