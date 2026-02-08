import { PlanetRenderer } from 'planet-renderer';
import { BaseLayer } from '../Layer';

export class GridLayer extends BaseLayer {
    constructor() {
        super('grid', 'lines');
    }

    onAdd(renderer: PlanetRenderer): void {
        const gridVertices: number[] = [];
        const step = 15;
        const subStep = 0.5;

        for (let lat = -90; lat <= 90; lat += step) {
            for (let lon = -180; lon < 180; lon += subStep) {
                gridVertices.push(lat, lon, lat, lon + subStep);
            }
        }
        for (let lon = -180; lon < 180; lon += step) {
            for (let lat = -90; lat < 90; lat += subStep) {
                gridVertices.push(lat, lon, lat + subStep, lon);
            }
        }
        // @ts-ignore
        renderer.add_lines(new Float32Array(gridVertices), 0.0);
    }

    onRemove(_renderer: PlanetRenderer): void {
        // TODO: Implement remove_lines in renderer if needed, or clear all
        // For now, we assume layers are addictive in this simple renderer
        console.warn("GridLayer remove not fully implemented in WASM renderer");
    }
}
