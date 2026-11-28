package family.plenty.todo;

import android.content.Context;
import android.net.ConnectivityManager;
import android.net.LinkAddress;
import android.net.LinkProperties;
import android.net.Network;
import android.net.NetworkCapabilities;
import java.net.Inet4Address;
import java.net.InetAddress;

/** Which network the phone is on, for sharing with other phones on the same Wi-Fi. */
final class Lan {
    private Lan() {}

    /** Is this address on a local network (home Wi-Fi), not the internet or a mobile network? */
    static boolean local(InetAddress a) {
        if (a == null) return false;
        if (a.isLoopbackAddress() || a.isSiteLocalAddress() || a.isLinkLocalAddress()) return true;
        byte[] b = a.getAddress();
        // IPv6 unique local addresses (fc00::/7), which home routers hand out too.
        return b.length == 16 && (b[0] & 0xfe) == 0xfc;
    }

    /** Tailscale's addresses (100.64.0.0/10): a private network of your own devices. */
    static boolean tailscale(InetAddress a) {
        byte[] b = a == null ? null : a.getAddress();
        return b != null && b.length == 4 && (b[0] & 0xff) == 100 && (b[1] & 0xc0) == 64;
    }

    /** This phone's address on Wi-Fi or Ethernet, or null when it isn't on one. */
    static String localIp(Context c) {
        ConnectivityManager cm = (ConnectivityManager) c.getSystemService(Context.CONNECTIVITY_SERVICE);
        if (cm == null) return null;
        Network n = cm.getActiveNetwork();
        if (n == null) return null;
        NetworkCapabilities caps = cm.getNetworkCapabilities(n);
        if (caps == null || !(caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) || caps.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET))) return null;
        LinkProperties lp = cm.getLinkProperties(n);
        if (lp == null) return null;
        for (LinkAddress la : lp.getLinkAddresses()) {
            InetAddress a = la.getAddress();
            if (a instanceof Inet4Address && local(a) && !a.isLoopbackAddress()) return a.getHostAddress();
        }
        return null;
    }
}
