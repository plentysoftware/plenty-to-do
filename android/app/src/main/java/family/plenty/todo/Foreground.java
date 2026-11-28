package family.plenty.todo;

/** Whether the app is on screen: the background check leaves Home Assistant to the app while it is. */
final class Foreground {
    private Foreground() {}

    static volatile boolean open;
}
