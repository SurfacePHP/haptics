`bash build.sh /absolute/path/libsurface_plugin_haptics.dylib` builds the v1 ABI
on macOS 11+; optionally set `SURFACE_MACOS_ARCH`.

`feedback` requests generic AppKit haptic feedback on the main thread.
Success means the request was issued, not that feedback hardware is present.
Timed vibration is unsupported on macOS.
