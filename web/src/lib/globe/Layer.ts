import { PlanetRenderer } from 'planet-renderer';

export interface Layer {
    id: string;
    type: string;
    visible: boolean;

    onAdd(renderer: PlanetRenderer): void;
    onRemove(renderer: PlanetRenderer): void;
    onUpdate(renderer: PlanetRenderer, data?: any): void;
}

export abstract class BaseLayer implements Layer {
    id: string;
    type: string;
    visible: boolean = true;

    constructor(id: string, type: string) {
        this.id = id;
        this.type = type;
    }

    abstract onAdd(renderer: PlanetRenderer): void;
    abstract onRemove(renderer: PlanetRenderer): void;

    onUpdate(_renderer: PlanetRenderer, _data?: any): void {
        // Optional implementation
    }
}
