package family.plenty.todo;

import android.content.Context;
import android.content.SharedPreferences;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.InetAddress;
import java.net.URI;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.regex.Pattern;

/**
 * Home Assistant's API, for the app (PlentyNativePlugin.haRequest) and the background check
 * (HaCheckWorker).
 *
 * - The long-lived access token is kept here, sealed with a key of its own in Android's key store,
 *   in the app's private preferences (left out of Android's cloud backup and phone transfer). It's
 *   never in the app's data file, so never in a backup or sent to another phone, and it's never
 *   handed back to the web side: this class adds it to each request itself. It's only ever sent to
 *   the addresses saved with it.
 * - Plain http only to an address at home (192.168.x.x, 10.x.x.x, homeassistant.local and the like)
 *   or on Tailscale (100.64.0.0/10); https, with the certificate checked, everywhere else.
 * - Only Home Assistant's API (/api/...), GET and POST, with a timeout and a size limit.
 * - The home address is tried first, then the away one.
 */
final class HomeAssistant {
    private HomeAssistant() {}

    static final String PREFS = "ptd-ha";
    private static final Keys KEYS = new Keys("ptd-ha");
    private static final Pattern PATH = Pattern.compile("/api/[A-Za-z0-9_./-]{0,200}(\\?return_response)?");
    private static final Pattern TOKEN_CHARS = Pattern.compile("[A-Za-z0-9._~+/=-]{20,4000}");
    private static final int MAX = 8 * 1024 * 1024;

    static final class Answer {
        final int status;
        final String body;
        final String via;

        Answer(int status, String body, String via) {
            this.status = status;
            this.body = body;
            this.via = via;
        }
    }

    static final class Problem extends Exception {
        Problem(String m) {
            super(m);
        }
    }

    private static SharedPreferences prefs(Context c) {
        return c.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
    }

    static String checkToken(String typed) throws Problem {
        String t = typed == null ? "" : typed.trim();
        if (t.regionMatches(true, 0, "Bearer ", 0, 7)) t = t.substring(7).trim();
        if (!TOKEN_CHARS.matcher(t).matches()) throw new Problem("That doesn't look like a long-lived access token. Copy the whole token from Home Assistant and paste it in again.");
        return t;
    }

    /** "http://192.168.1.20:8123" from what was typed (scheme, host and port only), or a Problem in words. */
    static String base(String typed) throws Problem {
        String t = typed == null ? "" : typed.trim();
        if (t.isEmpty()) return "";
        if (!t.matches("(?i)^[a-z][a-z0-9+.-]*://.*")) t = "http://" + t;
        try {
            URI u = new URI(t);
            String scheme = u.getScheme() == null ? "" : u.getScheme().toLowerCase();
            if (!scheme.equals("http") && !scheme.equals("https")) throw new Problem("The address must start with http:// or https://.");
            if (u.getHost() == null || u.getHost().isEmpty()) throw new Problem("That address has no computer name in it.");
            if (u.getRawUserInfo() != null) throw new Problem("Leave any user name out of the address.");
            return scheme + "://" + u.getRawAuthority();
        } catch (java.net.URISyntaxException e) {
            throw new Problem("That address doesn't look right.");
        }
    }

    /** Saves the addresses, and the token when one is given (a new address keeps the saved token). */
    static void setup(Context c, String home, String away, String token) throws Exception {
        SharedPreferences.Editor e = prefs(c).edit().putString("home", base(home)).putString("away", base(away));
        if (token != null && !token.trim().isEmpty()) e.putString("token", KEYS.seal(checkToken(token)));
        if (!e.commit()) throw new Problem("Couldn't save on this phone. Try again.");
    }

    static boolean hasToken(Context c) {
        return prefs(c).getString("token", null) != null;
    }

    static void forget(Context c) {
        prefs(c).edit().clear().commit();
        KEYS.forget();
    }

    private static String token(Context c) throws Exception {
        String sealed = prefs(c).getString("token", null);
        if (sealed == null) throw new Problem("No token is saved on this phone. Paste one in on Settings → Home Assistant.");
        return KEYS.open(sealed);
    }

    /** Plain http only to a home or Tailscale address. */
    private static void allowed(URL u) throws Problem {
        if ("https".equals(u.getProtocol())) return;
        String host = u.getHost().toLowerCase();
        if (host.endsWith(".local") || host.endsWith(".lan") || host.endsWith(".home") || host.endsWith(".internal") || host.endsWith(".home.arpa") || !host.contains(".")) return;
        try {
            for (InetAddress a : InetAddress.getAllByName(host)) if (!(Lan.local(a) || Lan.tailscale(a))) throw new Problem("Use https:// for an address away from home.");
        } catch (java.net.UnknownHostException e) {
            throw new Problem("Couldn't find " + host + ". Check the address.");
        }
    }

    /** One request: home first, then away. Throws a Problem in words when neither answers. */
    static Answer request(Context c, String method, String path, String body) throws Exception {
        if (!("GET".equals(method) || "POST".equals(method))) throw new Problem("Only GET and POST.");
        if (path == null || !PATH.matcher(path).matches()) throw new Problem("Not one of Home Assistant's API addresses.");
        String tok = token(c);
        String home = prefs(c).getString("home", "");
        String away = prefs(c).getString("away", "");
        Exception last = null;
        String[][] tries = { { "home", home }, { "away", away } };
        for (String[] t : tries) {
            if (t[1] == null || t[1].isEmpty()) continue;
            try {
                return one(t[1] + path, method, body, tok, t[0], "home".equals(t[0]) && away != null && !away.isEmpty() ? 4000 : 10000);
            } catch (IOException e) {
                last = e;
            } catch (Problem p) {
                last = p;
            }
        }
        if (last instanceof Problem) throw last;
        if (home.isEmpty() && away.isEmpty()) throw new Problem("Type Home Assistant's address first.");
        throw new Problem("Couldn't reach Home Assistant" + (away.isEmpty() ? ". Check the address, and that this phone is on your home Wi-Fi (or add an away address)." : " at home or away. Check the addresses."));
    }

    private static Answer one(String address, String method, String body, String tok, String via, int connectMs) throws Exception {
        URL u = new URL(address);
        allowed(u);
        HttpURLConnection h = (HttpURLConnection) u.openConnection();
        try {
            h.setInstanceFollowRedirects(false);
            h.setConnectTimeout(connectMs);
            h.setReadTimeout(25000);
            h.setRequestMethod(method);
            h.setRequestProperty("Authorization", "Bearer " + tok);
            h.setRequestProperty("Accept", "application/json");
            if (body != null) {
                byte[] b = body.getBytes(StandardCharsets.UTF_8);
                h.setDoOutput(true);
                h.setRequestProperty("Content-Type", "application/json");
                h.setFixedLengthStreamingMode(b.length);
                try (OutputStream o = h.getOutputStream()) {
                    o.write(b);
                }
            }
            int status = h.getResponseCode();
            InputStream in = status >= 400 ? h.getErrorStream() : h.getInputStream();
            String text = "";
            if (in != null) {
                try (InputStream r = in) {
                    ByteArrayOutputStream out = new ByteArrayOutputStream();
                    byte[] buf = new byte[16384];
                    int n;
                    while ((n = r.read(buf)) > 0) {
                        if (out.size() + n > MAX) throw new Problem("Home Assistant's answer was too big.");
                        out.write(buf, 0, n);
                    }
                    text = out.toString("UTF-8");
                }
            }
            return new Answer(status, text, via);
        } finally {
            h.disconnect();
        }
    }
}
