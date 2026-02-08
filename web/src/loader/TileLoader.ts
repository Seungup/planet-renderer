/**
 * Priority Queue for tile loading
 */
export class PriorityQueue<T> {
    private items: Array<{ item: T; priority: number }> = [];

    enqueue(item: T, priority: number): void {
        const newItem = { item, priority };

        // Find insertion point (lower priority number = higher priority)
        let inserted = false;
        for (let i = 0; i < this.items.length; i++) {
            if (priority < this.items[i].priority) {
                this.items.splice(i, 0, newItem);
                inserted = true;
                break;
            }
        }

        if (!inserted) {
            this.items.push(newItem);
        }
    }

    dequeue(): T | undefined {
        return this.items.shift()?.item;
    }

    peek(): T | undefined {
        return this.items[0]?.item;
    }

    isEmpty(): boolean {
        return this.items.length === 0;
    }

    size(): number {
        return this.items.length;
    }

    clear(): void {
        this.items = [];
    }

    remove(predicate: (item: T) => boolean): boolean {
        const index = this.items.findIndex(({ item }) => predicate(item));
        if (index >= 0) {
            this.items.splice(index, 1);
            return true;
        }
        return false;
    }
}

export interface TileRequest {
    key: string;
    url: string;
    priority: number;
    controller: AbortController;
}

/**
 * Tile loader with priority queue and cancellation support
 */
export class TileLoader {
    private queue: PriorityQueue<TileRequest> = new PriorityQueue();
    private inflight: Map<string, AbortController> = new Map();
    private maxConcurrent: number;
    private activeCount: number = 0;

    constructor(maxConcurrent: number = 6) {
        this.maxConcurrent = maxConcurrent;
    }

    /**
     * Enqueue a tile request
     */
    enqueue(request: TileRequest): void {
        // Cancel existing request for same key
        this.cancel(request.key);

        this.queue.enqueue(request, request.priority);
        this.processQueue();
    }

    /**
     * Cancel a specific request
     */
    cancel(key: string): void {
        // Cancel inflight request
        const controller = this.inflight.get(key);
        if (controller) {
            controller.abort();
            this.inflight.delete(key);
            this.activeCount--;
        }

        // Remove from queue
        this.queue.remove((req) => req.key === key);
    }

    /**
     * Cancel all requests
     */
    cancelAll(): void {
        // Cancel all inflight
        this.inflight.forEach((controller) => controller.abort());
        this.inflight.clear();
        this.activeCount = 0;

        // Clear queue
        this.queue.clear();
    }

    private async processQueue(): Promise<void> {
        while (!this.queue.isEmpty() && this.activeCount < this.maxConcurrent) {
            const request = this.queue.dequeue();
            if (!request) break;

            this.activeCount++;
            this.inflight.set(request.key, request.controller);

            this.fetchTile(request)
                .catch(() => { }) // Errors handled in fetchTile
                .finally(() => {
                    this.inflight.delete(request.key);
                    this.activeCount--;
                    this.processQueue();
                });
        }
    }

    private async fetchTile(request: TileRequest): Promise<ArrayBuffer> {
        const response = await fetch(request.url, {
            signal: request.controller.signal,
        });

        if (!response.ok) {
            throw new Error(`HTTP ${response.status}`);
        }

        return response.arrayBuffer();
    }

    /**
     * Calculate priority based on viewport position
     */
    static calculatePriority(
        tileX: number,
        tileY: number,
        tileZ: number,
        viewportCenterX: number,
        viewportCenterY: number,
        currentZoom: number
    ): number {
        // Base priority: lower is higher priority
        let priority = 0;

        // Distance from viewport center
        const dx = tileX - viewportCenterX;
        const dy = tileY - viewportCenterY;
        const distance = Math.sqrt(dx * dx + dy * dy);
        priority += distance * 2;

        // Zoom level difference penalty
        const zoomDiff = Math.abs(tileZ - currentZoom);
        priority += zoomDiff * 5;

        return priority;
    }
}
