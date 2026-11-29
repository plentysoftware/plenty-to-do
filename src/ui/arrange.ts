import { useEffect, useRef, useState, type PointerEvent as RPointerEvent } from 'react';

// Hold to rearrange, the iPhone way, for notes (Lists, Shopping) and to-dos (inside a list).
//
// - Not arranging: hold an item still for a moment and arranging starts (`onHold`). A finger that
//   moves first is scrolling, and is left alone.
// - Arranging: the items jiggle and don't scroll the page under your finger. Press and move an item
//   and it follows your finger; the others make room. Near the top or bottom of the screen the page
//   scrolls along. Let go and the new order is kept (`onCommit`). A quick tap is a tap (`onTap`),
//   for selecting.
// - The move arrows on each item do the same without dragging (WCAG 2.2: 2.5.7 Dragging Movements).

const HOLD_MS = 450;
const START_MS = 140;
const SLOP = 9;

interface Opts {
  ids: string[];
  arranging: boolean;
  onHold: (id: string) => void;
  onTap?: (id: string) => void;
  onCommit: (ids: string[]) => void;
}

interface Press {
  id: string;
  pointer: number;
  x: number;
  y: number;
  at: number;
  el: HTMLElement;
  /** Where the finger is on the item, so it stays under the finger while dragging. */
  dx: number;
  dy: number;
  timer?: ReturnType<typeof setTimeout>;
  dragging: boolean;
}

export function useArrange({ ids, arranging, onHold, onTap, onCommit }: Opts) {
  const [order, setOrder] = useState(ids);
  const [dragging, setDragging] = useState<string>();
  const press = useRef<Press | undefined>(undefined);
  const last = useRef({ x: 0, y: 0 });
  const scroller = useRef<HTMLElement | null>(null);
  const frame = useRef<number | undefined>(undefined);
  const swallowClick = useRef(false);
  const orderRef = useRef(order);
  orderRef.current = order;

  // A new list of items from outside (a sync, a sort) when nothing is being dragged.
  const key = ids.join('|');
  useEffect(() => {
    if (!press.current?.dragging) setOrder(ids);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);

  /** Puts the dragged item under the finger: measured from where its slot is now. */
  const follow = () => {
    const p = press.current;
    if (!p?.dragging) return;
    p.el.style.transform = 'none';
    const r = p.el.getBoundingClientRect();
    p.el.style.transform = `translate(${last.current.x - p.dx - r.left}px, ${last.current.y - p.dy - r.top}px) scale(1.04)`;
  };

  const tick = () => {
    const p = press.current;
    if (!p?.dragging) return;
    const s = scroller.current;
    if (s) {
      const r = s.getBoundingClientRect();
      const edge = 80;
      const y = last.current.y;
      const step = y < r.top + edge ? -Math.ceil((r.top + edge - y) / 6) : y > r.bottom - edge ? Math.ceil((y - (r.bottom - edge)) / 6) : 0;
      if (step) {
        s.scrollTop += step;
        reorderAt(last.current.x, last.current.y);
      }
    }
    follow();
    frame.current = requestAnimationFrame(tick);
  };

  /** The item under the finger takes the dragged one's place. */
  const reorderAt = (x: number, y: number) => {
    const p = press.current;
    if (!p) return;
    p.el.style.visibility = 'hidden';
    const under = document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-arrange-id]');
    p.el.style.visibility = '';
    const target = under?.dataset.arrangeId;
    if (!target || target === p.id) return;
    const cur = orderRef.current;
    const from = cur.indexOf(p.id);
    const to = cur.indexOf(target);
    if (from < 0 || to < 0) return;
    const next = [...cur];
    next.splice(from, 1);
    next.splice(to, 0, p.id);
    setOrder(next);
  };

  const startDrag = () => {
    const p = press.current;
    if (!p || p.dragging) return;
    p.dragging = true;
    setDragging(p.id);
    try {
      p.el.setPointerCapture(p.pointer);
    } catch {
      // the pointer's gone
    }
    scroller.current = p.el.closest<HTMLElement>('.scroll');
    navigator.vibrate?.(12);
    frame.current = requestAnimationFrame(tick);
  };

  const end = (commit: boolean) => {
    const p = press.current;
    if (!p) return;
    if (p.timer) clearTimeout(p.timer);
    if (frame.current) cancelAnimationFrame(frame.current);
    p.el.style.transform = '';
    if (p.dragging) {
      swallowClick.current = true;
      setDragging(undefined);
      if (commit) onCommit(orderRef.current);
    }
    press.current = undefined;
  };

  const props = (id: string) => ({
    'data-arrange-id': id,
    onPointerDown: (e: RPointerEvent<HTMLElement>) => {
      if (e.button !== 0 || (e.target as HTMLElement).closest('[data-no-arrange]')) return;
      swallowClick.current = false;
      const el = e.currentTarget;
      const r = el.getBoundingClientRect();
      last.current = { x: e.clientX, y: e.clientY };
      press.current = { id, pointer: e.pointerId, x: e.clientX, y: e.clientY, at: Date.now(), el, dx: e.clientX - r.left, dy: e.clientY - r.top, dragging: false };
      const p = press.current;
      if (!arranging) {
        p.timer = setTimeout(() => {
          if (press.current !== p) return;
          swallowClick.current = true;
          navigator.vibrate?.(20);
          onHold(id);
          press.current = undefined;
        }, HOLD_MS);
      } else p.timer = setTimeout(() => press.current === p && startDrag(), START_MS);
    },
    onPointerMove: (e: RPointerEvent<HTMLElement>) => {
      const p = press.current;
      if (!p || p.pointer !== e.pointerId) return;
      last.current = { x: e.clientX, y: e.clientY };
      const moved = Math.hypot(e.clientX - p.x, e.clientY - p.y) > SLOP;
      if (!arranging) {
        // Moving before the hold: it's a scroll.
        if (moved) end(false);
        return;
      }
      if (!p.dragging && moved) startDrag();
      if (p.dragging) {
        e.preventDefault();
        reorderAt(e.clientX, e.clientY);
      }
    },
    onPointerUp: (e: RPointerEvent<HTMLElement>) => {
      const p = press.current;
      if (!p || p.pointer !== e.pointerId) return;
      const tap = arranging && !p.dragging && Date.now() - p.at < 600;
      end(true);
      if (tap) {
        swallowClick.current = true;
        onTap?.(id);
      }
    },
    onPointerCancel: () => end(true),
    // A drag, a hold or a tap while arranging isn't also a click that opens the item.
    onClickCapture: (e: React.MouseEvent) => {
      const swallow = swallowClick.current;
      swallowClick.current = false;
      if ((e.target as HTMLElement).closest('[data-no-arrange]')) return;
      if (swallow) {
        e.preventDefault();
        e.stopPropagation();
      } else if (arranging) {
        // A click with no finger behind it (TalkBack, a keyboard, a switch) selects, like a tap.
        e.preventDefault();
        e.stopPropagation();
        onTap?.(id);
      }
    },
    onContextMenu: (e: React.MouseEvent) => e.preventDefault(),
  });

  /** The move arrows: one place earlier or later. */
  const move = (id: string, by: -1 | 1) => {
    const cur = [...orderRef.current];
    const i = cur.indexOf(id);
    const j = i + by;
    if (i < 0 || j < 0 || j >= cur.length) return;
    [cur[i], cur[j]] = [cur[j], cur[i]];
    setOrder(cur);
    onCommit(cur);
  };

  return { order, dragging, props, move };
}
