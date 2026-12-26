package rs.klikeri.plusplus;

import android.content.pm.ActivityInfo;
import android.content.pm.PackageManager;

import org.libsdl.app.SDLActivity;

/** Igra je napisana u Rustu; ovde joj se samo kaze gde su podaci i gde sme da cuva rezultate, i okrece se ekran. */
public class KlikeriActivity extends SDLActivity {
    /** Isti broj je u src/sdl.rs (polozaj). */
    private static final int POLOZAJ = 0x8001;
    /** 0 kako korisnik drzi telefon, 1 polozeno, 2 uspravno */
    private int polozaj = 0;

    @Override
    protected String[] getArguments() {
        return new String[] {"--podaci", getPackageCodePath(), "--cuvanje", getFilesDir().getPath()};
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
        boolean tv = getPackageManager().hasSystemFeature(PackageManager.FEATURE_LEANBACK);
        setRequestedOrientation(tv || polozaj == 1 ? ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
            : polozaj == 2 ? ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT : ActivityInfo.SCREEN_ORIENTATION_FULL_USER);
    }

    /** Sledece pokretanje dobija nov proces, a ne ostatke prethodnog. */
    @Override
    protected void onDestroy() {
        super.onDestroy();
        System.exit(0);
    }
}
