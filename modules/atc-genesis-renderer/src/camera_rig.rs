use crate::Camera;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraMode {
    FirstPerson,
    ThirdPerson,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraRigConfig {
    pub eye_height: f32,
    pub target_height: f32,
    pub third_person_distance: f32,
    pub shoulder_offset: f32,
    pub sensitivity: f32,
    pub min_pitch: f32,
    pub max_pitch: f32,
    pub fov_y_radians: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for CameraRigConfig {
    fn default() -> Self {
        Self {
            eye_height: 1.65,
            target_height: 1.4,
            third_person_distance: 4.5,
            shoulder_offset: 0.65,
            sensitivity: 0.0025,
            min_pitch: -1.2,
            max_pitch: 1.2,
            fov_y_radians: 75.0_f32.to_radians(),
            near: 0.1,
            far: 2_000.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraRig {
    mode: CameraMode,
    yaw: f32,
    pitch: f32,
    config: CameraRigConfig,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self::new(CameraMode::ThirdPerson, CameraRigConfig::default())
    }
}

impl CameraRig {
    pub fn new(mode: CameraMode, config: CameraRigConfig) -> Self {
        let min_pitch = finite_or(config.min_pitch, -1.2).clamp(-1.55, 1.55);
        let max_pitch = finite_or(config.max_pitch, 1.2).clamp(min_pitch, 1.55);
        let mut config = config;
        config.eye_height = finite_nonnegative(config.eye_height, 1.65);
        config.target_height = finite_nonnegative(config.target_height, 1.4);
        config.third_person_distance =
            finite_nonnegative(config.third_person_distance, 4.5).max(0.1);
        config.shoulder_offset = finite_or(config.shoulder_offset, 0.65);
        config.sensitivity = finite_nonnegative(config.sensitivity, 0.0025);
        config.min_pitch = min_pitch;
        config.max_pitch = max_pitch;
        config.fov_y_radians = finite_or(config.fov_y_radians, 75.0_f32.to_radians())
            .clamp(0.1, std::f32::consts::PI - 0.1);
        config.near = finite_nonnegative(config.near, 0.1).max(0.001);
        config.far = finite_nonnegative(config.far, 2_000.0).max(config.near + 0.1);
        Self {
            mode,
            yaw: 0.0,
            pitch: 0.0,
            config,
        }
    }

    pub fn mode(&self) -> CameraMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: CameraMode) {
        self.mode = mode;
    }

    pub fn toggle_mode(&mut self) -> CameraMode {
        self.mode = match self.mode {
            CameraMode::FirstPerson => CameraMode::ThirdPerson,
            CameraMode::ThirdPerson => CameraMode::FirstPerson,
        };
        self.mode
    }

    pub fn rotate(&mut self, delta_x: f32, delta_y: f32) {
        if !delta_x.is_finite() || !delta_y.is_finite() {
            return;
        }
        self.yaw = (self.yaw + delta_x * self.config.sensitivity)
            .rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch - delta_y * self.config.sensitivity)
            .clamp(self.config.min_pitch, self.config.max_pitch);
    }

    pub fn camera(&self, focus: [f32; 3]) -> Camera {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();
        let forward = [sin_yaw * cos_pitch, sin_pitch, -cos_yaw * cos_pitch];
        let right = [cos_yaw, 0.0, sin_yaw];
        let target = match self.mode {
            CameraMode::FirstPerson => [
                focus[0],
                focus[1] + self.config.eye_height,
                focus[2],
            ],
            CameraMode::ThirdPerson => [
                focus[0],
                focus[1] + self.config.target_height,
                focus[2],
            ],
        };
        let position = match self.mode {
            CameraMode::FirstPerson => target,
            CameraMode::ThirdPerson => [
                target[0] - forward[0] * self.config.third_person_distance
                    + right[0] * self.config.shoulder_offset,
                target[1] - forward[1] * self.config.third_person_distance,
                target[2] - forward[2] * self.config.third_person_distance
                    + right[2] * self.config.shoulder_offset,
            ],
        };
        Camera {
            position,
            forward,
            fov_y_radians: self.config.fov_y_radians,
            near: self.config.near,
            far: self.config.far,
        }
    }
}

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        fallback
    }
}

fn finite_nonnegative(value: f32, fallback: f32) -> f32 {
    finite_or(value, fallback).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_camera_rig_is_third_person() {
        let rig = CameraRig::default();
        assert_eq!(rig.mode(), CameraMode::ThirdPerson);
        let camera = rig.camera([0.0; 3]);
        assert!(camera.position[2] > 0.0);
        assert!((camera.position[1] - 1.4).abs() < 0.0001);
    }

    #[test]
    fn perspective_can_be_toggled_without_losing_look_state() {
        let mut rig = CameraRig::default();
        rig.rotate(120.0, -40.0);
        let before = rig.camera([1.0, 2.0, 3.0]);
        assert_eq!(rig.toggle_mode(), CameraMode::FirstPerson);
        let first = rig.camera([1.0, 2.0, 3.0]);
        assert_eq!(first.position, [1.0, 3.65, 3.0]);
        assert_eq!(first.forward, before.forward);
        assert_eq!(rig.toggle_mode(), CameraMode::ThirdPerson);
    }

    #[test]
    fn pitch_is_clamped_and_non_finite_input_is_ignored() {
        let mut rig = CameraRig::default();
        rig.rotate(0.0, -100_000.0);
        let upper = rig.camera([0.0; 3]).forward[1];
        assert!(upper <= rig.config.max_pitch.sin() + 0.0001);
        let before = rig.camera([0.0; 3]);
        rig.rotate(f32::NAN, f32::INFINITY);
        assert_eq!(rig.camera([0.0; 3]), before);
    }

    #[test]
    fn invalid_configuration_is_sanitized() {
        let rig = CameraRig::new(
            CameraMode::FirstPerson,
            CameraRigConfig {
                eye_height: f32::NAN,
                third_person_distance: -5.0,
                near: 10.0,
                far: 1.0,
                ..Default::default()
            },
        );
        let camera = rig.camera([0.0; 3]);
        assert_eq!(camera.position[1], 1.65);
        assert!(camera.far > camera.near);
    }
}
