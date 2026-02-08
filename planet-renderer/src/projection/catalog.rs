use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
pub struct ProjectionMetadata {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
}

pub fn get_available_projections() -> Vec<ProjectionMetadata> {
    vec![
        ProjectionMetadata {
            id: "orthographic".to_string(),
            name: "Orthographic".to_string(),
            category: "Azimuthal".to_string(),
            description: "Perspective view from infinite distance".to_string(),
        },
        ProjectionMetadata {
            id: "stereographic".to_string(),
            name: "Stereographic".to_string(),
            category: "Azimuthal".to_string(),
            description: "Conformal projection, preserves angles".to_string(),
        },
        ProjectionMetadata {
            id: "mercator".to_string(),
            name: "Mercator".to_string(),
            category: "Cylindrical".to_string(),
            description: "Conformal, standard for navigation".to_string(),
        },
        ProjectionMetadata {
            id: "miller".to_string(),
            name: "Miller".to_string(),
            category: "Cylindrical".to_string(),
            description: "Modified Mercator with less polar distortion".to_string(),
        },
        ProjectionMetadata {
            id: "equal_earth".to_string(),
            name: "Equal Earth".to_string(),
            category: "Pseudocylindrical".to_string(),
            description: "Equal-area, visually pleasing".to_string(),
        },
        ProjectionMetadata {
            id: "winkel_tripel".to_string(),
            name: "Winkel Tripel".to_string(),
            category: "Pseudocylindrical".to_string(),
            description: "Low distortion, arithmetic mean of two projections".to_string(),
        },
        ProjectionMetadata {
            id: "mollweide".to_string(),
            name: "Mollweide".to_string(),
            category: "Pseudocylindrical".to_string(),
            description: "Equal-area, elliptic representation".to_string(),
        },
        ProjectionMetadata {
            id: "sinusoidal".to_string(),
            name: "Sinusoidal".to_string(),
            category: "Pseudocylindrical".to_string(),
            description: "Equal-area, pointed poles".to_string(),
        },
        ProjectionMetadata {
            id: "equirectangular".to_string(),
            name: "Equirectangular".to_string(),
            category: "Cylindrical".to_string(),
            description: "Simple plate carrée projection".to_string(),
        },
        ProjectionMetadata {
            id: "gall_peters".to_string(),
            name: "Gall-Peters".to_string(),
            category: "Cylindrical".to_string(),
            description: "Equal-area cylindrical projection".to_string(),
        },
        ProjectionMetadata {
            id: "eckert_iv".to_string(),
            name: "Eckert IV".to_string(),
            category: "Pseudocylindrical".to_string(),
            description: "Equal-area, capsule shape".to_string(),
        },
        ProjectionMetadata {
            id: "robinson".to_string(),
            name: "Robinson".to_string(),
            category: "Pseudocylindrical".to_string(),
            description: "Compromise projection, natural look".to_string(),
        },
        ProjectionMetadata {
            id: "aitoff".to_string(),
            name: "Aitoff".to_string(),
            category: "Modified Azimuthal".to_string(),
            description: "Elegant oval shaped compromise projection".to_string(),
        },
        ProjectionMetadata {
            id: "hammer".to_string(),
            name: "Hammer".to_string(),
            category: "Modified Azimuthal".to_string(),
            description: "Equal-area projection with oval shape".to_string(),
        },
        ProjectionMetadata {
            id: "kavrayskiy_vii".to_string(),
            name: "Kavrayskiy VII".to_string(),
            category: "Pseudocylindrical".to_string(),
            description: "Well-balanced pseudocylindrical projection".to_string(),
        },
        ProjectionMetadata {
            id: "wagner_vi".to_string(),
            name: "Wagner VI".to_string(),
            category: "Pseudocylindrical".to_string(),
            description: "Simple pseudocylindrical compromise".to_string(),
        },
        ProjectionMetadata {
            id: "bonne".to_string(),
            name: "Bonne".to_string(),
            category: "Pseudoconic".to_string(),
            description: "Equal-area heart-shaped projection".to_string(),
        },
    ]
}
