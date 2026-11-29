import { useEffect, useState } from 'react';
import { backupNow, backupNudgeDue } from '../lib/backup';
import { setSettings, shoppingLists, useData } from '../lib/store';
import { applyIcon, applyTheme } from '../lib/theme';
import { Icon, Sheet, showToast, ToastHost, useBack } from './components';
import { ListView } from './ListView';
import { ListsScreen } from './Lists';
import { goTab, pop, useNav, type Tab } from './nav';
import { SettingsPageView, SettingsScreen } from './Settings';
import { Setup } from './Setup';
import { ShoppingScreen } from './Shopping';
import { ArchivePage } from './Notes';
import { TodayScreen } from './Today';

export function App() {
  const d = useData();
  const nav = useNav();
  const s = d.settings;
  useEffect(() => {
    applyTheme(s);
    const m = matchMedia('(prefers-color-scheme: dark)');
    const f = () => applyTheme(s);
    m.addEventListener('change', f);
    return () => m.removeEventListener('change', f);
  }, [s]);
  useEffect(() => {
    if (d.setupDone) applyIcon(s);
  }, [d.setupDone, s.accentColour, s.barColour, s.iconFollows]); // eslint-disable-line react-hooks/exhaustive-deps

  const top = nav.stack[nav.stack.length - 1];
  useBack(top ? pop : nav.tab !== 'lists' ? () => goTab('lists') : undefined);

  if (!d.setupDone) {
    return (
      <div className="app">
        <Setup />
        <ToastHost />
      </div>
    );
  }

  const showShopping = shoppingLists(d).length > 0 || s.shoppingTab;
  const tab: Tab = nav.tab === 'shopping' && !showShopping ? 'lists' : nav.tab;
  let screen: React.ReactNode;
  if (top?.p === 'list') screen = <ListView key={top.id} listId={top.id} onBack={pop} />;
  else if (top?.p === 'archive') screen = <ArchivePage onBack={pop} />;
  else if (top?.p === 'settings') screen = <SettingsPageView key={top.s} s={top.s} />;
  else if (tab === 'today') screen = <TodayScreen />;
  else if (tab === 'shopping') screen = <ShoppingScreen />;
  else if (tab === 'settings') screen = <SettingsScreen />;
  else screen = <ListsScreen />;

  const tabs: { id: Tab; label: string; icon: string }[] = [
    { id: 'today', label: 'Today', icon: 'sun' },
    { id: 'lists', label: 'Lists', icon: 'list' },
    ...(showShopping ? [{ id: 'shopping' as Tab, label: 'Shopping', icon: 'cart' }] : []),
    { id: 'settings', label: 'Settings', icon: 'cog' },
  ];

  return (
    <div className="app">
      {screen}
      <nav className="tabs" aria-label="Main">
        {tabs.map((t) => (
          <button key={t.id} className="tab" aria-current={tab === t.id && !top ? 'page' : undefined} onClick={() => goTab(t.id)}>
            <span className="tab-icon">
              <span className="tab-dot" />
              <Icon name={t.icon} size={24} />
            </span>
            <span>{t.label}</span>
          </button>
        ))}
      </nav>
      <BackupNudge />
      <ToastHost />
    </div>
  );
}

/** Backups off and a few to-dos in: a nudge (then a week after Not now, then every 30 days). */
function BackupNudge() {
  const d = useData();
  const [shown, setShown] = useState(false);
  useEffect(() => {
    if (backupNudgeDue(d)) setShown(true);
    // Once per app open is plenty.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  if (!shown) return null;
  const later = (days: number) => {
    setSettings({ backupNudgeAt: Date.now() + days * 86_400_000 });
    setShown(false);
  };
  return (
    <Sheet title="Back up your lists?" onClose={() => later(7)}>
      <p className="p muted">If this phone is lost or reset, a backup brings your lists back. Plenty To Do can keep one in Documents/Plenty To Do each day.</p>
      <div className="btn-col">
        <button
          className="btn"
          onClick={() => {
            setSettings({ autoBackup: true });
            void backupNow()
              .then((w) => showToast(`Backed up to ${w}`))
              .catch(() => undefined);
            setShown(false);
          }}
        >
          Turn on automatic backups
        </button>
        <button className="btn white" onClick={() => later(7)}>
          Not now
        </button>
      </div>
    </Sheet>
  );
}
