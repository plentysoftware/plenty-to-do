import { useEffect, useRef, useState, useSyncExternalStore, type ReactNode } from 'react';

// The pieces every screen is built from, so they all look and work the same.

const PATHS: Record<string, string> = {
  check: '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
  bell: '<path d="M6 8a6 6 0 0 1 12 0c0 7 3 8 3 8H3s3-1 3-8"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/>',
  repeat: '<path d="M17 2l4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/>',
  home: '<path d="M3 10.5L12 3l9 7.5"/><path d="M5 9.5V21h14V9.5"/><path d="M10 21v-6h4v6"/>',
  down: '<path d="M6 9l6 6 6-6"/>',
  up: '<path d="M18 15l-6-6-6 6"/>',
  left: '<path d="M15 18l-6-6 6-6"/>',
  right: '<path d="M9 6l6 6-6 6"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/>',
  sync: '<path d="M21 12a9 9 0 0 1-15.5 6.2L3 16"/><path d="M3 21v-5h5"/><path d="M3 12a9 9 0 0 1 15.5-6.2L21 8"/><path d="M21 3v5h-5"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
  list: '<path d="M9 6h11M9 12h11M9 18h11"/><path d="M4 6h.01M4 12h.01M4 18h.01"/>',
  more: '<circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/>',
  user: '<circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/>',
  cal: '<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/>',
  qr: '<rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><path d="M14 14h3v3h-3zM21 14v.01M14 21h.01M17 21h4v-4"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8v.01"/>',
  phone: '<rect x="7" y="2" width="10" height="20" rx="2"/><path d="M11 18h2"/>',
  note: '<path d="M5 3h10l4 4v14H5z"/><path d="M9 11h6M9 15h6"/>',
  x: '<path d="M6 6l12 12M18 6L6 18"/>',
  cog: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>',
  cart: '<circle cx="9" cy="20" r="1.5"/><circle cx="18" cy="20" r="1.5"/><path d="M2 3h3l2.7 12.4a2 2 0 0 0 2 1.6h8.6a2 2 0 0 0 2-1.6L22 7H6"/>',
  trash: '<path d="M3 6h18M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/>',
  pencil: '<path d="M12 20h9"/><path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4z"/>',
  palette: '<circle cx="13.5" cy="6.5" r="1"/><circle cx="17.5" cy="10.5" r="1"/><circle cx="8.5" cy="7.5" r="1"/><circle cx="6.5" cy="12.5" r="1"/><path d="M12 2a10 10 0 0 0 0 20c.9 0 1.6-.7 1.6-1.6 0-.4-.2-.8-.4-1.1-.3-.3-.4-.7-.4-1.1 0-.9.7-1.6 1.6-1.6H16a6 6 0 0 0 6-6c0-4.9-4.5-8.6-10-8.6z"/>',
  box: '<path d="M21 8l-9-5-9 5 9 5 9-5z"/><path d="M3 8v8l9 5 9-5V8"/><path d="M12 13v8"/>',
  wifi: '<path d="M5 12.55a11 11 0 0 1 14.08 0"/><path d="M1.42 9a16 16 0 0 1 21.16 0"/><path d="M8.53 16.11a6 6 0 0 1 6.95 0"/><path d="M12 20h.01"/>',
  shield: '<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>',
  help: '<circle cx="12" cy="12" r="10"/><path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3"/><path d="M12 17h.01"/>',
  eye: '<path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/>',
  text: '<path d="M4 7V4h16v3"/><path d="M9 20h6"/><path d="M12 4v16"/>',
  download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="M7 10l5 5 5-5"/><path d="M12 15V3"/>',
  upload: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="M17 8l-5-5-5 5"/><path d="M12 3v12"/>',
  file: '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6"/>',
  alert: '<path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><path d="M12 9v4M12 17h.01"/>',
  clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
  camera: '<path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z"/><circle cx="12" cy="13" r="4"/>',
  pin: '<path d="M12 17v5"/><path d="M9 3h6l-1 6 3 3v2H7v-2l3-3z"/>',
  'pin-off': '<path d="M12 17v5"/><path d="M9 3h6l-1 6 3 3v2H7v-2l3-3z"/><path d="M3 3l18 18"/>',
  sort: '<path d="M3 6h13M3 12h9M3 18h5"/><path d="M18 9V21M15 18l3 3 3-3"/>',
  archive: '<rect x="2" y="3" width="20" height="5" rx="1"/><path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/><path d="M10 12h4"/>',
  grid: '<rect x="3" y="3" width="7.5" height="7.5" rx="1.5"/><rect x="13.5" y="3" width="7.5" height="7.5" rx="1.5"/><rect x="3" y="13.5" width="7.5" height="7.5" rx="1.5"/><rect x="13.5" y="13.5" width="7.5" height="7.5" rx="1.5"/>',
  rows: '<rect x="3" y="4" width="18" height="6" rx="1.5"/><rect x="3" y="14" width="18" height="6" rx="1.5"/>',
  move: '<path d="M12 2v20M2 12h20"/><path d="M9 5l3-3 3 3M9 19l3 3 3-3M5 9l-3 3 3 3M19 9l3 3-3 3"/>',
  grip: '<circle cx="9" cy="6" r="1"/><circle cx="15" cy="6" r="1"/><circle cx="9" cy="12" r="1"/><circle cx="15" cy="12" r="1"/><circle cx="9" cy="18" r="1"/><circle cx="15" cy="18" r="1"/>',
  filter: '<path d="M3 5h18l-7 8v6l-4 2v-8z"/>',
};

export function Icon({ name, size = 20, color = 'currentColor', stroke = 2, label }: { name: keyof typeof PATHS | string; size?: number; color?: string; stroke?: number; label?: string }) {
  return (
    <svg
      {...(label ? { role: 'img', 'aria-label': label } : { 'aria-hidden': true })}
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke={color}
      strokeWidth={stroke}
      strokeLinecap="round"
      strokeLinejoin="round"
      style={{ flex: 'none' }}
      dangerouslySetInnerHTML={{ __html: PATHS[name] ?? '' }}
    />
  );
}

/** The logo: a sticky note with a tick, on the bar colour. Follows the chosen colours. */
export function Logo({ size = 96, note = '#F5C842', bar = '#2A2823' }: { size?: number; note?: string; bar?: string }) {
  const fold = `color-mix(in srgb, ${note} 78%, #000)`;
  return (
    <svg role="img" aria-label="Plenty To Do" width={size} height={size} viewBox="0 0 100 100" style={{ display: 'block', flex: 'none' }}>
      <rect width="100" height="100" rx="22" fill={bar} />
      <g transform="rotate(-6 50 50)">
        <path d="M24 22h52v40L62 76H24z" fill={note} />
        <path d="M76 62L62 76V62z" fill={fold} />
        <rect x="41" y="17" width="18" height="9" rx="1.5" fill="#FFFFFF" fillOpacity="0.45" />
        <path d="M36 47l9 9 18-20" fill="none" stroke={bar} strokeWidth="7" strokeLinecap="round" strokeLinejoin="round" />
      </g>
    </svg>
  );
}

/**
 * The top bar: the screen's name in white (and `extra` after it, same white, a little smaller), with
 * round buttons on the right. No second line: where a list lives shows on the screen itself.
 */
export function Banner({ title, extra, actions, back, children }: { title: string; extra?: string; actions?: ReactNode; back?: () => void; children?: ReactNode }) {
  return (
    <header className="banner">
      {back && (
        <div>
          <button className="ibtn" aria-label="Back" onClick={back}>
            <Icon name="left" size={22} />
          </button>
        </div>
      )}
      <div className="banner-row">
        <h1>
          {title}
          {extra && <span className="banner-extra"> – {extra}</span>}
        </h1>
        {actions && <div className="banner-actions">{actions}</div>}
      </div>
      {children}
    </header>
  );
}

export function IconButton({ name, label, onClick, plain }: { name: string; label: string; onClick: () => void; plain?: boolean }) {
  return (
    <button className={plain ? 'ibtn plain' : 'ibtn'} aria-label={label} onClick={onClick}>
      <Icon name={name} size={20} />
    </button>
  );
}

export function Sheet({ title, onClose, children, actions }: { title?: string; onClose: () => void; children: ReactNode; actions?: ReactNode }) {
  useBack(onClose);
  const ref = useRef<HTMLDivElement>(null);
  // TalkBack and keyboards start inside the sheet, and go back where they were when it closes (WCAG 2.4.3).
  useEffect(() => {
    const was = document.activeElement as HTMLElement | null;
    const el = ref.current;
    if (el && !el.contains(document.activeElement)) el.focus({ preventScroll: true });
    return () => was?.focus?.({ preventScroll: true });
  }, []);
  return (
    <>
      <div className="scrim" onClick={onClose} aria-hidden="true" />
      <div className="sheet" role="dialog" aria-modal="true" aria-label={title} ref={ref} tabIndex={-1}>
        <div className="sheet-head">
          <div className="grab" aria-hidden="true" />
          {title && (
            <div className="row-between">
              <h2 className="title" style={{ fontSize: '1.0625rem' }}>
                {title}
              </h2>
              <div style={{ display: 'flex', gap: '0.5rem' }}>
                {actions}
                <IconButton name="x" label="Close" plain onClick={onClose} />
              </div>
            </div>
          )}
        </div>
        <div className="sheet-body">{children}</div>
      </div>
    </>
  );
}

export function Switch({ checked, onChange, label }: { checked: boolean; onChange: (v: boolean) => void; label: string }) {
  return (
    <span className="switch">
      <input type="checkbox" role="switch" aria-label={label} checked={checked} onChange={(e) => onChange(e.target.checked)} />
      <span />
    </span>
  );
}

export function SwitchRow({ label, sub, checked, onChange, info }: { label: string; sub?: ReactNode; checked: boolean; onChange: (v: boolean) => void; info?: ReactNode }) {
  return (
    <div className="row">
      <div className="grow">
        <span className="label" style={{ display: 'flex', alignItems: 'center', gap: '0.375rem' }}>
          {label}
          {info && <Info title={label}>{info}</Info>}
        </span>
        {sub && <span className="small muted">{sub}</span>}
      </div>
      <Switch label={label} checked={checked} onChange={onChange} />
    </div>
  );
}

export function NavRow({ icon, label, value, onClick, danger }: { icon?: string; label: string; value?: ReactNode; onClick: () => void; danger?: boolean }) {
  return (
    <button className="row" onClick={onClick} style={danger ? { color: 'var(--due)' } : undefined}>
      {icon && (
        <span className="row-icon" style={danger ? { color: 'var(--due)' } : undefined}>
          <Icon name={icon} size={19} />
        </span>
      )}
      <span className="grow">
        <span className="label">{label}</span>
        {value && <span className="small value">{value}</span>}
      </span>
      <span className="chev">
        <Icon name="right" size={18} />
      </span>
    </button>
  );
}

/** The ⓘ: a short line on screen, the longer how-to in a sheet. */
export function Info({ title, children }: { title: string; children: ReactNode }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button
        aria-label={`About ${title}`}
        onClick={(e) => {
          e.stopPropagation();
          setOpen(true);
        }}
        className="info-btn"
      >
        <Icon name="info" size={17} />
      </button>
      {open && (
        <Sheet title={title} onClose={() => setOpen(false)}>
          <div className="p" style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
            {children}
          </div>
          <button className="btn" onClick={() => setOpen(false)}>
            Got it
          </button>
        </Sheet>
      )}
    </>
  );
}

// ---------- toasts (with Undo) ----------

interface Toast {
  id: number;
  text: string;
  action?: { label: string; run: () => void };
}
let toast: Toast | undefined;
const toastSubs = new Set<() => void>();
let toastTimer: ReturnType<typeof setTimeout> | undefined;
let longer = () => false;
/** Accessibility → Messages stay longer. */
export function setLongerMessages(fn: () => boolean) {
  longer = fn;
}
export function showToast(text: string, action?: Toast['action'], base = 4500) {
  const ms = longer() ? base * 3 : base;
  toast = { id: Date.now(), text, action };
  toastSubs.forEach((f) => f());
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    toast = undefined;
    toastSubs.forEach((f) => f());
  }, ms);
}
export function ToastHost() {
  const t = useSyncExternalStore(
    (f) => {
      toastSubs.add(f);
      return () => toastSubs.delete(f);
    },
    () => toast,
  );
  if (!t) return null;
  return (
    <div className="toast" role="status">
      <span className="grow">{t.text}</span>
      {t.action && (
        <button
          onClick={() => {
            t.action!.run();
            toast = undefined;
            toastSubs.forEach((f) => f());
          }}
        >
          {t.action.label}
        </button>
      )}
    </div>
  );
}

// ---------- Android's back button ----------

const backStack: (() => void)[] = [];
/** While mounted, Android's back button calls this (the newest one first). */
export function useBack(fn: (() => void) | undefined) {
  const ref = useRef(fn);
  ref.current = fn;
  useEffect(() => {
    if (!fn) return;
    const h = () => ref.current?.();
    backStack.push(h);
    return () => {
      const i = backStack.lastIndexOf(h);
      if (i >= 0) backStack.splice(i, 1);
    };
  }, [!fn]); // eslint-disable-line react-hooks/exhaustive-deps
}
/** Answers false when nothing handled it (the app goes to the background). */
export function handleBack(): boolean {
  const h = backStack[backStack.length - 1];
  if (!h) return false;
  h();
  return true;
}

/** A question with two answers, as a sheet. */
export function Confirm({
  title,
  text,
  yes,
  no = 'Cancel',
  danger,
  onYes,
  onNo,
  onClose,
}: {
  title: string;
  text?: ReactNode;
  yes: string;
  no?: string;
  danger?: boolean;
  onYes: () => void;
  /** The second button does something besides closing (Leave without saving). */
  onNo?: () => void;
  onClose: () => void;
}) {
  return (
    <Sheet title={title} onClose={onClose}>
      {text && <p className="p muted">{text}</p>}
      <div className="btn-col">
        <button
          className={danger ? 'btn danger' : 'btn'}
          onClick={() => {
            onYes();
            onClose();
          }}
        >
          {yes}
        </button>
        <button
          className="btn white"
          onClick={() => {
            onClose();
            onNo?.();
          }}
        >
          {no}
        </button>
      </div>
    </Sheet>
  );
}

export function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label className="field">
      <span>{label}</span>
      {children}
    </label>
  );
}
