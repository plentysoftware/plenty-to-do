package family.plenty.todo;

import android.content.Intent;
import android.os.Bundle;
import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {
    /** Where a tapped notification wants the app to go ("list:<id>" or "page:<page>"). */
    static final String EXTRA_OPEN = "family.plenty.todo.OPEN";
    /** Kept until the app asks for it (PlentyNative.takeOpen). */
    static volatile String pendingOpen;

    @Override
    public void onCreate(Bundle savedInstanceState) {
        // The app's own Android code must be registered before the web app starts.
        registerPlugin(PlentyNativePlugin.class);
        super.onCreate(savedInstanceState);
        take(getIntent());
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        take(intent);
    }

    private static void take(Intent i) {
        if (i == null) return;
        String where = i.getStringExtra(EXTRA_OPEN);
        if (where != null) {
            pendingOpen = where;
            i.removeExtra(EXTRA_OPEN);
        }
    }

    @Override
    public void onResume() {
        super.onResume();
        Foreground.open = true;
        HaCheckWorker.seen(this);
    }

    /** You've left the app (Home or the app switcher, not a picker the app opened): a new icon can go on now. */
    @Override
    public void onUserLeaveHint() {
        super.onUserLeaveHint();
        AppIcons.applyQueued(this);
    }

    @Override
    public void onPause() {
        Foreground.open = false;
        super.onPause();
    }
}
