package dev.surfacephp.plugins.haptics;

import android.app.Activity;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.os.VibratorManager;
import android.view.HapticFeedbackConstants;
import dev.surfacephp.app.SurfacePlugin;
import java.util.function.Consumer;
import org.json.JSONException;
import org.json.JSONObject;

public final class Haptics implements SurfacePlugin {
    @Override
    public void call(Activity activity, String operation, JSONObject payload, Consumer<JSONObject> complete) {
        JSONObject response = new JSONObject();
        try {
            if (!activity.hasWindowFocus()) {
                throw new IllegalStateException("Haptics requires a focused application window");
            }
            boolean value;
            switch (operation) {
                case "feedback":
                    value = activity.getWindow().getDecorView()
                        .performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY);
                    break;
                case "vibrate":
                    Object duration = payload.opt("milliseconds");
                    if (!(duration instanceof Number)) {
                        throw new IllegalArgumentException("milliseconds must be an integer from 1 to 1000");
                    }
                    double milliseconds = ((Number) duration).doubleValue();
                    if (milliseconds < 1 || milliseconds > 1000 || milliseconds != Math.rint(milliseconds)) {
                        throw new IllegalArgumentException("milliseconds must be an integer from 1 to 1000");
                    }
                    VibratorManager manager = activity.getSystemService(VibratorManager.class);
                    Vibrator vibrator = manager == null ? null : manager.getDefaultVibrator();
                    int amplitude = VibrationEffect.DEFAULT_AMPLITUDE;
                    if (payload.has("amplitude")) {
                        Object level = payload.get("amplitude");
                        if (!(level instanceof Integer) || (int) level < 1 || (int) level > 255) {
                            throw new IllegalArgumentException("Amplitude must be 1 to 255");
                        }
                        amplitude = (int) level;
                    }
                    value = vibrator != null && vibrator.hasVibrator()
                        && (amplitude == VibrationEffect.DEFAULT_AMPLITUDE || vibrator.hasAmplitudeControl());
                    if (value) {
                        vibrator.vibrate(VibrationEffect.createOneShot((long) milliseconds, amplitude));
                    }
                    break;
                default:
                    throw new IllegalArgumentException("Unknown haptics operation");
            }
            response.put("ok", true).put("value", value);
        } catch (RuntimeException | JSONException error) {
            response = failure(error);
        }
        complete.accept(response);
    }

    private JSONObject failure(Exception error) {
        try {
            return new JSONObject().put("ok", false).put("error",
                error.getMessage() == null ? error.getClass().getSimpleName() : error.getMessage());
        } catch (JSONException impossible) {
            throw new IllegalStateException(impossible);
        }
    }
}
