fn get_aitoff(pt: RotatedPoint) -> vec3<f32> {
    // Aitoff Projection
    // x = 2 * cos(phi) * sin(lambda/2) / sinc(alpha)
    // y = sin(phi) / sinc(alpha)
    // where cos(alpha) = cos(phi) * cos(lambda/2)
    
    let half_lambda = pt.lambda * 0.5;
    let cos_phi = cos(pt.phi);
    
    let cos_alpha = cos_phi * cos(half_lambda);
    let alpha = acos(clamp(cos_alpha, -1.0, 1.0));
    
    var sinc_alpha = 1.0;
    if (abs(alpha) > 0.0001) {
        sinc_alpha = sin(alpha) / alpha;
    }
    
    let x = 2.0 * cos_phi * sin(half_lambda) / sinc_alpha;
    let y = sin(pt.phi) / sinc_alpha;
    
    return vec3<f32>(x, y, 0.0);
}
