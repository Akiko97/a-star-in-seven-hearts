import init, { start } from './starlight.js';

const canvas = document.querySelector('canvas');
let sky;
let pendingTap = false;
canvas.addEventListener('pointerdown', event => {
    if (!event.isPrimary || event.button !== 0) return;
    canvas.style.cursor = 'none';
    // Only queue input while loading. Rust owns the playback state on both platforms.
    if (sky) sky.trigger();
    else pendingTap = true;
});
canvas.addEventListener('pointermove', () => { canvas.style.cursor = ''; });
canvas.addEventListener('pointerleave', () => { canvas.style.cursor = ''; });
canvas.addEventListener('contextmenu', event => event.preventDefault());

// Limit memory used by the depth buffer, 4x MSAA and the bloom pyramid.
function fit() {
    const width = Math.max(canvas.clientWidth, 1);
    const height = Math.max(canvas.clientHeight, 1);
    const scale = Math.min(devicePixelRatio, 4096 / Math.max(width, height),
        Math.sqrt(3_200_000 / (width * height)));
    const w = Math.max(1, Math.round(width * scale));
    const h = Math.max(1, Math.round(height * scale));
    if (canvas.width !== w) canvas.width = w;
    if (canvas.height !== h) canvas.height = h;
}

let previous;
document.addEventListener('visibilitychange', () => { previous = undefined; });
function draw(now) {
    fit();
    sky.frame((now - (previous ?? now)) / 1000, canvas.width, canvas.height);
    previous = now;
    requestAnimationFrame(draw);
}

await init();
fit();
sky = await start(canvas, Math.floor(Math.random() * 2 ** 32));
if (pendingTap) sky.trigger();
requestAnimationFrame(draw);
