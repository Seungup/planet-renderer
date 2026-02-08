fn get_hammer(pt: RotatedPoint) -> vec3<f32> {
    // Hammer Projection (Equal-Area)
    // x = 2 * sqrt(2) * cos(phi) * sin(lambda/2) / sqrt(1 + cos(phi) * cos(lambda/2))
    // y = sqrt(2) * sin(phi) / sqrt(1 + cos(phi) * cos(lambda/2))
    
    let half_lambda = pt.lambda * 0.5;
    let cos_phi = cos(pt.phi);
    let sin_phi = sin(pt.phi);
    
    let d = sqrt(1.0 + cos_phi * cos(half_lambda));
    
    let x = 2.828427 * cos_phi * sin(half_lambda) / d;
    let y = 1.414213 * sin_phi / d;
    
    return vec3<f32>(x, y, 0.0);
}
