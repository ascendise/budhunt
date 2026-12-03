mod matrix;
#[cfg(feature = "test_utils")]
pub mod test_utils;
#[cfg(test)]
mod tests;
mod vector;

use std::f32::consts::PI;
use std::ops::Deref;

pub use matrix::Matrix4;
pub use vector::Vec;
pub use vector::Vec2;
pub use vector::Vec3;
pub use vector::Vec4;

#[macro_export]
macro_rules! vec2 {
    ($x:expr, $y:expr) => {{ $crate::math::Vec2::new($x, $y) }};
    ($x:expr) => {
        $crate::math::Vec2::new($x, $x)
    };
}

#[macro_export]
macro_rules! vec3 {
    ($x:expr, $y:expr, $z:expr) => {{ $crate::math::Vec3::new($x, $y, $z) }};
    ($x:expr, $y:expr) => {{ $crate::math::Vec3::new($x, $y, 0.0) }};
    ($x:expr) => {
        $crate::math::Vec3::new($x, $x, $x)
    };
}

#[macro_export]
macro_rules! vec4 {
    ($x:expr, $y:expr, $z:expr, $w:expr) => {{ $crate::math::Vec4::new($x, $y, $z, $w) }};
    ($vec3:expr, $w:expr) => {
        $crate::math::Vec4::new($vec3.x(), $vec3.y(), $vec3.z(), $w)
    };
    ($x:expr) => {
        $crate::math::Vec4::new($x, $x, $x, $x)
    };
}

pub fn vector_triple_product(v1: &Vec3, v2: &Vec3, v3: &Vec3) -> Vec3 {
    v1.cross(&v2.cross(v3))
}

pub fn perspective(fov: f32, aspect_ratio: f32, near: f32, far: f32) -> Matrix4 {
    let fov_tan = (fov / 2.0).tan();
    [
        [1.0 / (aspect_ratio * fov_tan), 0.0, 0.0, 0.0],
        [0.0, 1.0 / (fov_tan), 0.0, 0.0],
        [
            0.0,
            0.0,
            (far + near) / (near - far),
            (2.0 * far * near) / (near - far),
        ],
        [0.0, 0.0, -1.0, 0.0],
    ]
    .into()
}

pub fn orthographic(left: f32, right: f32, top: f32, bottom: f32, near: f32, far: f32) -> Matrix4 {
    [
        [
            2.0 / (right - left),
            0.0,
            0.0,
            -(right + left) / (right - left),
        ],
        [
            0.0,
            2.0 / (top - bottom),
            0.0,
            -(top + bottom) / (top - bottom),
        ],
        [0.0, 0.0, -2.0 / (far - near), -(far + near) / (far - near)],
        [0.0, 0.0, 0.0, 1.0],
    ]
    .into()
}

/// Calculates translation matrix to transform models from world to view space
pub fn look_at(eye: &Vec3, center: &Vec3, up: &Vec3) -> Matrix4 {
    let direction = (eye - center).normalize();
    let rotation = look_at_rotation(&direction, up);
    let translation = look_at_translation(eye);
    rotation * translation
}

fn look_at_rotation(direction: &Vec3, up: &Vec3) -> Matrix4 {
    let right = up.cross(direction).normalize();
    let up = direction.cross(&right);
    let rotation: Matrix4 = [
        [right.x(), right.y(), right.z(), 0.0],
        [up.x(), up.y(), up.z(), 0.0],
        [direction.x(), direction.y(), direction.z(), 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
    .into();
    rotation
}

fn look_at_translation(eye: &Vec3) -> Matrix4 {
    let mut translation = Matrix4::new(1.0);
    translation[0][3] = -eye.x();
    translation[1][3] = -eye.y();
    translation[2][3] = -eye.z();
    translation
}

/// Calculates rotation matrix for transforming models based on camera direction
pub fn rotation_fpv(direction: &Vec3) -> Matrix4 {
    let up = vec3!(0.0, 1.0, 0.0);
    let direction = direction.normalize();
    look_at_rotation(&-direction, &up).inverse()
}

pub const fn radians(degree: f32) -> f32 {
    PI / 180.0 * degree
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Radians(f32);
impl Radians {
    pub const fn from_degrees(degree: f32) -> Radians {
        Radians(radians(degree))
    }
}
impl From<f32> for Radians {
    fn from(value: f32) -> Self {
        Radians(value)
    }
}
impl Deref for Radians {
    type Target = f32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Creates a rotation matrix for transforming a model around the three axises x,y,z
pub fn rotation(radians: &Vec3) -> Matrix4 {
    Matrix4::new(1.0) * rotation_x(radians.x()) * rotation_y(radians.y()) * rotation_z(radians.z())
}

fn rotation_x(radians: f32) -> Matrix4 {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, radians.cos(), radians.sin(), 0.0],
        [0.0, -radians.sin(), radians.cos(), 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
    .into()
}

fn rotation_y(radians: f32) -> Matrix4 {
    [
        [radians.cos(), 0.0, -radians.sin(), 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [radians.sin(), 0.0, radians.cos(), 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
    .into()
}

fn rotation_z(radians: f32) -> Matrix4 {
    [
        [radians.cos(), radians.sin(), 0.0, 0.0],
        [-radians.sin(), radians.cos(), 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
    .into()
}

pub struct Quat4 {
    w: f32,
    x: f32,
    y: f32,
    z: f32,
}
impl Quat4 {
    pub fn new(w: f32, x: f32, y: f32, z: f32) -> Self {
        Self { w, x, y, z }
    }

    pub fn rotation_matrix(&self) -> Matrix4 {
        let quat = self.normalize();
        [
            [
                quat.w.powi(2) + quat.x.powi(2) - quat.y.powi(2) - quat.z.powi(2),
                2.0 * ((quat.x * quat.y) - (quat.w * quat.z)),
                2.0 * ((quat.w * quat.y) + quat.x * quat.z),
                0.0,
            ],
            [
                2.0 * ((quat.x * quat.y) + (quat.w * quat.z)),
                quat.w.powi(2) - quat.x.powi(2) + quat.y.powi(2) - quat.z.powi(2),
                2.0 * ((quat.y * quat.z) - (quat.w * quat.x)),
                0.0,
            ],
            [
                2.0 * (quat.x * quat.z - (quat.w * quat.y)),
                2.0 * ((quat.w * quat.z) + (quat.y * quat.z)),
                quat.w.powi(2) - quat.x.powi(2) - quat.y.powi(2) + quat.z.powi(2),
                0.0,
            ],
            [0.0, 0.0, 0.0, 1.0],
        ]
        .into()
    }

    fn normalize(&self) -> Self {
        todo!()
    }
}
