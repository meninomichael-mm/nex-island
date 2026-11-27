// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi, type Mock } from 'vitest';
import { enableDrag } from './drag';

let el: HTMLElement;
let handlers: { begin: Mock<() => void>; move: Mock<(dx: number, dy: number) => void>; end: Mock<() => void> };
let clicked: Mock<() => void>;

const fire = (type: string, screenX: number, screenY: number, target: Element = el) =>
  target.dispatchEvent(new MouseEvent(type, { screenX, screenY, button: 0, bubbles: true }));

beforeEach(() => {
  document.body.innerHTML = '<div id="island"><button>ok</button><input name="title"><ul class="tasks"><li>row</li></ul></div>';
  el = document.getElementById('island')!;
  handlers = { begin: vi.fn<() => void>(), move: vi.fn<(dx: number, dy: number) => void>(), end: vi.fn<() => void>() };
  clicked = vi.fn<() => void>();
  enableDrag(el, handlers);
  el.addEventListener('click', clicked);
});

describe('enableDrag', () => {
  it('ignores small movements and lets the click through', () => {
    fire('pointerdown', 100, 100);
    fire('pointermove', 102, 101);
    fire('pointerup', 102, 101);
    fire('click', 102, 101);
    expect(handlers.begin).not.toHaveBeenCalled();
    expect(clicked).toHaveBeenCalledTimes(1);
  });

  it('drags past the threshold and swallows the click that follows', () => {
    fire('pointerdown', 100, 100);
    fire('pointermove', 110, 100);
    fire('pointermove', 150, 120);
    fire('pointerup', 150, 120);
    fire('click', 150, 120);
    expect(handlers.begin).toHaveBeenCalledTimes(1);
    expect(handlers.move).toHaveBeenLastCalledWith(50, 20);
    expect(handlers.end).toHaveBeenCalledTimes(1);
    expect(clicked).not.toHaveBeenCalled();
    fire('click', 150, 120);
    expect(clicked).toHaveBeenCalledTimes(1);
  });

  it('does not start a drag from a button', () => {
    const button = el.querySelector('button')!;
    fire('pointerdown', 100, 100, button);
    fire('pointermove', 200, 100, button);
    expect(handlers.begin).not.toHaveBeenCalled();
  });

  it('does not start a drag from form fields or task rows', () => {
    for (const sel of ['input', 'ul.tasks li']) {
      const target = el.querySelector(sel)!;
      fire('pointerdown', 100, 100, target);
      fire('pointermove', 150, 120, target);
      fire('pointerup', 150, 120, target);
    }
    expect(handlers.begin).not.toHaveBeenCalled();
  });
});
