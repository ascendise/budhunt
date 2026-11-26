use crate::math;

#[derive(Debug, Clone, PartialEq)]
pub struct Animation {
    pub keyframes: Vec<Keyframe>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Keyframe {
    pub timestamp: f32,
    pub transform: Transform,
    pub node: usize,
}
impl Keyframe {
    pub fn combine(keyframes: &[Keyframe]) -> Keyframe {
        if keyframes.is_empty() {
            panic!("expected non-empty list of keyframes to combine")
        }
        let mut transform = Transform::default();
        for keyframe in keyframes {
            if keyframe.transform.translation != Default::default() {
                transform.translation = keyframe.transform.translation;
            } else if keyframe.transform.rotation != Default::default() {
                transform.rotation = keyframe.transform.rotation;
            } else if keyframe.transform.scaling != Default::default() {
                transform.scaling = keyframe.transform.scaling;
            }
        }
        let mut keyframe = keyframes.first().unwrap().clone();
        keyframe.transform = transform;
        keyframe
    }
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct Transform {
    pub translation: math::Vec3,
    pub rotation: math::Vec4,
    pub scaling: math::Vec3,
}
impl Transform {
    pub fn translation(translation: math::Vec3) -> Self {
        Self {
            translation,
            rotation: Default::default(),
            scaling: Default::default(),
        }
    }
    pub fn rotation(rotation: math::Vec4) -> Self {
        Self {
            translation: Default::default(),
            rotation,
            scaling: Default::default(),
        }
    }
    pub fn scaling(scaling: math::Vec3) -> Self {
        Self {
            translation: Default::default(),
            rotation: Default::default(),
            scaling,
        }
    }
}
