<?php

declare(strict_types=1);

namespace Surface\Haptics;

use InvalidArgumentException;
use Surface\Native;
use Surface\NativeRequest;

final class Haptics
{
    public static function feedback(): NativeRequest
    {
        return Native::request('haptics', 'feedback');
    }

    public static function vibrate(int $milliseconds = 30, ?int $amplitude = null): NativeRequest
    {
        if ($milliseconds < 1 || $milliseconds > 1000) {
            throw new InvalidArgumentException('milliseconds must be an integer from 1 to 1000');
        }

        if ($amplitude !== null && ($amplitude < 1 || $amplitude > 255)) {
            throw new InvalidArgumentException('amplitude must be an integer from 1 to 255');
        }
        return Native::request('haptics', 'vibrate', $amplitude === null ? compact('milliseconds') : compact('milliseconds', 'amplitude'));
    }
}
