//! Right-handed cameras looking along negative Z in view space.

mod error;
mod perspective;
mod view;

use crate::math::{
    ClipPosition, ClipSpace, Direction, Point, Projection, Transform, UnitQuat, WorldSpace,
};

pub use error::CameraError;
pub use perspective::Perspective;
pub use view::View;

/// Supplies a transform from view space to homogeneous clip space.
pub trait CameraProjection {
    /// Returns the same finite projection for the lifetime of this model.
    /// The visible depth range is `0 <= z <= w` before perspective division.
    fn projection(&self) -> Projection;
}

/// A world-space camera with a fixed pose and projection model.
///
/// The combined transform is computed once at construction. Use
/// [Self::with_lens] to change the projection while keeping the same pose.
#[derive(Debug, Clone, Copy)]
pub struct Camera<P> {
    view: View,
    lens: P,
    view_projection: Transform<WorldSpace, ClipSpace>,
}

impl<P: CameraProjection> Camera<P> {
    /// Aims the camera at a world-space target. See [View::look_at] for
    /// the requirements on the up hint and the viewing direction.
    /// Also rejects a combined matrix that overflows `f32`.
    pub fn look_at(
        eye: Point<WorldSpace>,
        target: Point<WorldSpace>,
        up: Direction<WorldSpace>,
        lens: P,
    ) -> Result<Self, CameraError> {
        Self::from_view(View::look_at(eye, target, up)?, lens)
    }

    /// Places the camera using a camera-to-world orientation. See [View::from_pose].
    /// Also rejects a combined matrix that overflows `f32`.
    pub fn from_pose(
        eye: Point<WorldSpace>,
        orientation: UnitQuat,
        lens: P,
    ) -> Result<Self, CameraError> {
        Self::from_view(View::from_pose(eye, orientation)?, lens)
    }

    /// Returns a new camera with the same view and a replacement lens of type `P`.
    /// The original camera stays usable even if the lens does not implement `Clone`.
    ///
    /// # Examples
    ///
    /// Keep the vertical field of view when the viewport gets wider.
    ///
    /// ```rust
    /// use ascirox::camera::{Camera, Perspective};
    /// use ascirox::math::{Point, UnitQuat};
    /// use ascirox::renderer::Viewport;
    /// use std::f32::consts::FRAC_PI_4;
    ///
    /// let grid = Viewport::new(100, 40)?;
    /// let lens = Perspective::new(FRAC_PI_4, grid.aspect_ratio(), 0.1, 50.0)?;
    /// let eye = Point::new(0.0, 0.0, 5.0);
    /// let camera = Camera::from_pose(eye, UnitQuat::IDENTITY, lens)?;
    ///
    /// let new_grid = Viewport::new(160, 40)?;
    /// let new_lens = Perspective::new(FRAC_PI_4, new_grid.aspect_ratio(), 0.1, 50.0)?;
    /// let wider = camera.with_lens(new_lens)?;
    /// assert_eq!(wider.view(), camera.view());
    /// assert_ne!(wider.projection(), camera.projection());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [CameraError::UnrepresentableMatrix] if the new
    /// `projection * view` matrix overflows `f32`.
    pub fn with_lens(&self, lens: P) -> Result<Self, CameraError> {
        Self::from_view(self.view, lens)
    }

    fn from_view(view: View, lens: P) -> Result<Self, CameraError> {
        let view_projection = lens.projection() * view;
        if !view_projection.to_mat4().is_finite() {
            return Err(CameraError::UnrepresentableMatrix);
        }
        Ok(Self {
            view,
            lens,
            view_projection,
        })
    }

    /// Maps world points to coordinates relative to the eye.
    pub const fn view(&self) -> View {
        self.view
    }

    /// Maps view-space points to homogeneous clip coordinates.
    pub fn projection(&self) -> Projection {
        self.lens.projection()
    }

    /// Returns the cached `projection * view` transform. Its coefficients
    /// round to `f32`. Prefer [Self::project] for points near a clip plane.
    pub const fn view_projection(&self) -> Transform<WorldSpace, ClipSpace> {
        self.view_projection
    }

    /// Projects a world point in camera-relative coordinates without
    /// clipping or dividing by `w`.
    ///
    /// ```compile_fail
    /// use ascirox::camera::{Camera, Perspective};
    /// use ascirox::math::Point3;
    /// fn skip_model(camera: &Camera<Perspective>, local: Point3) {
    ///     let _ = camera.project(local);
    /// }
    /// ```
    pub fn project(&self, point: Point<WorldSpace>) -> ClipPosition {
        self.projection()
            .project_after(self.view, self.view_projection, point)
    }
}
