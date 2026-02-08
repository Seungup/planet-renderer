fn get_equirectangular(pt: RotatedPoint) -> vec3<f32> {
    // Equirectangular (Plate Carrée)
    // x = lon
    // y = lat
    // Scale factor is 1.0 at the equator
    
    return vec3<f32>(pt.lambda, pt.phi, 0.0);
}
