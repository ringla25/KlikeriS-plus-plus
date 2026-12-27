package rs.klikeri.plusplus;

import android.content.pm.ActivityInfo;
import android.content.pm.PackageManager;
import android.app.UiModeManager;
import android.content.Context;
import android.content.res.Configuration;

import org.libsdl.app.SDLActivity;

/** Igra je napisana u Rustu; ovde joj se samo kaze gde su podaci i gde sme da cuva rezultate, i okrece se ekran. */
public class KlikeriActivity extends SDLActivity {
    /** Isti broj je u src/sdl.rs (polozaj). */
    private static final int POLOZAJ = 0x8001;
    /** 0 kako korisnik drzi telefon, 1 polozeno, 2 uspravno, 3 kako je podesen telefon */
    private int polozaj = 0;

    /** Isti paket radi i na telefonu i na televizoru; jeftine kutije nemaju uvek "leanback", pa se gleda i ekran na dodir. */
    private boolean televizor() {
        PackageManager p = getPackageManager();
        UiModeManager u = (UiModeManager) getSystemService(Context.UI_MODE_SERVICE);
        return p.hasSystemFeature(PackageManager.FEATURE_LEANBACK) || p.hasSystemFeature("android.hardware.type.television")
            || u != null && u.getCurrentModeType() == Configuration.UI_MODE_TYPE_TELEVISION
            || !p.hasSystemFeature(PackageManager.FEATURE_TOUCHSCREEN) && !p.hasSystemFeature("android.hardware.type.pc");
    }

    @Override
    protected String[] getArguments() {
        String p = getPackageCodePath(), c = getFilesDir().getPath();
        return televizor() ? new String[] {"--podaci", p, "--cuvanje", c, "--tv"} : new String[] {"--podaci", p, "--cuvanje", c, "--telefon"};
    }

    @Override
    protected boolean onUnhandledMessage(int command, Object param) {
        if (command != POLOZAJ || !(param instanceof Integer)) {
            return super.onUnhandledMessage(command, param);
        }
        polozaj = (Integer) param;
        okreni();
        return true;
    }

    /** SDL ovo zove kad napravi prozor; polozaj bira korisnik u podesavanjima, a ne mere prozora. */
    @Override
    public void setOrientationBis(int w, int h, boolean resizable, String hint) {
        okreni();
    }

    private void okreni() {
        // FULL_SENSOR okrece i kad je okretanje u telefonu zakljucano; 3 postuje to zakljucavanje
        setRequestedOrientation(televizor() || polozaj == 1 ? ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
            : polozaj == 2 ? ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT
            : polozaj == 3 ? ActivityInfo.SCREEN_ORIENTATION_FULL_USER : ActivityInfo.SCREEN_ORIENTATION_FULL_SENSOR);
    }

    /** Sledece pokretanje dobija nov proces, a ne ostatke prethodnog. */
    @Override
    protected void onDestroy() {
        super.onDestroy();
        System.exit(0);
    }
}
