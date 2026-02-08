/**
 * PBF (Protocol Buffer) decoder for Mapbox Vector Tiles
 */

// Geometry types in MVT
export enum GeomType {
    Unknown = 0,
    Point = 1,
    LineString = 2,
    Polygon = 3,
}

export interface VectorFeature {
    id?: number;
    type: GeomType;
    properties: Record<string, unknown>;
    geometry: number[][][]; // rings of coordinates
}

export interface VectorLayer {
    name: string;
    extent: number;
    features: VectorFeature[];
}

export interface VectorTile {
    layers: Map<string, VectorLayer>;
}

/**
 * Simple PBF decoder for MVT format
 * Full implementation would use a proper protobuf library
 */
export class PbfDecoder {
    private data: DataView;
    private pos: number = 0;

    constructor(buffer: ArrayBuffer) {
        this.data = new DataView(buffer);
    }

    /**
     * Decode a Mapbox Vector Tile
     */
    decode(): VectorTile {
        const tile: VectorTile = {
            layers: new Map(),
        };

        // Simplified decoder - full implementation would parse protobuf
        // For now, return empty tile structure
        console.log('PBF decode called, buffer size:', this.data.byteLength);

        return tile;
    }

    private readVarint(): number {
        let result = 0;
        let shift = 0;
        let byte: number;

        do {
            byte = this.data.getUint8(this.pos++);
            result |= (byte & 0x7f) << shift;
            shift += 7;
        } while (byte >= 0x80);

        return result;
    }

    private readSVarint(): number {
        const val = this.readVarint();
        return val % 2 === 0 ? val / 2 : -(val + 1) / 2;
    }
}

/**
 * Decode command sequence to coordinates
 */
export function decodeGeometry(
    commands: number[],
    extent: number
): number[][][] {
    const rings: number[][][] = [];
    let currentRing: number[][] = [];
    let x = 0;
    let y = 0;
    let i = 0;

    while (i < commands.length) {
        const cmdInt = commands[i++];
        const cmd = cmdInt & 0x7;
        const count = cmdInt >> 3;

        if (cmd === 1) {
            // MoveTo
            for (let j = 0; j < count; j++) {
                x += zigzagDecode(commands[i++]);
                y += zigzagDecode(commands[i++]);
                currentRing = [[x / extent, y / extent]];
            }
        } else if (cmd === 2) {
            // LineTo
            for (let j = 0; j < count; j++) {
                x += zigzagDecode(commands[i++]);
                y += zigzagDecode(commands[i++]);
                currentRing.push([x / extent, y / extent]);
            }
        } else if (cmd === 7) {
            // ClosePath
            if (currentRing.length > 0) {
                rings.push(currentRing);
                currentRing = [];
            }
        }
    }

    if (currentRing.length > 0) {
        rings.push(currentRing);
    }

    return rings;
}

function zigzagDecode(n: number): number {
    return (n >>> 1) ^ -(n & 1);
}
