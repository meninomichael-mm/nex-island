export interface DragHandlers {
  begin(): void;
  move(dx: number, dy: number): void;
  end(): void;
}

export function enableDrag(el: HTMLElement, handlers: DragHandlers, threshold = 4): void {
  let start: { x: number; y: number; id: number } | null = null;
  let dragging = false;
  let swallowClick = false;

  el.addEventListener('pointerdown', (e: PointerEvent) => {
    if (e.button !== 0 || (e.target as HTMLElement).closest('button, input, textarea, select, ul.tasks')) return;
    start = { x: e.screenX, y: e.screenY, id: e.pointerId };
    dragging = false;
  });

  el.addEventListener('pointermove', (e: PointerEvent) => {
    if (!start) return;
    const dx = e.screenX - start.x;
    const dy = e.screenY - start.y;
    if (!dragging) {
      if (Math.hypot(dx, dy) < threshold) return;
      dragging = true;
      el.setPointerCapture?.(start.id);
      handlers.begin();
    }
    handlers.move(dx, dy);
  });

  const finish = () => {
    if (dragging) {
      handlers.end();
      swallowClick = true;
    }
    start = null;
    dragging = false;
  };
  el.addEventListener('pointerup', finish);
  el.addEventListener('pointercancel', finish);

  el.addEventListener(
    'click',
    (e) => {
      if (!swallowClick) return;
      swallowClick = false;
      e.stopImmediatePropagation();
      e.preventDefault();
    },
    true,
  );
}
