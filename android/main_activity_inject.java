// Ajouts à l'activité Android de miniquad (lus par cargo-quad-apk via quad.toml).
//
// Les touches de volume : miniquad (QuadSurface.onKey) renvoie « vrai » pour toutes les touches, si bien que
// le système ne recevait jamais VOLUME_UP, VOLUME_DOWN ni VOLUME_MUTE : impossible de régler le son en jeu.
// L'activité les laisse maintenant au système (PhoneWindow règle alors le volume), sans les passer au jeu ;
// et les touches règlent le volume des médias (celui du jeu), même quand aucun son ne joue.

//% IMPORTS

import android.media.AudioManager;

//% END

//% MAIN_ACTIVITY_BODY

    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        int k = event.getKeyCode();
        if (k == KeyEvent.KEYCODE_VOLUME_UP || k == KeyEvent.KEYCODE_VOLUME_DOWN || k == KeyEvent.KEYCODE_VOLUME_MUTE) {
            return false;
        }
        return super.dispatchKeyEvent(event);
    }

//% END

//% MAIN_ACTIVITY_ON_CREATE

        setVolumeControlStream(AudioManager.STREAM_MUSIC);

//% END
