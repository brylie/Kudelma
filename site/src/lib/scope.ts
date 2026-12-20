/** Trace the live signal over the patch map. Leave a flat line for reduced motion. */
export function scopeDisplay(canvas: HTMLCanvasElement) {
  const paint = canvas.getContext("2d")!;
  const { width, height } = canvas;
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const samples = new Float32Array(2048);
  const colour = getComputedStyle(canvas).color;
  let frame = 0;
  let source: AnalyserNode | null = null;

  /** Sample only while the live player is running. */
  function draw() {
    cancelAnimationFrame(frame);
    paint.clearRect(0, 0, width, height);
    if (!source) return;
    paint.strokeStyle = colour;
    paint.lineWidth = 4;
    paint.beginPath();
    if (!still.matches) {
      source.getFloatTimeDomainData(samples);
      samples.forEach((value, i) => paint.lineTo(width * i / (samples.length - 1), height * (0.5 - 1.5 * value)));
      frame = requestAnimationFrame(draw);
    } else {
      paint.moveTo(0, height / 2);
      paint.lineTo(width, height / 2);
    }
    paint.stroke();
  }
  still.addEventListener("change", draw);
  draw();
  return (analyser: AnalyserNode | null) => {
    canvas.classList.toggle("tracing", analyser !== null);
    source = analyser;
    draw();
  };
}
