package family.plenty.todo;

import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.Base64;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/**
 * Seals small secrets (the Home Assistant token) with an AES-256-GCM key that lives in Android's
 * key store and never leaves the phone (on most phones, in its secure hardware). A copy of the
 * app's files alone opens nothing. Adapted from Restock's SyncKeystore.
 */
final class Keys {
    private static final String PREFIX = "ks1:";
    private static final int IV = 12;
    private final String alias;
    private SecretKey key;

    Keys(String alias) {
        this.alias = alias;
    }

    private static KeyStore store() throws Exception {
        KeyStore ks = KeyStore.getInstance("AndroidKeyStore");
        ks.load(null);
        return ks;
    }

    private synchronized SecretKey key(boolean make) throws Exception {
        if (key != null) return key;
        KeyStore ks = store();
        if (ks.containsAlias(alias)) {
            KeyStore.Entry e = ks.getEntry(alias, null);
            if (e instanceof KeyStore.SecretKeyEntry) return key = ((KeyStore.SecretKeyEntry) e).getSecretKey();
        }
        if (!make) return null;
        KeyGenerator g = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore");
        g.init(new KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .build());
        return key = g.generateKey();
    }

    String seal(String plain) throws Exception {
        Cipher c = Cipher.getInstance("AES/GCM/NoPadding");
        c.init(Cipher.ENCRYPT_MODE, key(true));
        byte[] iv = c.getIV();
        byte[] body = c.doFinal(plain.getBytes(StandardCharsets.UTF_8));
        byte[] out = new byte[iv.length + body.length];
        System.arraycopy(iv, 0, out, 0, iv.length);
        System.arraycopy(body, 0, out, iv.length, body.length);
        return PREFIX + Base64.encodeToString(out, Base64.NO_WRAP);
    }

    /** Opens a sealed value; throws when the key store's key is gone (the app's data was copied to another phone). */
    String open(String stored) throws Exception {
        if (stored == null || !stored.startsWith(PREFIX)) throw new Exception("Nothing saved.");
        SecretKey k = key(false);
        if (k == null) throw new Exception("The saved token can't be opened on this phone. Paste it in again.");
        byte[] b = Base64.decode(stored.substring(PREFIX.length()), Base64.NO_WRAP);
        if (b.length < IV + 16) throw new Exception("The saved token is damaged. Paste it in again.");
        Cipher c = Cipher.getInstance("AES/GCM/NoPadding");
        c.init(Cipher.DECRYPT_MODE, k, new GCMParameterSpec(128, b, 0, IV));
        return new String(c.doFinal(b, IV, b.length - IV), StandardCharsets.UTF_8);
    }

    synchronized void forget() {
        key = null;
        try {
            KeyStore ks = store();
            if (ks.containsAlias(alias)) ks.deleteEntry(alias);
        } catch (Exception ignored) {
            // nothing to forget
        }
    }
}
