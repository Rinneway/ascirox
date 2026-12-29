//! Viewport configuration and software rendering stages.

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "The draw pipeline will call the clippers")
)]
mod clip;
mod error;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "The draw pipeline will normalize clipped vertices"
    )
)]
mod ndc;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "The rasterizers will consume screen coordinates")
)]
mod screen;
mod viewport;

pub use error::ViewportError;
pub use viewport::Viewport;
