import { App as CapApp } from '@capacitor/app';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { autoBackup } from './lib/backup';
import { haForeground, startHa } from './lib/ha';
import { lanForeground, startLan } from './lib/lan';
import { isNative } from './lib/native';
import { flush, start } from './lib/persist';
import { setReminderOpener, startReminders } from './lib/reminders';
import { getData, onChange } from './lib/store';
import { applyTheme } from './lib/theme';
import './styles.css';
import { App } from './ui/App';
import { handleBack, setLongerMessages } from './ui/components';
import { wireKeyboard } from './lib/keyboard';
import { Native } from './lib/native';
import { openList } from './ui/nav';

async function boot() {
  const d = await start();
  applyTheme(d.settings);
  createRoot(document.getElementById('root')!).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );

  setReminderOpener(openList);
  setLongerMessages(() => getData().settings.longerMessages);
  wireKeyboard();
  void startReminders();
  startHa();

  // Sharing with other phones starts once set up (the Join step starts it itself).
  let lanOn = false;
  const lanIfReady = () => {
    if (!lanOn && getData().setupDone && isNative()) {
      lanOn = true;
      void startLan();
      lanForeground(true);
    }
  };
  lanIfReady();
  onChange(() => lanIfReady());

  void autoBackup();

  if (isNative()) {
    await CapApp.addListener('backButton', () => {
      if (!handleBack()) {
        // Leaving the app: a new icon (Look and colours) can go on now.
        void flush().then(() => Native.applyIconNow().catch(() => undefined));
        void CapApp.minimizeApp();
      }
    });
    await CapApp.addListener('appStateChange', ({ isActive }) => {
      haForeground(isActive);
      if (lanOn) lanForeground(isActive);
      if (!isActive) {
        void flush();
        void autoBackup();
      } else applyTheme(getData().settings);
    });
  }
  addEventListener('pagehide', () => void flush());
}

void boot();
