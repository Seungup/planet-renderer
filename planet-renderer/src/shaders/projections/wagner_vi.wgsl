fn get_wagner_vi(pt: RotatedPoint) -> vec3<f32> {
    // Wagner VI Projection
    // x = lambda * cos(phi/2)
    // y = phi
    
    let x = pt.lambda * cos(pt.phi * 0.5);
    let y = pt.phi;
    
    return vec3<f32>(x, y, 0.0);
}
