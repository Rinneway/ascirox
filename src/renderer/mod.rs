//! Internal stages of the software renderer.

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "The draw pipeline will call the clippers")
)]
mod clip;
