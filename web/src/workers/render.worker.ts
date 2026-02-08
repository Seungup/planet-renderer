import { } from 'planet-renderer'

let renderer: any = null;
let isReady = false;

console.log("%c[Worker] WRAPPER LOADED - WAITING FOR INIT", "color: gray; font-weight: bold;");

self.onmessage = async (event) => {
    const msg = event.data;

    if (msg.type === 'init') {
        try {
            console.log("[Worker] Starting Dynamic WASM Import...");
            // planet-renderer를 동적으로 로드하여 초기 번들링 병목을 피합니다.
            const { PlanetRenderer, init_panic_hook } = await import('planet-renderer');

            try {
                init_panic_hook();
            } catch (e) { }

            renderer = new PlanetRenderer();
            await renderer.init(msg.canvas);
            renderer.resize(msg.width, msg.height);

            isReady = true;
            console.log("[Worker] Renderer Initialized Successfully");

            // Render Loop
            const frame = () => {
                if (isReady && renderer) {
                    renderer.render();
                    requestAnimationFrame(frame);
                }
            };
            frame();

            self.postMessage({ type: 'ready' });
        } catch (error) {
            console.error('[Worker] WASM Loading Failed:', error);
            self.postMessage({ type: 'error', error: String(error) });
        }
        return;
    }

    if (isReady && renderer) {
        // 기존 렌더러 조작 로직 (rotate, zoom 등)
        switch (msg.type) {
            case 'setProjection': renderer.set_projection(msg.projection); break;
            case 'resize': renderer.resize(msg.width, msg.height); break;
            case 'wheel': renderer.zoom(msg.delta); break;
            // ... mouse interaction 생략 (동작 확인 우선)
        }
    }
};
