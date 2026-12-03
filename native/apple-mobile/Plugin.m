#import "SurfaceApplePlugin.h"
#if TARGET_OS_IOS
#import <CoreHaptics/CoreHaptics.h>
#endif

SURFACE_APPLE_PLUGIN(haptics, ^(NSString *op, NSDictionary *args, SurfaceCompletion done) {
#if TARGET_OS_IOS
    if (![CHHapticEngine capabilitiesForHardware].supportsHaptics) { done(@NO, nil); return; }
    if ([op isEqualToString:@"feedback"]) {
        UIImpactFeedbackGenerator *generator = [[UIImpactFeedbackGenerator alloc] initWithStyle:UIImpactFeedbackStyleMedium];
        [generator impactOccurred];
        done(@YES, nil);
        return;
    }
    NSNumber *duration = args[@"milliseconds"];
    if (![op isEqualToString:@"vibrate"] || ![duration isKindOfClass:NSNumber.class] ||
        duration.doubleValue < 1 || duration.doubleValue > 1000 || duration.doubleValue != duration.integerValue) {
        done(nil, @"Invalid vibration duration"); return;
    }
    NSError *error = nil;
    CHHapticEngine *engine = [[CHHapticEngine alloc] initAndReturnError:&error];
    if (!engine || ![engine startAndReturnError:&error]) { done(nil, error.localizedDescription ?: @"Haptic engine unavailable"); return; }
    CHHapticEventParameter *intensity = [[CHHapticEventParameter alloc] initWithParameterID:CHHapticEventParameterIDHapticIntensity value:1];
    CHHapticEvent *event = [[CHHapticEvent alloc] initWithEventType:CHHapticEventTypeHapticContinuous parameters:@[intensity] relativeTime:0 duration:duration.doubleValue / 1000];
    CHHapticPattern *pattern = [[CHHapticPattern alloc] initWithEvents:@[event] parameters:@[] error:&error];
    id<CHHapticPatternPlayer> player = pattern ? [engine createPlayerWithPattern:pattern error:&error] : nil;
    if (!player || ![player startAtTime:0 error:&error]) { done(nil, error.localizedDescription ?: @"Cannot play haptic"); return; }
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (duration.integerValue + 100) * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
        [engine stopWithCompletionHandler:nil];
    });
    done(@YES, nil);
#else
    done(@NO, nil);
#endif
})
