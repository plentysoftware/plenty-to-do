import { useRef, useState } from 'react';
import { readBackup, restoreReplace } from '../lib/backup';
import { pairWith, readCode } from '../lib/lan';
import { setSettings, update, useData } from '../lib/store';
import type { Data } from '../lib/types';
import { Banner, Field, Icon, Logo, Sheet, showToast, SwitchRow, useBack } from './components';
import { HaConnect } from './HomeAssistant';
import { Scanner } from './Scanner';
import { AgreementText, LookChoice, pickLook } from './Settings';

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
        <button className="a11y-btn" aria-label="Accessibility" onClick={() => setA11y(true)}>
          Aa
        </button>
        <div className="welcome-top">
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
        </div>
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
            <div className="choices" role="group" aria-label="Text size">
              {(
                [
                  ['normal', 'Normal text'],
                  ['large', 'Large'],
                  ['larger', 'Larger'],
                ] as const
              ).map(([v, label]) => (
                <button key={v} className="choice" aria-pressed={d.settings.textSize === v} onClick={() => setSettings({ textSize: v })}>
                  {label}
                </button>
              ))}
            </div>
            <div className="card">
              <SwitchRow label="Bold text" checked={d.settings.boldText} onChange={(v) => setSettings({ boldText: v })} />
              <SwitchRow label="Less movement" checked={d.settings.reduceMotion} onChange={(v) => setSettings({ reduceMotion: v })} />
            </div>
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
        <a className="link" href="https://github.com/d-plenty/plenty-to-do/blob/main/PRIVACY.md" target="_blank" rel="noreferrer">
          Read the full agreement and privacy policy <Icon name="right" size={14} />
        </a>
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

function Step({ title, sub, icon, dots, back, children }: { title: string; sub: string; icon: string; dots: React.ReactNode; back: () => void; children: React.ReactNode }) {
  return (
    <div className="page">
      <Banner title={title} sub={sub} subIcon={icon} back={back}>
        {dots}
      </Banner>
      <div className="scroll" style={{ display: 'flex', flexDirection: 'column' }}>
        <div className="body" style={{ flex: 1 }}>
          {children}
        </div>
      </div>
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
  const [found, setFound] = useState<Data>();
  const [error, setError] = useState<string>();
  return (
    <Step title="Restore from a backup" sub="Pick a Plenty To Do backup file" icon="file" dots={dots} back={onBack}>
      <p className="p muted">Automatic backups are in Documents/Plenty To Do on your phone, or pick one you saved or were sent.</p>
      {error && <div className="warn-box">{error}</div>}
      {found && (
        <div className="card pad">
          <span className="t-strong">Backup found</span>
          <span className="small muted">
            {found.lists.filter((l) => !l.deleted).length} lists and {found.todos.filter((t) => !t.deleted).length} to-dos
          </span>
        </div>
      )}
      <div className="btn-col" style={{ marginTop: 'auto' }}>
        {found ? (
          <button
            className="btn"
            onClick={() => {
              restoreReplace(found);
              showToast(found.ha.enabled ? 'Restored. Link Home Assistant again in Settings to keep syncing.' : 'Restored');
            }}
          >
            Restore
          </button>
        ) : (
          <button className="btn" onClick={() => file.current?.click()}>
            <Icon name="file" size={18} /> Pick the backup file
          </button>
        )}
        {found && (
          <button className="btn white" onClick={() => file.current?.click()}>
            Pick a different file
          </button>
        )}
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
