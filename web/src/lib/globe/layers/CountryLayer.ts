import { PlanetRenderer } from 'planet-renderer';
import { BaseLayer } from '../Layer';

export class CountryLayer extends BaseLayer {
    private dataUrl: string;

    constructor(url: string = 'https://raw.githubusercontent.com/martynafford/natural-earth-geojson/refs/heads/master/10m/cultural/ne_10m_admin_0_countries.json') {
        super('countries', 'polygons');
        this.dataUrl = url;
    }

    async onAdd(renderer: PlanetRenderer): Promise<void> {
        try {
            const res = await fetch(this.dataUrl);
            const data = await res.json();

            const countryVertices: number[] = [];
            data.features.forEach((feature: any) => {
                const geometry = feature.geometry;
                const processRing = (ring: number[][]) => {
                    for (let i = 0; i < ring.length - 1; i++) {
                        const p1 = ring[i];
                        const p2 = ring[i + 1];
                        let lon1 = p1[0], lat1 = p1[1];
                        let lon2 = p2[0], lat2 = p2[1];

                        if (Math.abs(lon1 - lon2) > 180) {
                            if (lon1 > 0) {
                                const t = (180 - lon1) / (360 - (lon1 - lon2));
                                const latMid = lat1 + (lat2 - lat1) * t;
                                countryVertices.push(lat1, lon1, latMid, 180);
                                countryVertices.push(latMid, -180, lat2, lon2);
                            } else {
                                const t = (-180 - lon1) / (-360 - (lon1 - lon2));
                                const latMid = lat1 + (lat2 - lat1) * t;
                                countryVertices.push(lat1, lon1, latMid, -180);
                                countryVertices.push(latMid, 180, lat2, lon2);
                            }
                        } else {
                            countryVertices.push(lat1, lon1, lat2, lon2);
                        }
                    }
                };

                if (geometry.type === 'Polygon') {
                    geometry.coordinates.forEach((ring: number[][]) => processRing(ring));
                } else if (geometry.type === 'MultiPolygon') {
                    geometry.coordinates.forEach((polygon: number[][][]) => {
                        polygon.forEach(ring => processRing(ring));
                    });
                }
            });

            // @ts-ignore
            renderer.add_lines(new Float32Array(countryVertices), 1.0);
            // @ts-ignore
            if (renderer.fit_to_data) renderer.fit_to_data();

        } catch (err) {
            console.error("Failed to load country data:", err);
        }
    }

    onRemove(_renderer: PlanetRenderer): void {
        console.warn("CountryLayer remove not fully implemented in WASM renderer");
    }
}
