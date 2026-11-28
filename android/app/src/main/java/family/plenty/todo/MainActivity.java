package family.plenty.todo;

import android.os.Bundle;
import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {
    @Override
    public void onCreate(Bundle savedInstanceState) {
        // The app's own Android code must be registered before the web app starts.
        registerPlugin(PlentyNativePlugin.class);
        super.onCreate(savedInstanceState);
    }

    @Override
    public void onResume() {
        super.onResume();
        Foreground.open = true;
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
