package family.plenty.todo;

import android.content.Context;
import android.content.SharedPreferences;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/**
 * Backups to Nextcloud or another WebDAV server (SyncDav speaks to it). The password, or the app
 * password Nextcloud's sign-in gave the app, is sealed in Android's key store like the Home
 * Assistant token, and only ever sent to the folder it was saved with.
 */
final class Dav {
    private Dav() {}

    private static final String PREFS = "ptd-dav";
    private static final Keys KEYS = new Keys("ptd-dav");

    private static SharedPreferences prefs(Context c) {
        return c.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
    }

    /** Saves where backups go and how to sign in, after checking the folder works (it's made if needed). */
    static void setup(Context c, String folderUrl, String user, String pass) throws Exception {
        SyncDav.DavFolder f = new SyncDav.DavFolder(folderUrl, user, pass);
        f.ensure();
        if (!prefs(c).edit().putString("folder", f.base.toString()).putString("user", user == null ? "" : user).putString("pass", KEYS.seal(pass == null ? "" : pass)).commit())
            throw new SyncDav.Problem("Couldn't save on this phone. Try again.");
    }

    static String folder(Context c) {
        return prefs(c).getString("folder", "");
    }

    static void forget(Context c) {
        SharedPreferences p = prefs(c);
        String folder = p.getString("folder", "");
        String user = p.getString("user", "");
        String sealed = p.getString("pass", null);
        // An app password Nextcloud made for the app: let Nextcloud delete it too (best effort).
        if (sealed != null && folder.contains("/remote.php/dav/files/")) {
            try {
                SyncDav.revokeNextcloud(folder, user, KEYS.open(sealed));
            } catch (Exception ignored) {
                // gone already
            }
        }
        p.edit().clear().commit();
        KEYS.forget();
    }

    private static SyncDav.DavFolder open(Context c) throws Exception {
        String folder = folder(c);
        String sealed = prefs(c).getString("pass", null);
        if (folder.isEmpty() || sealed == null) throw new SyncDav.Problem("Set up Nextcloud or WebDAV in Settings → Backups first.");
        return new SyncDav.DavFolder(folder, prefs(c).getString("user", ""), KEYS.open(sealed));
    }

    /** Saves one backup there and removes the oldest of the app's own, keeping `keep`. */
    static void put(Context c, String name, String json, int keep) throws Exception {
        SyncDav.DavFolder f = open(c);
        try {
            f.write(name, json.getBytes(StandardCharsets.UTF_8));
        } catch (SyncDav.Problem p) {
            // The folder went (deleted on the computer, say): made again, then once more.
            f.ensure();
            f.write(name, json.getBytes(StandardCharsets.UTF_8));
        }
        List<String> mine = new ArrayList<>();
        for (String n : f.names()) if (n.startsWith(Backups.PREFIX) && n.endsWith(".json")) mine.add(n);
        Collections.sort(mine, Collections.reverseOrder());
        for (int i = Math.max(1, keep); i < mine.size(); i++) {
            try {
                f.delete(mine.get(i));
            } catch (Exception ignored) {
                // next time
            }
        }
    }
}
