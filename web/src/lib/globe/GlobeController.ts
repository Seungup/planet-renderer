import init, { PlanetRenderer } from 'planet-renderer';
import type { Layer } from './Layer';

export interface GlobeControllerOptions {
    canvas: HTMLCanvasElement;
    wasmUrl?: string;
    onReady?: () => void;
}

export class GlobeController {
    private renderer: PlanetRenderer | null = null;
    private canvas: HTMLCanvasElement;
    private layers: Map<string, Layer> = new Map();
    private animationId: number | null = null;
    private isDragging: boolean = false;
    private lastMousePos: { x: number; y: number } = { x: 0, y: 0 };
    private _autoRotate: boolean = false;

    constructor(options: GlobeControllerOptions) {
        this.canvas = options.canvas;
        this.init(options.wasmUrl || `/planet_renderer_bg.wasm?v=${Date.now()}`, options.onReady);
    }

    private async init(wasmUrl: string, onReady?: () => void) {
        try {
            await init(wasmUrl);
            this.renderer = new PlanetRenderer();
            await this.renderer.init_with_canvas(this.canvas);

            this.setupInputHandlers();
            this.startRenderLoop();

            if (onReady) onReady();
        } catch (err) {
            console.error("Failed to initialize PlanetRenderer:", err);
        }
    }

    private setupInputHandlers() {
        const c = this.canvas;
        c.addEventListener('mousedown', this.handleMouseDown);
        window.addEventListener('mousemove', this.handleMouseMove);
        window.addEventListener('mouseup', this.handleMouseUp);
        c.addEventListener('wheel', this.handleWheel);
    }

    public destroy() {
        if (this.animationId) cancelAnimationFrame(this.animationId);

        const c = this.canvas;
        c.removeEventListener('mousedown', this.handleMouseDown);
        window.removeEventListener('mousemove', this.handleMouseMove);
        window.removeEventListener('mouseup', this.handleMouseUp);
        c.removeEventListener('wheel', this.handleWheel);

        if (this.renderer) {
            this.renderer.free();
            this.renderer = null;
        }
    }

    private handleMouseDown = (e: MouseEvent) => {
        this.isDragging = true;
        this.lastMousePos = { x: e.clientX, y: e.clientY };
    }

    private handleMouseMove = (e: MouseEvent) => {
        if (!this.isDragging || !this.renderer) return;
        const dx = e.clientX - this.lastMousePos.x;
        const dy = e.clientY - this.lastMousePos.y;

        if (dx !== 0 || dy !== 0) {
            if (e.ctrlKey) {
                // @ts-ignore
                if (this.renderer.rotate_view) this.renderer.rotate_view(dx, dy);
            } else {
                // @ts-ignore
                this.renderer.rotate(dx, dy);
            }
            this.lastMousePos = { x: e.clientX, y: e.clientY };
        }
    }

    private handleMouseUp = () => {
        this.isDragging = false;
    }

    private handleWheel = (e: WheelEvent) => {
        if (this.renderer) {
            // @ts-ignore
            this.renderer.zoom(e.deltaY);
        }
    }

    private startRenderLoop() {
        let lastFrameTime = performance.now();

        const loop = () => {
            const now = performance.now();
            const dt = now - lastFrameTime;
            lastFrameTime = now;

            if (this.renderer) {
                // Update renderer state (transitions, animations)
                this.renderer.update(dt);

                if (this._autoRotate && !this.isDragging) {
                    // @ts-ignore
                    this.renderer.rotate(0.2, 0.0);
                }

                this.renderer.render();
            }
            this.animationId = requestAnimationFrame(loop);
        };

        this.animationId = requestAnimationFrame(loop);
    }

    // --- Layer API ---

    public addLayer(layer: Layer) {
        if (this.layers.has(layer.id)) return;
        this.layers.set(layer.id, layer);
        if (this.renderer) {
            layer.onAdd(this.renderer);
        }
    }

    public removeLayer(id: string) {
        const layer = this.layers.get(id);
        if (layer && this.renderer) {
            layer.onRemove(this.renderer);
            this.layers.delete(id);
        }
    }

    public getLayer(id: string): Layer | undefined {
        return this.layers.get(id);
    }

    // --- Control API ---

    public setProjection(projection: string) {
        if (this.renderer) {
            this.renderer.set_projection(projection);
        }
    }

    public setShowBackground(show: boolean) {
        if (this.renderer) {
            // @ts-ignore
            if (this.renderer.set_show_background) {
                // @ts-ignore
                this.renderer.set_show_background(show);
            }
        }
    }

    public set autoRotate(value: boolean) {
        this._autoRotate = value;
    }

    public get autoRotate(): boolean {
        return this._autoRotate;
    }

    public resize(width: number, height: number) {
        if (this.renderer) {
            this.renderer.resize(width, height);
        }
    }

    public flyTo(lat: number, lon: number, scale: number) {
        if (this.renderer) {
            // @ts-ignore
            if (this.renderer.set_view) {
                // @ts-ignore
                this.renderer.set_view(lat, lon, scale);
            }
        }
    }
}
