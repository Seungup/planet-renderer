use glam::{DMat4, DVec2, DVec3};
use wasm_bindgen::prelude::*;

/// Camera state for the planet renderer
#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct Camera {
    /// Center point [longitude, latitude] in degrees
    center: DVec2,
    /// Zoom level (0-22)
    zoom: f64,
    /// Pitch angle in degrees (0-85)
    pitch: f64,
    /// Bearing/rotation in degrees (0-360)
    bearing: f64,
}

#[wasm_bindgen]
impl Camera {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            center: DVec2::ZERO,
            zoom: 0.0,
            pitch: 0.0,
            bearing: 0.0,
        }
    }

    #[wasm_bindgen(getter)]
    pub fn longitude(&self) -> f64 {
        self.center.x
    }

    #[wasm_bindgen(setter)]
    pub fn set_longitude(&mut self, lon: f64) {
        self.center.x = lon.clamp(-180.0, 180.0);
    }

    #[wasm_bindgen(getter)]
    pub fn latitude(&self) -> f64 {
        self.center.y
    }

    #[wasm_bindgen(setter)]
    pub fn set_latitude(&mut self, lat: f64) {
        self.center.y = lat.clamp(-90.0, 90.0);
    }

    #[wasm_bindgen(getter)]
    pub fn zoom(&self) -> f64 {
        self.zoom
    }

    #[wasm_bindgen(setter)]
    pub fn set_zoom(&mut self, zoom: f64) {
        self.zoom = zoom.clamp(0.0, 100.0);
    }

    #[wasm_bindgen(getter)]
    pub fn pitch(&self) -> f64 {
        self.pitch
    }

    #[wasm_bindgen(setter)]
    pub fn set_pitch(&mut self, pitch: f64) {
        self.pitch = pitch.clamp(0.0, 85.0);
    }

    #[wasm_bindgen(getter)]
    pub fn bearing(&self) -> f64 {
        self.bearing
    }

    #[wasm_bindgen(setter)]
    pub fn set_bearing(&mut self, bearing: f64) {
        self.bearing = bearing.rem_euclid(360.0);
    }
}

impl Camera {
    /// Get view matrix for 3D globe rendering
    pub fn view_matrix_globe(&self) -> DMat4 {
        let distance = self.zoom_to_distance();
        let pitch_rad = self.pitch.to_radians();
        let bearing_rad = self.bearing.to_radians();
        let lon_rad = self.center.x.to_radians();
        let lat_rad = self.center.y.to_radians();

        // Camera position in spherical coordinates
        let eye = DVec3::new(
            distance * lat_rad.cos() * lon_rad.sin(),
            distance * lat_rad.sin(),
            distance * lat_rad.cos() * lon_rad.cos(),
        );

        let target = DVec3::ZERO;
        let up = DVec3::Y;

        DMat4::look_at_rh(eye, target, up)
            * DMat4::from_rotation_x(-pitch_rad)
            * DMat4::from_rotation_z(bearing_rad)
    }

    fn zoom_to_distance(&self) -> f64 {
        // Earth radius ~6371km, base distance at zoom 0
        let base_distance = 40000.0;
        base_distance / (2.0_f64).powf(self.zoom)
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self::new()
    }
}
