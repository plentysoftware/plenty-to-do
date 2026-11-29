package family.plenty.todo;

import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.provider.Settings;
import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.ActivityCallback;
import com.getcapacitor.annotation.CapacitorPlugin;
import androidx.activity.result.ActivityResult;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONObject;

/** The app's own Android side (src/lib/native.ts): Home Assistant, the Wi-Fi bridge, the icon, the background check. */
@CapacitorPlugin(name = "PlentyNative")
public class PlentyNativePlugin extends Plugin {
    private final ExecutorService haThread = Executors.newSingleThreadExecutor();
    private final ExecutorService lanThread = Executors.newCachedThreadPool();
    private LanBridge lanBridge;

    @Override
    public void load() {
        HaCheckWorker.channel(getContext());
    }

    // ---------- Home Assistant ----------

    @PluginMethod
    public void haSetup(PluginCall call) {
        final String home = call.getString("home", "");
        final String away = call.getString("away", "");
        final String token = call.getString("token");
        haThread.execute(() -> {
            try {
                HomeAssistant.setup(getContext(), home, away, token);
                call.resolve();
            } catch (Exception e) {
                call.reject(e.getMessage() == null ? "Couldn't save." : e.getMessage());
            }
        });
    }

    @PluginMethod
    public void haHasToken(PluginCall call) {
        JSObject r = new JSObject();
        r.put("has", HomeAssistant.hasToken(getContext()));
        call.resolve(r);
    }

    @PluginMethod
    public void haForget(PluginCall call) {
        HomeAssistant.forget(getContext());
        HaCheckWorker.schedule(getContext(), false);
        call.resolve();
    }

    @PluginMethod
    public void haRequest(PluginCall call) {
        final String method = call.getString("method", "GET");
        final String path = call.getString("path", "");
        final String body = call.getString("body");
        haThread.execute(() -> {
            try {
                HomeAssistant.Answer a = HomeAssistant.request(getContext(), method, path, body);
                JSObject r = new JSObject();
                r.put("status", a.status);
                r.put("body", a.body);
                r.put("via", a.via);
                call.resolve(r);
            } catch (Exception e) {
                call.reject(e.getMessage() == null ? "Couldn't reach Home Assistant." : e.getMessage());
            }
        });
    }

    /** What the background check looks at; starts or stops it to match. */
    @PluginMethod
    public void bgConfig(PluginCall call) {
        String json = call.getString("json", "{}");
        try {
            JSONObject cfg = new JSONObject(json);
            getContext().getSharedPreferences(HaCheckWorker.PREFS, android.content.Context.MODE_PRIVATE).edit().putString("config", json).apply();
            HaCheckWorker.schedule(getContext(), cfg.optBoolean("enabled") && (cfg.optBoolean("changes") || cfg.optBoolean("newLists")));
            call.resolve();
        } catch (Exception e) {
            call.reject("Bad settings for the background check.");
        }
    }

    /** Where a tapped notification asked to go, once. */
    @PluginMethod
    public void takeOpen(PluginCall call) {
        JSObject r = new JSObject();
        String where = MainActivity.pendingOpen;
        MainActivity.pendingOpen = null;
        if (where != null) r.put("open", where);
        call.resolve(r);
    }

    /** The app's on screen: the "someone changed a list" notifications go. */
    @PluginMethod
    public void bgSeen(PluginCall call) {
        HaCheckWorker.seen(getContext());
        call.resolve();
    }

    // ---------- the icon and settings pages ----------

    /** Queues the launcher icon for these colours: it's switched when you leave the app (AppIcons). */
    @PluginMethod
    public void setIcon(PluginCall call) {
        String id = call.getString("id", "");
        JSObject r = new JSObject();
        r.put("ok", AppIcons.queue(getContext(), id));
        call.resolve(r);
    }

    /** Back from the Lists screen puts the app away: the queued icon can go on now. */
    @PluginMethod
    public void applyIconNow(PluginCall call) {
        AppIcons.applyQueued(getContext());
        call.resolve();
    }

    /**
     * Opens the keyboard for the box the page has just put the cursor in (a new to-do's words, say).
     * A WebView doesn't always raise it for a cursor the page placed. From Restock.
     */
    @PluginMethod
    public void showKeyboard(PluginCall call) {
        getActivity().runOnUiThread(() -> {
            try {
                android.view.View web = getBridge().getWebView();
                web.requestFocus();
                android.view.inputmethod.InputMethodManager imm =
                    (android.view.inputmethod.InputMethodManager) getContext().getSystemService(android.content.Context.INPUT_METHOD_SERVICE);
                if (imm != null) imm.showSoftInput(web, android.view.inputmethod.InputMethodManager.SHOW_IMPLICIT);
            } catch (Exception ignored) {
                // typing still works once the box is tapped
            }
            call.resolve();
        });
    }

    // ---------- backups: Documents, a picked folder, Nextcloud or WebDAV ----------

    private final ExecutorService backupThread = Executors.newSingleThreadExecutor();

    /** Android's folder picker: Google Drive, OneDrive, Dropbox, Nextcloud and the phone's own folders show up there. */
    @PluginMethod
    public void pickFolder(PluginCall call) {
        Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
        i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
        startActivityForResult(call, i, "folderPicked");
    }

    @ActivityCallback
    private void folderPicked(PluginCall call, ActivityResult result) {
        if (call == null) return;
        Intent data = result.getData();
        if (result.getResultCode() != android.app.Activity.RESULT_OK || data == null || data.getData() == null) {
            call.reject("No folder picked");
            return;
        }
        Uri tree = data.getData();
        try {
            getContext().getContentResolver().takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
        } catch (Exception ignored) {
            // some pickers don't offer lasting access; writing still works this time
        }
        JSObject r = new JSObject();
        r.put("uri", tree.toString());
        r.put("name", Backups.folderName(getContext(), tree));
        call.resolve(r);
    }

    /** Saves one backup: target "documents", "folder" (with uri) or "dav". */
    @PluginMethod
    public void writeBackup(PluginCall call) {
        final String target = call.getString("target", "documents");
        final String uri = call.getString("uri");
        final String name = call.getString("name", "");
        final String json = call.getString("json", "");
        final int keep = call.getInt("keep", 5);
        backupThread.execute(() -> {
            try {
                if (!name.startsWith(Backups.PREFIX) || !name.endsWith(".json") || name.contains("/")) throw new Exception("Not a backup file name.");
                if ("folder".equals(target)) {
                    if (uri == null) throw new Exception("Pick the folder again in Settings → Backups.");
                    Backups.write(getContext(), Uri.parse(uri), name, json, keep);
                } else if ("dav".equals(target)) Dav.put(getContext(), name, json, keep);
                else Backups.writeDocuments(getContext(), name, json, keep);
                call.resolve();
            } catch (Exception e) {
                call.reject(e.getMessage() == null ? "Couldn't save the backup." : e.getMessage());
            }
        });
    }

    /** Any WebDAV server: the address of a folder (a "Plenty To Do" folder is made in it), a user name and a password. */
    @PluginMethod
    public void davSetup(PluginCall call) {
        final String url = call.getString("url", "");
        final String user = call.getString("user", "");
        final String pass = call.getString("pass", "");
        backupThread.execute(() -> {
            try {
                String folder = SyncDav.folderUrl(url, SyncDav.DEFAULT_FOLDER);
                Dav.setup(getContext(), folder, user, pass);
                JSObject r = new JSObject();
                r.put("folder", Dav.folder(getContext()));
                call.resolve(r);
            } catch (Exception e) {
                call.reject(e.getMessage() == null ? "Couldn't reach that folder." : e.getMessage());
            }
        });
    }

    private volatile boolean nextcloudCancelled;

    /**
     * Sign in with Nextcloud (Login Flow v2): opens Nextcloud's sign-in page in the browser, waits for
     * you to approve, and saves the app password it gives (never your own password).
     */
    @PluginMethod
    public void nextcloudSignin(PluginCall call) {
        final String server = call.getString("server", "");
        nextcloudCancelled = false;
        backupThread.execute(() -> {
            try {
                SyncDav.Login l = SyncDav.startLogin(server);
                Intent view = new Intent(Intent.ACTION_VIEW, Uri.parse(l.login.toString())).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                getContext().startActivity(view);
                SyncDav.Signin s = SyncDav.pollLogin(l, () -> nextcloudCancelled, 2000, 20 * 60_000);
                if (s == null) throw new Exception("Signing in was stopped.");
                Dav.setup(getContext(), SyncDav.nextcloudFolderUrl(s.server, s.loginName, SyncDav.DEFAULT_FOLDER), s.loginName, s.appPassword);
                JSObject r = new JSObject();
                r.put("folder", Dav.folder(getContext()));
                r.put("user", s.loginName);
                r.put("server", s.server);
                call.resolve(r);
            } catch (Exception e) {
                call.reject(e.getMessage() == null ? "Couldn't sign in to Nextcloud." : e.getMessage());
            }
        });
    }

    @PluginMethod
    public void nextcloudCancel(PluginCall call) {
        nextcloudCancelled = true;
        call.resolve();
    }

    @PluginMethod
    public void davForget(PluginCall call) {
        backupThread.execute(() -> {
            Dav.forget(getContext());
            call.resolve();
        });
    }

    @PluginMethod
    public void openSettings(PluginCall call) {
        String page = call.getString("page", "app");
        String pkg = getContext().getPackageName();
        Intent i;
        if ("alarms".equals(page) && Build.VERSION.SDK_INT >= 31) i = new Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.parse("package:" + pkg));
        else if ("battery".equals(page)) i = new Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS);
        else i = new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:" + pkg));
        i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        try {
            getContext().startActivity(i);
        } catch (Exception e) {
            // no such page on this phone
        }
        call.resolve();
    }

    // ---------- the Wi-Fi between phones (LanBridge; src/lib/lan.ts) ----------

    private synchronized LanBridge lan() {
        if (lanBridge == null) {
            lanBridge = new LanBridge(new LanBridge.Events() {
                @Override
                public void message(String key, String conn, String from, byte[] data) {
                    JSObject e = new JSObject();
                    e.put("key", key);
                    e.put("conn", conn);
                    e.put("from", from);
                    e.put("data", android.util.Base64.encodeToString(data, android.util.Base64.NO_WRAP));
                    notifyListeners("lanMessage", e);
                }

                @Override
                public void ended(String key, String conn) {
                    JSObject e = new JSObject();
                    e.put("key", key);
                    e.put("conn", conn);
                    notifyListeners("lanEnded", e);
                }
            });
        }
        return lanBridge;
    }

    @PluginMethod
    public void lanInfo(PluginCall call) {
        lanThread.execute(() -> {
            JSObject r = new JSObject();
            try {
                String ip = Lan.localIp(getContext());
                if (ip != null) r.put("ip", ip);
            } catch (Exception ignored) {
                // no address
            }
            call.resolve(r);
        });
    }

    @PluginMethod
    public void lanDial(PluginCall call) {
        final String host = call.getString("host", "");
        final int port = call.getInt("port", 0);
        final int timeout = call.getInt("timeoutMs", 3000);
        lanThread.execute(() -> {
            try {
                if (Lan.localIp(getContext()) == null) throw new java.io.IOException("This phone isn't on Wi-Fi.");
                JSObject r = new JSObject();
                r.put("id", lan().dial(host, port, timeout));
                call.resolve(r);
            } catch (Exception e) {
                call.reject(e.getMessage() == null ? "Couldn't connect." : e.getMessage());
            }
        });
    }

    @PluginMethod
    public void lanAsk(PluginCall call) {
        final String id = call.getString("id", "");
        final String data = call.getString("data", "");
        final int timeout = call.getInt("timeoutMs", 60000);
        lanThread.execute(() -> {
            try {
                byte[] answer = lan().ask(id, android.util.Base64.decode(data, android.util.Base64.DEFAULT), timeout);
                JSObject r = new JSObject();
                r.put("data", android.util.Base64.encodeToString(answer, android.util.Base64.NO_WRAP));
                call.resolve(r);
            } catch (Exception e) {
                call.reject(e.getMessage() == null ? "The other phone didn't answer." : e.getMessage());
            }
        });
    }

    @PluginMethod
    public void lanClose(PluginCall call) {
        lan().close(call.getString("id", ""));
        call.resolve();
    }

    @PluginMethod
    public void lanListen(PluginCall call) {
        final String key = call.getString("key", "ptd");
        final int port = call.getInt("port", 0);
        lanThread.execute(() -> {
            try {
                if (Lan.localIp(getContext()) == null) throw new java.io.IOException("This phone isn't on Wi-Fi.");
                JSObject r = new JSObject();
                r.put("port", lan().listen(key, null, port));
                call.resolve(r);
            } catch (Exception e) {
                call.reject(e.getMessage() == null ? "Couldn't start listening on this Wi-Fi." : e.getMessage());
            }
        });
    }

    @PluginMethod
    public void lanReply(PluginCall call) {
        String data = call.getString("data");
        lan().reply(call.getString("conn", ""), data == null ? null : android.util.Base64.decode(data, android.util.Base64.DEFAULT));
        call.resolve();
    }

    @PluginMethod
    public void lanStop(PluginCall call) {
        final String key = call.getString("key", "ptd");
        lanThread.execute(() -> {
            lan().stop(key);
            call.resolve();
        });
    }
}
