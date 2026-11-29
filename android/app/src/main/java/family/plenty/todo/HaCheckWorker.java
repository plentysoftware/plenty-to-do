package family.plenty.todo;

import android.Manifest;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.os.Build;
import androidx.annotation.NonNull;
import androidx.core.app.NotificationCompat;
import androidx.core.app.NotificationManagerCompat;
import androidx.work.Constraints;
import androidx.work.ExistingPeriodicWorkPolicy;
import androidx.work.NetworkType;
import androidx.work.PeriodicWorkRequest;
import androidx.work.WorkManager;
import androidx.work.Worker;
import androidx.work.WorkerParameters;
import android.service.notification.StatusBarNotification;
import java.util.ArrayList;
import java.util.Iterator;
import java.util.List;
import java.util.concurrent.TimeUnit;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * While the app is closed, about every 15 minutes (Android's own scheduler, no Google services):
 * looks at the Home Assistant lists the app follows and tells you what someone else changed, in one
 * notification per list that updates quietly ("2 new, 1 ticked on Shopping list"), and when a new
 * list turns up there. It never changes the lists itself: the app brings the changes in the next
 * time it opens, so there's only ever one writer of the app's data. Tapping opens that list.
 *
 * What to look at comes from the app (bgConfig): the lists, each item as the phone has it, and
 * every list Home Assistant had. Changes are measured from there, or from what this check saw last,
 * whichever is newer, so nothing is told twice and nothing you did on this phone is told at all.
 */
public final class HaCheckWorker extends Worker {
    static final String PREFS = "ptd-bg";
    static final String WORK = "ha-check";
    /** Kept from 0.3.0 so Android's own settings for it carry on. */
    static final String CHANNEL = "others";
    static final String CHANNEL_LISTS = "new-lists";
    static final String TAG_CHANGES = "changes";
    static final String TAG_LISTS = "lists";

    public HaCheckWorker(@NonNull Context c, @NonNull WorkerParameters p) {
        super(c, p);
    }

    /** Starts or stops the background check to match the app's settings. */
    static void schedule(Context c, boolean on) {
        WorkManager wm = WorkManager.getInstance(c);
        if (!on) {
            wm.cancelUniqueWork(WORK);
            return;
        }
        PeriodicWorkRequest r = new PeriodicWorkRequest.Builder(HaCheckWorker.class, 15, TimeUnit.MINUTES)
            .setConstraints(new Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
            .build();
        wm.enqueueUniquePeriodicWork(WORK, ExistingPeriodicWorkPolicy.KEEP, r);
    }

    /** How an item is compared (the app's bgPrint does the same). */
    static String print(JSONObject it, boolean dueOk, boolean notesOk) {
        String due = dueOk ? it.optString("due", "") : "";
        if (due.length() > 10) due = due.substring(0, 10);
        String notes = notesOk && !it.isNull("description") ? it.optString("description", "") : "";
        return it.optString("status") + "\u0001" + tidy(it.optString("summary")) + "\u0001" + due + "\u0001" + tidy(notes);
    }

    private static String tidy(String s) {
        return s == null ? "" : s.replaceAll("\\s+", " ").trim();
    }

    @NonNull
    @Override
    public Result doWork() {
        Context c = getApplicationContext();
        if (Foreground.open) return Result.success();
        SharedPreferences p = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        try {
            JSONObject cfg = new JSONObject(p.getString("config", "{}"));
            boolean changes = cfg.optBoolean("changes", cfg.optBoolean("notify"));
            boolean newLists = cfg.optBoolean("newLists");
            if (!cfg.optBoolean("enabled") || (!changes && !newLists) || !HomeAssistant.hasToken(c)) return Result.success();
            long at = cfg.optLong("at");
            JSONObject last = new JSONObject(p.getString("last", "{}"));
            JSONObject pending = new JSONObject(p.getString("pending", "{}"));
            JSONArray lists = cfg.optJSONArray("lists");
            if (lists == null) lists = new JSONArray();

            for (int i = 0; i < lists.length(); i++) {
                JSONObject l = lists.getJSONObject(i);
                String entity = l.optString("entityId");
                if (!entity.matches("todo\\.[a-z0-9_]+")) continue;
                boolean dueOk = l.optBoolean("dueOk"), notesOk = l.optBoolean("notesOk");
                HomeAssistant.Answer a = HomeAssistant.request(c, "POST", "/api/services/todo/get_items?return_response", new JSONObject().put("entity_id", entity).toString());
                if (a.status != 200) continue;
                JSONArray items = new JSONObject(a.body).getJSONObject("service_response").getJSONObject(entity).getJSONArray("items");

                // Measured from the app's last sync, or from what this check saw since, whichever is newer.
                JSONObject mine = last.optJSONObject(entity);
                boolean ownLast = mine != null && mine.optLong("at") == at;
                JSONObject base = ownLast ? mine.optJSONObject("items") : l.optJSONObject("items");
                // Nothing to measure from yet (just updated from 0.3.0, before the app's opened):
                // take note of how the list is now and say nothing.
                boolean quiet = base == null;
                if (base == null) base = new JSONObject();
                JSONObject now = new JSONObject();
                JSONObject pend = pending.optJSONObject(entity);
                if (pend == null) pend = new JSONObject().put("added", new JSONArray());
                boolean any = false;
                for (int j = 0; j < items.length(); j++) {
                    JSONObject it = items.getJSONObject(j);
                    String uid = it.optString("uid");
                    if (uid.isEmpty()) continue;
                    String fp = print(it, dueOk, notesOk);
                    now.put(uid, fp);
                    if (!base.has(uid)) {
                        if ("completed".equals(it.optString("status"))) continue;
                        pend.getJSONArray("added").put(it.optString("summary"));
                        any = true;
                    } else if (!fp.equals(base.optString(uid))) {
                        boolean wasDone = base.optString(uid).startsWith("completed");
                        boolean isDone = "completed".equals(it.optString("status"));
                        String k = !wasDone && isDone ? "ticked" : "changed";
                        pend.put(k, pend.optInt(k) + 1);
                        any = true;
                    }
                }
                for (Iterator<String> u = base.keys(); u.hasNext(); ) {
                    if (!now.has(u.next())) {
                        pend.put("removed", pend.optInt("removed") + 1);
                        any = true;
                    }
                }
                last.put(entity, new JSONObject().put("at", at).put("items", now));
                if (any && !quiet) {
                    pending.put(entity, pend);
                    if (changes) tellChanges(c, entity, l.optString("id"), l.optString("name", "a list"), pend);
                }
            }

            if (newLists) checkNewLists(c, p, cfg);
            p.edit().putString("last", last.toString()).putString("pending", pending.toString()).apply();
        } catch (Exception e) {
            // Home Assistant not reachable (away, asleep): next time.
        }
        return Result.success();
    }

    /** A todo.* list in Home Assistant this phone has never seen. The first look just takes note. */
    private static void checkNewLists(Context c, SharedPreferences p, JSONObject cfg) throws Exception {
        HomeAssistant.Answer a = HomeAssistant.request(c, "GET", "/api/states", null);
        if (a.status != 200) return;
        JSONArray states = new JSONArray(a.body);
        boolean first = !p.contains("knownLists");
        JSONObject known = new JSONObject(p.getString("knownLists", "{}"));
        JSONArray from = cfg.optJSONArray("entities");
        if (from != null) for (int i = 0; i < from.length(); i++) known.put(from.getString(i), true);
        JSONArray lists = cfg.optJSONArray("lists");
        if (lists != null) for (int i = 0; i < lists.length(); i++) known.put(lists.getJSONObject(i).optString("entityId"), true);
        for (int i = 0; i < states.length(); i++) {
            JSONObject s = states.getJSONObject(i);
            String entity = s.optString("entity_id");
            if (!entity.startsWith("todo.") || known.has(entity)) continue;
            known.put(entity, true);
            if (first) continue;
            JSONObject attrs = s.optJSONObject("attributes");
            String name = attrs != null && !attrs.optString("friendly_name").isEmpty() ? attrs.optString("friendly_name") : entity.substring(5);
            tellNewList(c, entity, name, cfg.optBoolean("syncAll"));
        }
        p.edit().putString("knownLists", known.toString()).apply();
    }

    static void channel(Context c) {
        if (Build.VERSION.SDK_INT < 26) return;
        NotificationManager nm = c.getSystemService(NotificationManager.class);
        if (nm == null) return;
        // Creating a channel that's there already only updates its name and description.
        NotificationChannel ch = new NotificationChannel(CHANNEL, "Someone changed a list", NotificationManager.IMPORTANCE_DEFAULT);
        ch.setDescription("One notification for each list, when someone changes it in Home Assistant while the app is closed");
        nm.createNotificationChannel(ch);
        NotificationChannel nl = new NotificationChannel(CHANNEL_LISTS, "New lists", NotificationManager.IMPORTANCE_DEFAULT);
        nl.setDescription("When a new list turns up in Home Assistant");
        nm.createNotificationChannel(nl);
    }

    /** Opens the app at a list ("list:<id>") or a settings page ("page:<page>"). */
    private static PendingIntent opener(Context c, String where) {
        Intent open = new Intent(c, MainActivity.class)
            .setFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_SINGLE_TOP)
            .putExtra(MainActivity.EXTRA_OPEN, where);
        return PendingIntent.getActivity(c, where.hashCode(), open, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
    }

    private static boolean allowed(Context c) {
        return Build.VERSION.SDK_INT < 33 || c.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED;
    }

    /** "2 new, 1 ticked on Shopping list": the same notification each time, buzzing only the first. */
    private static void tellChanges(Context c, String entity, String listId, String name, JSONObject pend) throws Exception {
        if (!allowed(c)) return;
        channel(c);
        JSONArray added = pend.getJSONArray("added");
        List<String> parts = new ArrayList<>();
        if (added.length() > 0) parts.add(added.length() + " new");
        if (pend.optInt("ticked") > 0) parts.add(pend.optInt("ticked") + " ticked");
        if (pend.optInt("changed") > 0) parts.add(pend.optInt("changed") + " changed");
        if (pend.optInt("removed") > 0) parts.add(pend.optInt("removed") + " taken off");
        String title = String.join(", ", parts) + " on " + name;
        StringBuilder text = new StringBuilder();
        for (int i = 0; i < added.length() && i < 6; i++) text.append(i == 0 ? "" : ", ").append(added.getString(i));
        if (added.length() > 6) text.append("…");
        if (text.length() == 0) text.append("Tap to see ").append(name);
        NotificationCompat.Builder b = new NotificationCompat.Builder(c, CHANNEL)
            .setSmallIcon(R.drawable.ic_stat_todo)
            .setContentTitle(title)
            .setContentText(text.toString())
            .setStyle(new NotificationCompat.BigTextStyle().bigText(text.toString()))
            .setContentIntent(opener(c, "list:" + (listId.isEmpty() ? "ha:" + entity : listId)))
            .setOnlyAlertOnce(true)
            .setAutoCancel(true);
        try {
            NotificationManagerCompat.from(c).notify(TAG_CHANGES, entity.hashCode(), b.build());
        } catch (SecurityException ignored) {
            // notifications turned off
        }
    }

    private static void tellNewList(Context c, String entity, String name, boolean syncAll) {
        if (!allowed(c)) return;
        channel(c);
        String text = syncAll ? "Open Plenty To Do to have it here." : "Tap to pick it in Settings → Home Assistant.";
        NotificationCompat.Builder b = new NotificationCompat.Builder(c, CHANNEL_LISTS)
            .setSmallIcon(R.drawable.ic_stat_todo)
            .setContentTitle("New list: " + name)
            .setContentText(text)
            .setContentIntent(opener(c, syncAll ? "list:ha:" + entity : "page:ha"))
            .setAutoCancel(true);
        try {
            NotificationManagerCompat.from(c).notify(TAG_LISTS, entity.hashCode(), b.build());
        } catch (SecurityException ignored) {
            // notifications turned off
        }
    }

    /** The app's on screen: what the "changed" notifications said has been seen, so they go. */
    static void seen(Context c) {
        c.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().remove("pending").apply();
        NotificationManager nm = c.getSystemService(NotificationManager.class);
        if (nm == null) return;
        for (StatusBarNotification n : nm.getActiveNotifications()) {
            if (TAG_CHANGES.equals(n.getTag()) || TAG_LISTS.equals(n.getTag())) nm.cancel(n.getTag(), n.getId());
        }
        // 0.3.0's notifications had no tag.
        for (StatusBarNotification n : nm.getActiveNotifications()) {
            if (n.getTag() == null && n.getNotification().getChannelId() != null && CHANNEL.equals(n.getNotification().getChannelId())) nm.cancel(n.getId());
        }
    }
}
