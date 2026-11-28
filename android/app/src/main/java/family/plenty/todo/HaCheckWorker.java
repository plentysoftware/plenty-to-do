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
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.TimeUnit;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * While the app is closed, about every 15 minutes (Android's own scheduler, no Google services):
 * looks at the Home Assistant lists the app follows for items it hasn't seen, and says so in a
 * notification ("New on House: Mow the lawn"). It never changes the lists itself: the app brings
 * the new items in the next time it opens, so there's only ever one writer of the app's data.
 *
 * What to look at comes from the app (bgConfig): the lists, and the items it already knows about.
 */
public final class HaCheckWorker extends Worker {
    static final String PREFS = "ptd-bg";
    static final String WORK = "ha-check";
    static final String CHANNEL = "others";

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

    @NonNull
    @Override
    public Result doWork() {
        Context c = getApplicationContext();
        if (Foreground.open) return Result.success();
        SharedPreferences p = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        try {
            JSONObject cfg = new JSONObject(p.getString("config", "{}"));
            if (!cfg.optBoolean("enabled") || !cfg.optBoolean("notify") || !HomeAssistant.hasToken(c)) return Result.success();
            JSONObject told = new JSONObject(p.getString("told", "{}"));
            JSONArray lists = cfg.optJSONArray("lists");
            if (lists == null) return Result.success();
            for (int i = 0; i < lists.length(); i++) {
                JSONObject l = lists.getJSONObject(i);
                String entity = l.optString("entityId");
                if (!entity.matches("todo\\.[a-z0-9_]+")) continue;
                Set<String> seen = new HashSet<>();
                JSONArray s = l.optJSONArray("seen");
                if (s != null) for (int j = 0; j < s.length(); j++) seen.add(s.getString(j));
                JSONArray t = told.optJSONArray(entity);
                if (t != null) for (int j = 0; j < t.length(); j++) seen.add(t.getString(j));
                HomeAssistant.Answer a = HomeAssistant.request(c, "POST", "/api/services/todo/get_items?return_response", new JSONObject().put("entity_id", entity).toString());
                if (a.status != 200) continue;
                JSONArray items = new JSONObject(a.body).getJSONObject("service_response").getJSONObject(entity).getJSONArray("items");
                List<String> fresh = new ArrayList<>();
                JSONArray nowTold = new JSONArray();
                for (int j = 0; j < items.length(); j++) {
                    JSONObject it = items.getJSONObject(j);
                    String uid = it.optString("uid");
                    if (uid.isEmpty()) continue;
                    // Remember every item that's there now, so nothing is told twice.
                    nowTold.put(uid);
                    if (!seen.contains(uid) && !"completed".equals(it.optString("status"))) fresh.add(it.optString("summary"));
                }
                told.put(entity, nowTold);
                if (!fresh.isEmpty()) tell(c, entity, l.optString("name", "a list"), fresh);
            }
            p.edit().putString("told", told.toString()).apply();
        } catch (Exception e) {
            // Home Assistant not reachable (away, asleep): next time.
        }
        return Result.success();
    }

    static void channel(Context c) {
        if (Build.VERSION.SDK_INT < 26) return;
        NotificationManager nm = c.getSystemService(NotificationManager.class);
        if (nm == null || nm.getNotificationChannel(CHANNEL) != null) return;
        NotificationChannel ch = new NotificationChannel(CHANNEL, "Added by someone else", NotificationManager.IMPORTANCE_DEFAULT);
        ch.setDescription("When something new turns up on a list from Home Assistant");
        nm.createNotificationChannel(ch);
    }

    private static void tell(Context c, String entity, String name, List<String> fresh) {
        if (Build.VERSION.SDK_INT >= 33 && c.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) return;
        channel(c);
        Intent open = new Intent(c, MainActivity.class).setFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        PendingIntent pi = PendingIntent.getActivity(c, entity.hashCode(), open, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        String title = fresh.size() == 1 ? "New on " + name : fresh.size() + " new on " + name;
        StringBuilder text = new StringBuilder();
        for (int i = 0; i < fresh.size() && i < 6; i++) text.append(i == 0 ? "" : ", ").append(fresh.get(i));
        if (fresh.size() > 6) text.append("…");
        NotificationCompat.Builder b = new NotificationCompat.Builder(c, CHANNEL)
            .setSmallIcon(R.drawable.ic_stat_todo)
            .setContentTitle(title)
            .setContentText(text.toString())
            .setStyle(new NotificationCompat.BigTextStyle().bigText(text.toString()))
            .setContentIntent(pi)
            .setAutoCancel(true);
        try {
            NotificationManagerCompat.from(c).notify(("others:" + entity).hashCode(), b.build());
        } catch (SecurityException ignored) {
            // notifications turned off
        }
    }
}
