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
/// The combined transform is computed once at construction. Create a new
/// camera when the pose or projection changes.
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
