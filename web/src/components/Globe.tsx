import { useRef, useEffect, useImperativeHandle, forwardRef } from 'react';
import { GlobeController } from '../lib/globe/GlobeController';
import { GridLayer } from '../lib/globe/layers/GridLayer';
import { CountryLayer } from '../lib/globe/layers/CountryLayer';

interface GlobeProps {
    width?: number;
    height?: number;
    projection?: string;
    showBackground?: boolean;
    autoRotate?: boolean;
    onProjectionsLoaded?: (projections: any[]) => void;
    onReady?: (controller: GlobeController) => void;
    onControlReady?: (ctrl: {
        setCam: (lat: number, lon: number, scale: number) => void;
        setProj: (id: string) => void;
    }) => void;
}

const Globe = forwardRef<GlobeController | null, GlobeProps>(({
    width = 800,
    height = 600,
    projection = 'orthographic',
    showBackground = true,
    autoRotate = false,
    onProjectionsLoaded,
    onReady,
    onControlReady,
}, ref) => {
    const canvasRef = useRef<HTMLCanvasElement>(null);
    const controllerRef = useRef<GlobeController | null>(null);

    useEffect(() => {
        if (!canvasRef.current || controllerRef.current) return;

        const controller = new GlobeController({
            canvas: canvasRef.current,
            onReady: () => {
                // Add default layers
                controller.addLayer(new GridLayer());
                controller.addLayer(new CountryLayer());

                // Initial settings
                controller.setProjection(projection);
                controller.setShowBackground(!!showBackground);
                controller.autoRotate = autoRotate;

                // Expose projections if available
                // @ts-ignore
                const renderer = controller['renderer'];
                // @ts-ignore
                if (renderer && renderer.get_projections && onProjectionsLoaded) {
                    // @ts-ignore
                    onProjectionsLoaded(renderer.get_projections());
                }

                if (onReady) onReady(controller);

                // Legacy control adapter
                if (onControlReady) {
                    onControlReady({
                        setCam: (lat, lon, scale) => controller.flyTo(lat, lon, scale),
                        setProj: (id) => controller.setProjection(id),
                    });
                }
            }
        });

        controllerRef.current = controller;

        return () => {
            controller.destroy();
            controllerRef.current = null;
        };
    }, []);

    // Sync props
    useEffect(() => {
        if (controllerRef.current) {
            controllerRef.current.setProjection(projection);
        }
    }, [projection]);

    useEffect(() => {
        if (controllerRef.current) {
            controllerRef.current.autoRotate = autoRotate;
        }
    }, [autoRotate]);

    useEffect(() => {
        if (controllerRef.current) {
            controllerRef.current.resize(width, height);
        }
    }, [width, height]);

    useEffect(() => {
        if (controllerRef.current) {
            controllerRef.current.setShowBackground(!!showBackground);
        }
    }, [showBackground]);

    useImperativeHandle(ref, () => controllerRef.current!, []);

    return (
        <canvas
            ref={canvasRef}
            width={width}
            height={height}
            className="w-full h-full block cursor-grab active:cursor-grabbing outline-none"
        />
    );
});

export default Globe;

