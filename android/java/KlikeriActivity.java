package rs.klikeri.plusplus;

import org.libsdl.app.SDLActivity;

/** Igra je napisana u Rustu; ovde joj se samo kaze gde su podaci i gde sme da cuva rezultate. */
public class KlikeriActivity extends SDLActivity {
    @Override
    protected String[] getArguments() {
        return new String[] {"--podaci", getPackageCodePath(), "--cuvanje", getFilesDir().getPath()};
    }

    /** Sledece pokretanje dobija nov proces, a ne ostatke prethodnog. */
    @Override
    protected void onDestroy() {
        super.onDestroy();
        System.exit(0);
    }
}
