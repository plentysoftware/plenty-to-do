import { useRef, useState } from 'react';
import { readBackup, type Incoming } from '../lib/backup';
import { pairWith, readCode } from '../lib/lan';
import { setSettings, update, useData } from '../lib/store';
import { Banner, Field, Icon, Logo, Sheet, showToast, useBack } from './components';
import { HaConnect } from './HomeAssistant';
import { Scanner } from './Scanner';
import { ImportSheet } from './ImportSheet';
import { AccessibilityOptions, AgreementText, LookChoice, PolicyText, pickLook } from './Settings';

type Way = 'setup' | 'restore' | 'join';
type Step = 'welcome' | 'agree' | 'name' | 'look' | 'ha' | 'ha-link' | 'restore' | 'join';

const finish = () => update((d) => ({ ...d, setupDone: true, agreedAt: d.agreedAt ?? Date.now() }), 'settings');

/**
 * First open: Welcome (Set up, Restore from a backup, or Join from another device), the short
 * agreement, your name, the look, and then Home Assistant yes or no. Permissions (notifications,
 * camera) are asked the first time they're needed, not here.
 */
export function Setup() {
  const d = useData();
  const [step, setStep] = useState<Step>('welcome');
  const [way, setWay] = useState<Way>('setup');
  const [a11y, setA11y] = useState(false);
  const [policy, setPolicy] = useState(false);
  const back: Partial<Record<Step, Step>> = { agree: 'welcome', name: 'agree', look: 'name', ha: 'look', 'ha-link': 'ha', restore: 'look', join: 'look' };
  useBack(step === 'welcome' ? undefined : () => setStep(back[step] ?? 'welcome'));
  const go = (w: Way) => {
    setWay(w);
    setStep('agree');
  };
  const order: Step[] = ['agree', 'name', 'look', way === 'setup' ? 'ha' : way];
  const dots = (
    <div className="steps" aria-hidden="true">
      {order.map((s) => (
        <i key={s} className={order.indexOf(step === 'ha-link' ? 'ha' : step) >= order.indexOf(s) ? 'on' : ''} />
      ))}
    </div>
  );

  if (step === 'welcome') {
    return (
      <div className="welcome">
        <button className="a11y-btn" onClick={() => setA11y(true)}>
          <Icon name="text" size={18} /> Accessibility
        </button>
        <main className="welcome-top">
          <div className="logo-pop">
            <Logo size={148} />
          </div>
          <h1>
            Welcome to
            <br />
            <span>Plenty To Do</span>
          </h1>
          <p>Simple to-do lists that stay on your phone. Works with Home Assistant if you have it.</p>
          <span style={{ fontSize: '0.8125rem', fontWeight: 600, color: '#F5C842' }}>Free · No ads · No account</span>
        </main>
        <div className="welcome-bottom btn-col">
          <button className="btn" onClick={() => go('setup')}>
            Set up
          </button>
          <button className="btn white" onClick={() => go('restore')}>
            <Icon name="file" size={18} /> Restore from a backup
          </button>
          <button className="btn white" onClick={() => go('join')}>
            <Icon name="qr" size={18} /> Join from another device
          </button>
        </div>
        {a11y && (
          <Sheet title="Accessibility" onClose={() => setA11y(false)}>
            <AccessibilityOptions s={d.settings} />
            <button className="btn" onClick={() => setA11y(false)}>
              Done
            </button>
          </Sheet>
        )}
      </div>
    );
  }

  if (step === 'agree') {
    return (
      <Step title="The short version" sub="Before you start" icon="shield" dots={dots} back={() => setStep('welcome')}>
        <AgreementText />
        <button className="link" onClick={() => setPolicy(true)}>
          Read the full agreement and privacy policy <Icon name="right" size={14} />
        </button>
        {policy && (
          <Sheet title="Agreement and privacy" onClose={() => setPolicy(false)}>
            <PolicyText />
            <button className="btn" onClick={() => setPolicy(false)}>
              Close
            </button>
          </Sheet>
        )}
        <div style={{ marginTop: 'auto' }}>
          <button
            className="btn"
            onClick={() => {
              update((x) => ({ ...x, agreedAt: Date.now() }), 'settings');
              setStep('name');
            }}
          >
            I agree
          </button>
        </div>
      </Step>
    );
  }

  if (step === 'name') return <NameStep dots={dots} onBack={() => setStep('agree')} onNext={() => setStep('look')} />;

  if (step === 'look') {
    return (
      <Step title="Pick your look" sub="You can change this later in Settings" icon="palette" dots={dots} back={() => setStep('name')}>
        <LookChoice value={d.settings.look} onPick={(l) => pickLook(d, l)} />
        <div style={{ marginTop: 'auto' }}>
          <button className="btn" onClick={() => setStep(way === 'setup' ? 'ha' : way)}>
            Next
          </button>
        </div>
      </Step>
    );
  }

  if (step === 'ha') {
    return (
      <Step title="Home Assistant?" sub="Optional · skip it if you don’t use it" icon="home" dots={dots} back={() => setStep('look')}>
        <div className="card pad">
          <span className="row-icon" style={{ width: '3.25rem', height: '3.25rem', borderRadius: '0.875rem' }}>
            <Icon name="home" size={28} />
          </span>
          <h2 className="title">Sync with Home Assistant?</h2>
          <p className="p muted">Your Home Assistant to-do lists show up here, and anything you add on either side turns up on the other.</p>
        </div>
        <span className="small muted" style={{ display: 'flex', gap: '0.5rem', alignItems: 'center' }}>
          <Icon name="info" size={16} /> No Home Assistant? No problem, just make your own lists.
        </span>
        <div className="btn-col" style={{ marginTop: 'auto' }}>
          <button className="btn" onClick={() => setStep('ha-link')}>
            <Icon name="home" size={19} /> Yes, link Home Assistant
          </button>
          <button className="btn white" onClick={finish}>
            No, start my own lists
          </button>
        </div>
      </Step>
    );
  }

  if (step === 'ha-link') return <HaConnect inSetup onBack={() => setStep('ha')} onDone={finish} />;
  if (step === 'restore') return <RestoreStep dots={dots} onBack={() => setStep('look')} />;
  return <JoinStep dots={dots} onBack={() => setStep('look')} />;
}

function Step({ title, sub, dots, back, children }: { title: string; sub?: string; icon?: string; dots: React.ReactNode; back: () => void; children: React.ReactNode }) {
  return (
    <div className="page">
      <Banner title={title} back={back}>
        {dots}
      </Banner>
      <main className="scroll" style={{ display: 'flex', flexDirection: 'column' }}>
        <div className="body" style={{ flex: 1 }}>
          {sub && <p className="p muted small">{sub}</p>}
          {children}
        </div>
      </main>
    </div>
  );
}

function NameStep({ dots, onBack, onNext }: { dots: React.ReactNode; onBack: () => void; onNext: () => void }) {
  const d = useData();
  const [name, setName] = useState(d.settings.name);
  const next = () => {
    setSettings({ name: name.trim() });
    onNext();
  };
  return (
    <Step title="What should we call you?" sub="Any name or nickname" icon="user" dots={dots} back={onBack}>
      <Field label="Your name">
        <input className="input" autoFocus value={name} placeholder="Your name" onChange={(e) => setName(e.target.value)} onKeyDown={(e) => e.key === 'Enter' && next()} />
      </Field>
      <div className="btn-col" style={{ marginTop: 'auto' }}>
        <button className="btn" onClick={next}>
          Next
        </button>
        <button
          className="btn white"
          onClick={() => {
            setSettings({ name: '' });
            onNext();
          }}
        >
          Skip
        </button>
      </div>
    </Step>
  );
}

function RestoreStep({ dots, onBack }: { dots: React.ReactNode; onBack: () => void }) {
  const file = useRef<HTMLInputElement>(null);
  const [found, setFound] = useState<Incoming>();
  const [error, setError] = useState<string>();
  return (
    <Step title="Restore from a backup" sub="Pick a Plenty To Do backup file" icon="file" dots={dots} back={onBack}>
      <p className="p muted">Automatic backups are in Documents/Plenty To Do on your phone, or in the cloud folder you picked. Android's file picker shows both.</p>
      {error && (
        <div className="warn-box" role="alert">
          {error}
        </div>
      )}
      <div className="btn-col" style={{ marginTop: 'auto' }}>
        <button className="btn" onClick={() => file.current?.click()}>
          <Icon name="file" size={18} /> Pick the backup file
        </button>
      </div>
      <input
        ref={file}
        type="file"
        accept="application/json,.json"
        hidden
        onChange={async (e) => {
          const f = e.target.files?.[0];
          e.target.value = '';
          if (!f) return;
          try {
            setFound(readBackup(await f.text()));
            setError(undefined);
          } catch (err) {
            setError(err instanceof Error ? err.message : String(err));
          }
        }}
      />
      {found && (
        <ImportSheet
          incoming={found}
          onClose={() => setFound(undefined)}
          onDone={() => {
            if (found.data.ha.home) showToast('Restored. Link Home Assistant again in Settings to keep syncing.');
          }}
        />
      )}
    </Step>
  );
}

function JoinStep({ dots, onBack }: { dots: React.ReactNode; onBack: () => void }) {
  const [scan, setScan] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  return (
    <Step title="Join from another device" sub="Same Wi-Fi as the other phone" icon="qr" dots={dots} back={onBack}>
      <p className="p">On the other phone, open Plenty To Do → Settings → Share with a device → Show my code, and tick the lists to share. Then scan its code here.</p>
      {error && <div className="warn-box">{error}</div>}
      <div className="btn-col" style={{ marginTop: 'auto' }}>
        <button className="btn" disabled={busy} onClick={() => setScan(true)}>
          <Icon name="camera" size={18} /> {busy ? 'Joining…' : 'Scan the code'}
        </button>
        <button className="btn white" onClick={finish}>
          Skip for now
        </button>
      </div>
      {scan && (
        <Scanner
          title="Scan the other phone's code"
          accept={(t) => (readCode(t) ? undefined : "That's not a Plenty To Do pairing code.")}
          onClose={() => setScan(false)}
          onCode={async (t) => {
            setScan(false);
            const c = readCode(t)!;
            setBusy(true);
            try {
              const name = await pairWith(c, []);
              showToast(`Joined ${name}`);
              finish();
            } catch (e) {
              setError(e instanceof Error ? e.message : String(e));
            } finally {
              setBusy(false);
            }
          }}
        />
      )}
    </Step>
  );
}
