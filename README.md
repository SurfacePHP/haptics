# SurfacePHP Haptics

MIT-licensed, optional Android haptic feedback plugin.

```sh
composer require surfacephp/haptics
```

```php
use Surface\Haptics\Haptics;

$feedback = Haptics::feedback();
$vibration = Haptics::vibrate(40);
```

Invoke from user actions. Both methods return a `Surface\NativeRequest`; use
`then()` for completion, or `poll()` and `result()` without blocking the UI. `feedback()`
uses Android's view haptic feedback, respects system settings, and returns
whether feedback was performed. `vibrate()` requests a single pulse of
1–1000 milliseconds (default 30), returning `false` if no vibrator is
available. A successful request does not guarantee perceptible vibration.
`Haptics::vibrate(350, amplitude: 45)` requests a level from 1 to 255 and
returns `false` if the vibrator cannot control amplitude. Omit the level
to use the system default.

Android API 33+ is supported. The Composer metadata includes the normal
`android.permission.VIBRATE` permission for explicit vibration; view haptic
feedback alone does not need it. No runtime permission prompt is required.
Desktop and Apple platforms are currently unsupported.
