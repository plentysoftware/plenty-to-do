package family.plenty.todo;

import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.provider.Settings;
import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;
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
            HaCheckWorker.schedule(getContext(), cfg.optBoolean("enabled") && cfg.optBoolean("notify"));
            call.resolve();
        } catch (Exception e) {
            call.reject("Bad settings for the background check.");
        }
    }

    // ---------- the icon and settings pages ----------

    @PluginMethod
    public void setIcon(PluginCall call) {
        String id = call.getString("id", "");
        JSObject r = new JSObject();
        try {
            r.put("ok", AppIcons.set(getContext(), id));
        } catch (Exception e) {
            r.put("ok", false);
        }
        call.resolve(r);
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
