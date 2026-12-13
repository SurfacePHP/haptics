<p align="center">
  <a href="https://github.com/SurfacePHP/surface"><img src="docs/banner.svg" alt="SurfacePHP Haptics" width="100%"></a>
</p>

<p align="center"><strong>Give a tap or confirmation a short physical response.</strong></p>

<p align="center">
  <a href="https://packagist.org/packages/surfacephp/haptics"><img alt="Packagist downloads" src="https://img.shields.io/packagist/dt/surfacephp/haptics?style=flat-square&amp;logo=packagist"></a>
</p>

<p align="center">
  <a href="#installation">Installation</a> ·
  <a href="#usage">Usage</a> ·
  <a href="src/Haptics.php">PHP API</a> ·
  <a href="https://github.com/SurfacePHP/surface/blob/main/docs/plugins.md">Plugin guide</a> ·
  <a href="LICENSE">MIT</a> ·
  <a href="#sponsors">Sponsors</a>
</p>

## Installation

```sh
composer require surfacephp/haptics
```

Rebuild your app. [Platform support](https://github.com/SurfacePHP/surface/blob/main/docs/plugin-platforms.md)

## Usage

Request a single 40 ms pulse from a button handler:

```php
use Surface\Haptics\Haptics;

$pulse = Haptics::vibrate(40);
```

<details>
<summary>API notes and limitations</summary>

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

</details>

## Sponsors

**Fully funded by [Layeron](https://layeron.dev).** · [Open Collective](https://opencollective.com/surfacephp) · [Become a sponsor](https://github.com/SurfacePHP/surface#sponsors)
