// Makes the app's launcher icons: one per note colour × bar colour (Settings → Look and colours
// switches between them, android/.../AppIcons.java), the notification icon, and the activity-alias
// list for AndroidManifest.xml. Run with: npm run icons
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';

const NOTES = { yellow: '#F5C842', orange: '#F2994A', coral: '#F27C6E', pink: '#F2A0C4', green: '#7BCB8E', teal: '#4FC3C7', blue: '#6AA9F2', lavender: '#C9B8FF' };
const BARS = { charcoal: '#2A2823', navy: '#1F2A44', plum: '#2F2550', forest: '#1F3B2D' };
const res = new URL('../android/app/src/main/res/', import.meta.url);
const dir = (p) => (mkdirSync(new URL(p, res), { recursive: true }), new URL(p, res));
const darker = (hex, t = 0.22) => {
  const n = parseInt(hex.slice(1), 16);
  const c = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => Math.round(v * (1 - t)));
  return '#' + c.map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase();
};

// The logo is drawn in a 100 × 100 box; the adaptive icon is 108 × 108 with a 66 safe circle.
const logo = (note, bar, mono = false) => `<?xml version="1.0" encoding="utf-8"?>
<!-- Made by tools/make-icons.mjs. -->
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="108dp" android:height="108dp" android:viewportWidth="108" android:viewportHeight="108">
    <group android:scaleX="0.74" android:scaleY="0.74" android:pivotX="54" android:pivotY="54">
        <group android:translateX="4" android:translateY="4">
            <group android:rotation="-6" android:pivotX="50" android:pivotY="50">
                <path android:fillColor="${mono ? '#80FFFFFF' : note}" android:pathData="M24,22h52v40L62,76H24z" />
                <path android:fillColor="${mono ? '#B3FFFFFF' : darker(note)}" android:pathData="M76,62L62,76V62z" />
                <path android:fillColor="#73FFFFFF" android:pathData="M42.5,17h15a1.5,1.5 0,0 1,1.5 1.5v6a1.5,1.5 0,0 1,-1.5 1.5h-15a1.5,1.5 0,0 1,-1.5 -1.5v-6a1.5,1.5 0,0 1,1.5 -1.5z" />
                <path android:strokeColor="${mono ? '#FFFFFFFF' : bar}" android:strokeWidth="7" android:strokeLineCap="round" android:strokeLineJoin="round" android:fillColor="#00000000" android:pathData="M36,47l9,9 18,-20" />
            </group>
        </group>
    </group>
</vector>
`;

const drawable = dir('drawable/');
const anydpi = dir('mipmap-anydpi-v26/');
const values = dir('values/');
let colours = '<?xml version="1.0" encoding="utf-8"?>\n<!-- Made by tools/make-icons.mjs. -->\n<resources>\n';
for (const [b, hex] of Object.entries(BARS)) colours += `    <color name="bar_${b}">${hex}</color>\n`;
colours += '</resources>\n';
writeFileSync(new URL('icon_colours.xml', values), colours);
writeFileSync(new URL('ic_mono.xml', drawable), logo('#FFFFFF', '#FFFFFF', true));

const adaptive = (n, b) => `<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/bar_${b}" />
    <foreground android:drawable="@drawable/ic_fg_${n}_${b}" />
    <monochrome android:drawable="@drawable/ic_mono" />
</adaptive-icon>
`;
let aliases = '';
for (const [n, note] of Object.entries(NOTES)) {
  for (const [b, bar] of Object.entries(BARS)) {
    writeFileSync(new URL(`ic_fg_${n}_${b}.xml`, drawable), logo(note, bar));
    writeFileSync(new URL(`ic_launcher_${n}_${b}.xml`, anydpi), adaptive(n, b));
    const on = n === 'yellow' && b === 'charcoal';
    aliases += `        <activity-alias
            android:name=".Icon_${n}_${b}"
            android:enabled="${on}"
            android:exported="true"
            android:icon="@mipmap/ic_launcher_${n}_${b}"
            android:roundIcon="@mipmap/ic_launcher_${n}_${b}"
            android:label="@string/app_name"
            android:targetActivity=".MainActivity">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity-alias>
`;
  }
}
writeFileSync(new URL('ic_launcher.xml', anydpi), adaptive('yellow', 'charcoal'));
writeFileSync(new URL('ic_launcher_round.xml', anydpi), adaptive('yellow', 'charcoal'));

// The notification icon: Android shows it white, so it's an outline of the note with the tick.
writeFileSync(
  new URL('ic_stat_todo.xml', drawable),
  `<?xml version="1.0" encoding="utf-8"?>
<!-- Made by tools/make-icons.mjs. -->
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="24dp" android:height="24dp" android:viewportWidth="24" android:viewportHeight="24">
    <path android:strokeColor="#FFFFFFFF" android:strokeWidth="2" android:strokeLineJoin="round" android:fillColor="#00000000" android:pathData="M4,4h16v10l-6,6H4z" />
    <path android:strokeColor="#FFFFFFFF" android:strokeWidth="2.2" android:strokeLineCap="round" android:strokeLineJoin="round" android:fillColor="#00000000" android:pathData="M8,11.5l3,3 5,-5.5" />
</vector>
`,
);

// Into the manifest, between the markers.
const manifest = new URL('../AndroidManifest.xml', res);
const m = readFileSync(manifest, 'utf8');
const start = '<!-- icons:start (tools/make-icons.mjs) -->';
const end = '<!-- icons:end -->';
const a = m.indexOf(start);
const z = m.indexOf(end);
if (a < 0 || z < 0) throw new Error('icon markers missing from AndroidManifest.xml');
writeFileSync(manifest, m.slice(0, a + start.length) + '\n' + aliases + '        ' + m.slice(z));
console.log(`${Object.keys(NOTES).length * Object.keys(BARS).length} icons made`);
