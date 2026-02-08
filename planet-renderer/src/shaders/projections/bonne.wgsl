fn get_bonne(pt: RotatedPoint) -> vec3<f32> {
    // Bonne Projection (Equal-Area)
    // rho = cot(phi1) + phi1 - phi
    // E = (lambda * cos(phi)) / rho
    // x = rho * sin(E)
    // y = cot(phi1) - rho * cos(E)
    
    // Using phi1 = 45 degrees (PI/4) as standard parallel for nice heart shape
    let phi1 = 0.78539816; 
    let cot_phi1 = 1.0; // cot(45 deg) = 1
    
    let rho = cot_phi1 + phi1 - pt.phi;
    
    if (abs(rho) < 0.0001) {
        return vec3<f32>(0.0, cot_phi1, pt.p.z);
    }
    
    let E = (pt.lambda * cos(pt.phi)) / rho;
    
    let x = rho * sin(E);
    // Standard Bonne places y=0 at phi1. We subtract phi1 from the offset to center the Equator (phi=0) at y=0.
    // y_equator = cot_phi1 - (cot_phi1 + phi1) = -phi1.
    // So we add phi1 to shift it up.
    let y = cot_phi1 - rho * cos(E) + phi1;
    
    return vec3<f32>(x, y, 0.0);
}
