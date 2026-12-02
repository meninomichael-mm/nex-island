const NO_BLINK = ['s-happy', 's-sleeping', 's-error', 't-pixel', 't-muzan'];
const MIN_MS = 1800;
const SPREAD_MS = 3500;
const DOUBLE_CHANCE = 0.25;

export function startBlinking(el: HTMLElement): () => void {
  let timer: ReturnType<typeof setTimeout>;
  const blinkOnce = (ms: number) => {
    if (el.classList.contains('size-transitioning')) return;
    el.classList.add('blink');
    setTimeout(() => el.classList.remove('blink'), ms);
  };
  const loop = () => {
    if (!el.classList.contains('size-transitioning') && !NO_BLINK.some((c) => el.classList.contains(c))) {
      blinkOnce(130);
      if (Math.random() < DOUBLE_CHANCE) setTimeout(() => blinkOnce(120), 260);
    }
    timer = setTimeout(loop, MIN_MS + Math.random() * SPREAD_MS);
  };
  timer = setTimeout(loop, MIN_MS);
  return () => clearTimeout(timer);
}
