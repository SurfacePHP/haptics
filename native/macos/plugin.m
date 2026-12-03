#import <AppKit/AppKit.h>
#define PLUGIN_ID "haptics"
#include "abi.h"

static NSDictionary *dispatch(NSString *operation, NSDictionary *payload) {
    if ([operation isEqualToString:@"vibrate"]) return failure(@"Timed vibration is unsupported on macOS.");
    if (![operation isEqualToString:@"feedback"]) return failure(@"Unknown haptics operation.");
    if (!NSThread.isMainThread) return failure(@"Haptic feedback requires the app main thread.");
    [NSHapticFeedbackManager.defaultPerformer performFeedbackPattern:NSHapticFeedbackPatternGeneric
        performanceTime:NSHapticFeedbackPerformanceTimeNow];
    return success(@YES);
}
