use crate::{
    assert_float_eq,
    math::{Matrix4, Quat4},
};
use pretty_assertions::assert_eq;

#[test]
pub fn quat4_should_be_converted_into_rotation_matrix() {
    // Arrange
    let quat4 = Quat4::new(2.0, 3.0, 4.0, 1.0);
    // Act
    let rotation_matrix = quat4.rotation_matrix();
    // Assert
    let expected_rotation_matrix: Matrix4 = [
        [-(2.0 / 15.0), 2.0 / 3.0, 11.0 / 15.0, 0.0],
        [14.0 / 15.0, 1.0 / 3.0, -(2.0 / 15.0), 0.0],
        [-(1.0 / 3.0), 2.0 / 3.0, -(2.0 / 3.0), 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
    .into();
    let expected_rotation_matrix = expected_rotation_matrix.transpose();
    assert_float_eq!(Matrix4 expected_rotation_matrix, rotation_matrix);
}
