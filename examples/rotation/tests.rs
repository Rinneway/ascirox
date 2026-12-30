use std::collections::HashSet;

use super::*;

#[test]
fn tube_faces_share_edges_including_both_seams() {
    for (faces, sides) in [
        (geometry::torus().unwrap(), 16),
        (geometry::trefoil().unwrap(), 12),
    ] {
        assert!(!faces.is_empty());
        for (i, face) in faces.iter().enumerate() {
            let corners = face.mesh.positions();
            let next_ring = faces[(i + sides) % faces.len()].mesh.positions();
            let next_side = faces[i / sides * sides + (i + 1) % sides].mesh.positions();
            assert_eq!(corners[1], next_ring[0]);
            assert_eq!(corners[2], next_ring[3]);
            assert_eq!(corners[3], next_side[0]);
            assert_eq!(corners[2], next_side[1]);
        }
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
fn every_model_rotates_and_has_multiple_shades() {
    let mut demo = Demo::new().unwrap();
    for (i, name) in ["CUBE", "TORUS", "TREFOIL KNOT"].iter().enumerate() {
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
fn loop_starts_with_a_clean_frame() {
    let mut demo = Demo::new().unwrap();
    let first = snapshot(&mut demo, 0);
    let period = demo.models.len() as u64 * SECONDS_PER_MODEL;
    snapshot(&mut demo, period - 1);
    assert_eq!(first, snapshot(&mut demo, period));
}
