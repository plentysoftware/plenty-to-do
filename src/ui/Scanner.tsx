import { useEffect, useRef, useState } from 'react';
import { Icon } from './components';

// Scans another phone's pairing code with the camera (or from a photo). The QR reader is
// zxing-cpp compiled to WebAssembly (zxing-wasm), bundled in the app: nothing is downloaded.

type Reader = typeof import('zxing-wasm/reader');
let reader: Promise<Reader> | undefined;
function loadReader(): Promise<Reader> {
  if (!reader) {
    reader = (async () => {
      const [mod, { default: wasmUrl }] = await Promise.all([import('zxing-wasm/reader'), import('zxing-wasm/reader/zxing_reader.wasm?url')]);
      mod.prepareZXingModule({ overrides: { locateFile: (path: string, prefix: string) => (path.endsWith('.wasm') ? wasmUrl : prefix + path) } });
      return mod;
    })();
  }
  return reader;
}

async function decode(image: ImageData): Promise<string | undefined> {
  const { readBarcodes } = await loadReader();
  const r = await readBarcodes(image, { formats: ['QRCode'], tryHarder: true, maxNumberOfSymbols: 1 });
  return r.find((x) => x.isValid)?.text;
}

async function decodeFile(file: Blob): Promise<string | undefined> {
  const bmp = await createImageBitmap(file);
  const scale = Math.min(1, 1600 / Math.max(bmp.width, bmp.height));
  const c = document.createElement('canvas');
  c.width = Math.round(bmp.width * scale);
  c.height = Math.round(bmp.height * scale);
  const ctx = c.getContext('2d')!;
  ctx.drawImage(bmp, 0, 0, c.width, c.height);
  return decode(ctx.getImageData(0, 0, c.width, c.height));
}

/** Full screen camera. `accept` answers an error in words for a code that isn't the right kind, or undefined to take it. */
export function Scanner({ title, accept, onCode, onClose }: { title: string; accept: (text: string) => string | undefined; onCode: (text: string) => void; onClose: () => void }) {
  const video = useRef<HTMLVideoElement>(null);
  const [error, setError] = useState<string>();
  const [notice, setNotice] = useState<string>();
  const done = useRef(false);
  const file = useRef<HTMLInputElement>(null);

  const got = (text: string | undefined) => {
    if (!text || done.current) return;
    const wrong = accept(text);
    if (wrong) {
      setNotice(wrong);
      return;
    }
    done.current = true;
    onCode(text);
  };

  useEffect(() => {
    let stream: MediaStream | undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let stopped = false;
    const canvas = document.createElement('canvas');
    (async () => {
      try {
        if (!navigator.mediaDevices?.getUserMedia) throw new Error('No camera is available here.');
        stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: { ideal: 'environment' }, width: { ideal: 1280 }, height: { ideal: 720 } }, audio: false });
        if (stopped) return stream.getTracks().forEach((t) => t.stop());
        const v = video.current!;
        v.srcObject = stream;
        await v.play();
        void loadReader();
        const tick = async () => {
          if (stopped || done.current) return;
          if (v.videoWidth) {
            const s = Math.min(1, 960 / Math.max(v.videoWidth, v.videoHeight));
            canvas.width = Math.round(v.videoWidth * s);
            canvas.height = Math.round(v.videoHeight * s);
            const ctx = canvas.getContext('2d', { willReadFrequently: true })!;
            ctx.drawImage(v, 0, 0, canvas.width, canvas.height);
            got(await decode(ctx.getImageData(0, 0, canvas.width, canvas.height)).catch(() => undefined));
          }
          timer = setTimeout(() => void tick(), 180);
        };
        void tick();
      } catch (e) {
        const name = e instanceof DOMException ? e.name : '';
        setError(name === 'NotAllowedError' ? 'Plenty To Do needs the camera to scan the code. Allow it in Android’s settings, or pick a photo of the code instead.' : 'The camera didn’t start. Pick a photo of the code instead.');
      }
    })();
    return () => {
      stopped = true;
      if (timer) clearTimeout(timer);
      stream?.getTracks().forEach((t) => t.stop());
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <div className="scanner" role="dialog" aria-label={title}>
      <video ref={video} playsInline muted />
      <div className="scanner-frame" aria-hidden="true" />
      <div style={{ position: 'absolute', top: 'calc(var(--bar-top) + 1rem)', left: '1.25rem', right: '1.25rem', display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <strong style={{ fontSize: '1.0625rem' }}>{title}</strong>
        <button className="ibtn" style={{ background: 'rgba(255,255,255,0.18)', color: '#fff' }} aria-label="Close" onClick={onClose}>
          <Icon name="x" size={20} />
        </button>
      </div>
      <div className="scanner-bar">
        {(error || notice) && <div style={{ background: 'rgba(0,0,0,0.6)', padding: '0.75rem', borderRadius: '0.75rem', fontSize: '0.875rem' }}>{error ?? notice}</div>}
        <button className="btn" onClick={() => file.current?.click()}>
          <Icon name="camera" size={18} /> Pick a photo of the code
        </button>
        <input
          ref={file}
          type="file"
          accept="image/*"
          hidden
          onChange={async (e) => {
            const f = e.target.files?.[0];
            e.target.value = '';
            if (!f) return;
            const text = await decodeFile(f).catch(() => undefined);
            if (!text) setNotice('No code found in that photo. Try one that shows the whole code.');
            else got(text);
          }}
        />
      </div>
    </div>
  );
}
