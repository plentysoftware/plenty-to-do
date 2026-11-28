package family.plenty.todo;

import android.content.ComponentName;
import android.content.Context;
import android.content.pm.PackageManager;

/**
 * The app icon follows Settings → Look and colours. Android can't recolour an installed icon, so
 * each note colour × bar colour is its own launcher entry (an activity-alias in the manifest, all
 * opening MainActivity), and exactly one is switched on at a time. Made by tools/make-icons.mjs.
 */
final class AppIcons {
    private AppIcons() {}

    private static final String PREFS = "ptd-icon";

    /**
     * 0.2.0: Android closes an app whose launcher icon is switched while it's on screen, so the app
     * only queues the new icon; it's switched when you leave the app (applyQueued).
     */
    static boolean queue(Context context, String id) {
        String[] p = id == null ? new String[0] : id.split("_");
        if (p.length != 2 || !known(NOTES, p[0]) || !known(BARS, p[1])) return false;
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putString("next", id).apply();
        return true;
    }

    /** Switches to the queued icon, if there is one (you've just left the app). */
    static void applyQueued(Context context) {
        android.content.SharedPreferences prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        String id = prefs.getString("next", null);
        if (id == null) return;
        prefs.edit().remove("next").commit();
        try {
            set(context, id);
        } catch (Exception ignored) {
            // the launcher didn't take it: the old icon stays
        }
    }

    static final String[] NOTES = { "yellow", "orange", "coral", "pink", "green", "teal", "blue", "lavender" };
    static final String[] BARS = { "charcoal", "navy", "plum", "forest" };

    static String alias(String note, String bar) {
        return "family.plenty.todo.Icon_" + note + "_" + bar;
    }

    private static boolean known(String[] set, String id) {
        for (String s : set) if (s.equals(id)) return true;
        return false;
    }

    /** Switches the launcher icon to "yellow_charcoal" and so on. False if it isn't one of ours. */
    static boolean set(Context context, String id) {
        String[] p = id == null ? new String[0] : id.split("_");
        if (p.length != 2 || !known(NOTES, p[0]) || !known(BARS, p[1])) return false;
        PackageManager pm = context.getPackageManager();
        ComponentName want = new ComponentName(context, alias(p[0], p[1]));
        int state = pm.getComponentEnabledSetting(want);
        boolean isDefault = "yellow".equals(p[0]) && "charcoal".equals(p[1]);
        boolean on = state == PackageManager.COMPONENT_ENABLED_STATE_ENABLED || (isDefault && state == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT);
        if (on) {
            boolean othersOff = true;
            for (String n : NOTES)
                for (String b : BARS) {
                    if (n.equals(p[0]) && b.equals(p[1])) continue;
                    if (pm.getComponentEnabledSetting(new ComponentName(context, alias(n, b))) == PackageManager.COMPONENT_ENABLED_STATE_ENABLED) othersOff = false;
                }
            if (othersOff) return true;
        }
        // The new one on first, so there's never a moment with no icon at all.
        pm.setComponentEnabledSetting(want, PackageManager.COMPONENT_ENABLED_STATE_ENABLED, PackageManager.DONT_KILL_APP);
        for (String n : NOTES)
            for (String b : BARS) {
                if (n.equals(p[0]) && b.equals(p[1])) continue;
                pm.setComponentEnabledSetting(new ComponentName(context, alias(n, b)), PackageManager.COMPONENT_ENABLED_STATE_DISABLED, PackageManager.DONT_KILL_APP);
            }
        return true;
    }
}
