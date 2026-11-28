import qrcode from 'qrcode-generator';
import { useEffect, useMemo, useState } from 'react';
import { cancelCode, clearJustPaired, codeText, editPeer, forgetPeer, pairWith, readCode, setPairingLists, showCode, syncPeers, useLan, type PairCode } from '../lib/lan';
import { isNative } from '../lib/native';
import { liveLists, useData } from '../lib/store';
import type { Peer } from '../lib/types';
import { Banner, Confirm, Icon, Info, Sheet, showToast } from './components';
import { ago } from './ListView';
import { Scanner } from './Scanner';

function QrSvg({ text }: { text: string }) {
  const svg = useMemo(() => {
    const q = qrcode(0, 'M');
    q.addData(text);
    q.make();
    return q.createSvgTag({ cellSize: 4, margin: 0, scalable: true });
  }, [text]);
  return <div role="img" aria-label="Pairing code" dangerouslySetInnerHTML={{ __html: svg }} />;
}

function ListTicks({ value, onChange }: { value: string[]; onChange: (v: string[]) => void }) {
  const d = useData();
  const lists = liveLists(d);
  if (!lists.length) return <div className="info-box">No lists yet. Make one first, or pair now and get the other phone's.</div>;
  return (
    <div className="card">
      {lists.map((l) => (
        <label key={l.id} className="row">
          <input type="checkbox" className="check" checked={value.includes(l.id)} onChange={(e) => onChange(e.target.checked ? [...value, l.id] : value.filter((x) => x !== l.id))} />
          <span className="grow">
            <span className="label">{l.name}</span>
            {l.source === 'ha' && <span className="tiny muted">Home Assistant. If the other phone has Home Assistant too, it gets this from there.</span>}
          </span>
        </label>
      ))}
    </div>
  );
}

/** Settings → Share with a device: show a code, scan one, and the phones paired with this one. */
export function DevicesScreen({ onBack }: { onBack: () => void }) {
  const d = useData();
  const lan = useLan();
  const [mode, setMode] = useState<'list' | 'show' | 'scan'>('list');
  const [lists, setLists] = useState<string[]>(() => liveLists(d).filter((l) => l.source !== 'ha').map((l) => l.id));
  const [code, setCode] = useState<PairCode>();
  const [error, setError] = useState<string>();
  const [scanning, setScanning] = useState(false);
  const [busy, setBusy] = useState(false);
  const [edit, setEdit] = useState<Peer>();

  useEffect(() => {
    if (mode !== 'show') return;
    setError(undefined);
    showCode(lists)
      .then(setCode)
      .catch((e) => setError(e instanceof Error ? e.message : String(e)));
    return () => cancelCode();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [mode]);
  useEffect(() => setPairingLists(lists), [lists]);
  useEffect(() => {
    if (lan.justPaired) {
      showToast(`Paired with ${lan.justPaired}`);
      clearJustPaired();
      setMode('list');
    }
  }, [lan.justPaired]);

  const scanned = async (text: string) => {
    setScanning(false);
    const c = readCode(text);
    if (!c) return;
    setBusy(true);
    setError(undefined);
    try {
      const name = await pairWith(c, lists);
      showToast(`Paired with ${name}`);
      setMode('list');
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  if (mode !== 'list') {
    return (
      <div className="page">
        <Banner title="Share with a device" back={() => setMode('list')} />
        <main className="scroll">
          <div className="body">
            <div role="tablist" style={{ display: 'grid', gridTemplateColumns: 'repeat(2, minmax(0, 1fr))', gap: '0.25rem', background: 'var(--chip)', borderRadius: '0.75rem', padding: '0.25rem' }}>
              {(['show', 'scan'] as const).map((m) => (
                <button
                  key={m}
                  role="tab"
                  aria-selected={mode === m}
                  onClick={() => setMode(m)}
                  style={{ minHeight: '2.5rem', borderRadius: '0.5625rem', border: 'none', background: mode === m ? 'var(--card)' : 'transparent', color: mode === m ? 'var(--ink)' : 'var(--on-chip)', fontWeight: 700, fontSize: '0.8125rem', display: 'flex', alignItems: 'center', justifyContent: 'center', gap: '0.375rem' }}
                >
                  <Icon name={m === 'show' ? 'qr' : 'camera'} size={16} />
                  {m === 'show' ? 'Show my code' : 'Scan a code'}
                </button>
              ))}
            </div>
            {error && (
              <div className="warn-box">
                <Icon name="alert" size={18} color="var(--due)" />
                <span>{error}</span>
              </div>
            )}
            {mode === 'show' ? (
              <div className="card pad" style={{ alignItems: 'center' }}>
                {code ? (
                  <div className="qr">
                    <QrSvg text={codeText(code)} />
                  </div>
                ) : (
                  !error && <span className="muted">Getting the code ready…</span>
                )}
                <span className="small muted" style={{ textAlign: 'center' }}>
                  On the other phone, open Plenty To Do → Settings → Share with a device → Scan a code.
                </span>
              </div>
            ) : (
              <div className="card pad" style={{ alignItems: 'center', textAlign: 'center' }}>
                <Icon name="camera" size={40} color="var(--strong)" />
                <span className="small muted">Show the code on the other phone, then scan it here.</span>
                <button className="btn" disabled={busy} onClick={() => setScanning(true)}>
                  {busy ? 'Pairing…' : 'Scan the code'}
                </button>
              </div>
            )}
            <section style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
              <h2 className="h2">Lists to share</h2>
              <ListTicks value={lists} onChange={setLists} />
            </section>
          </div>
        </main>
        {scanning && (
          <Scanner
            title="Scan the other phone's code"
            accept={(t) => (readCode(t) ? undefined : "That's not a Plenty To Do pairing code.")}
            onCode={(t) => void scanned(t)}
            onClose={() => setScanning(false)}
          />
        )}
      </div>
    );
  }

  return (
    <div className="page">
      <Banner title="Share with a device" back={onBack} />
      <main className="scroll">
        <div className="body">
          <p className="p">
            Share lists with another phone or tablet on the same Wi-Fi, no internet or account needed.{' '}
            <Info title="How sharing works">
              <span>One phone shows a code and the other scans it. After that, the two keep the lists you picked in step whenever both have Plenty To Do open on the same Wi-Fi.</span>
              <span>Everything goes straight from one phone to the other, sealed with a key only those two phones have.</span>
              <span>Home Assistant lists: if both phones are linked to Home Assistant, they already share them through it. A phone without Home Assistant can get them from one that has it.</span>
              <span>Reminders stay on each phone.</span>
            </Info>
          </p>
          {!isNative() && <div className="info-box">Sharing works in the phone app.</div>}
          {isNative() && (
            <span className="small muted" style={{ display: 'flex', alignItems: 'center', gap: '0.375rem' }}>
              <Icon name="wifi" size={15} /> {lan.ip ? `On Wi-Fi (${lan.ip})` : 'Not on Wi-Fi. Both phones need to be on the same Wi-Fi.'}
            </span>
          )}
          <div className="btn-col">
            <button className="btn" onClick={() => setMode('show')}>
              <Icon name="qr" size={18} /> Show my code
            </button>
            <button className="btn white" onClick={() => setMode('scan')}>
              <Icon name="camera" size={18} /> Scan a code
            </button>
          </div>
          {d.peers.length > 0 && (
            <section style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
              <div className="row-between">
                <h2 className="h2">Paired</h2>
                <button
                  className="link"
                  disabled={lan.syncing}
                  onClick={async () => {
                    const r = await syncPeers(true);
                    showToast(r.ok ? `Synced with ${r.ok} ${r.ok === 1 ? 'phone' : 'phones'}` : 'No paired phones found on this Wi-Fi');
                  }}
                >
                  <Icon name="sync" size={15} /> {lan.syncing ? 'Syncing…' : 'Sync now'}
                </button>
              </div>
              <div className="card">
                {d.peers.map((p) => (
                  <button key={p.id} className="row" onClick={() => setEdit(p)}>
                    <span className="row-icon">
                      <Icon name="phone" size={19} />
                    </span>
                    <span className="grow">
                      <span className="label">{p.name}</span>
                      <span className="small value">
                        {p.lists.length} {p.lists.length === 1 ? 'list' : 'lists'} · {p.lastSync ? `synced ${ago(p.lastSync)}` : 'not synced yet'}
                      </span>
                      {p.lastError && <span className="tiny due">{p.lastError}</span>}
                    </span>
                    <Icon name="right" size={18} color="var(--muted)" />
                  </button>
                ))}
              </div>
            </section>
          )}
        </div>
      </main>
      {edit && <PeerSheet p={d.peers.find((x) => x.id === edit.id) ?? edit} onClose={() => setEdit(undefined)} />}
    </div>
  );
}

function PeerSheet({ p, onClose }: { p: Peer; onClose: () => void }) {
  const [sure, setSure] = useState(false);
  return (
    <Sheet title={p.name} onClose={onClose}>
      <h2 className="h2">Lists shared with {p.name}</h2>
      <ListTicks
        value={p.lists}
        onChange={(v) => {
          const off = p.lists.filter((x) => !v.includes(x));
          editPeer(p.id, { lists: v, blocked: [...new Set([...(p.blocked ?? []), ...off])].filter((x) => !v.includes(x)) });
        }}
      />
      <span className="tiny muted">Unticking a list stops sharing it from now on. It stays on both phones.</span>
      <button className="btn danger" onClick={() => setSure(true)}>
        Unpair
      </button>
      {sure && (
        <Confirm
          title={`Unpair ${p.name}?`}
          text="The lists stay on both phones; they just stop keeping in step."
          yes="Unpair"
          danger
          onYes={() => {
            void forgetPeer(p.id);
            onClose();
          }}
          onClose={() => setSure(false)}
        />
      )}
    </Sheet>
  );
}
