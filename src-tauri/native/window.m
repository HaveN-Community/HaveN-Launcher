/* HaveN Launcher's guard for the game's window. It runs inside Minecraft's program, beside the helper of Blockintosh.
 *
 * Wine remembers how big the window was before full screen, to put it back later. When the game sets its size a second or more
 * after it went to full screen (a busy Mac does that), Wine remembers the size of the whole screen instead. Out of full screen,
 * the window then lies over everything: its buttons are above the edge of the screen, and it can't go to full screen again.
 *
 * So, twice a second:
 * - in full screen, a remembered size that is as big as the screen is put right
 * - a window that stays that big after full screen gets its old size and its buttons back
 * - Control + Command + F always leads out, also out of the game's own full screen (F11)
 *
 * And while the player drags the window: Wine tells the game every small step as a whole move that has ended, and the game stops its
 * picture each time. What the game answers comes late, so Wine also puts the window back to where it was a moment ago. It flickers.
 * So the steps are held back, and the game is told once, when the mouse is let go.
 *
 * And while another program is in front, the game makes no sound (HAVEN_HUSH=1): in the background it gets less time, and its sound
 * would stutter. macOS has a switch for it that counts for this one program only. Nothing of the game's own settings is changed.
 *
 * And on time: macOS lets the clocks of a program that is not in front ring late, to save power. The frame limit waits on such a clock for
 * every picture (metal_frame_pacing.m, sleepForTimeInterval). So a game beside another app stood still for 100 to 180 ms in two of three
 * seconds, and ran at 28 pictures instead of 60 (measured in the logs of real games, 1 January 2027; without a limit it did not). macOS
 * has a word for programs like a game: as long as the window can be seen, its clocks ring on time. Hidden, macOS may save again.
 *
 * It looks at the window, changes its size and turns those two switches. It needs nothing but what every program has: AppKit is used only where it is there. */
#import <AppKit/AppKit.h>
#import <dlfcn.h>
#import <objc/message.h>
#import <objc/runtime.h>
#import <stdio.h>
#import <stdlib.h>
#import <string.h>

typedef enum { LEAVE, MEND_SAVED, PRESS_F11, MEND_WINDOW } Step;
typedef struct {
    NSRect good;      /* the last size as a window that was right */
    BOOL has;
    BOOL left;        /* it came out of full screen and was not right since */
    int still, tries; /* looks since then, and what was tried */
} Guard;
typedef struct {
    NSRect frame, content, screen, saved;
    BOOL native, titled, knows; /* in macOS's full screen; with a title bar; `saved` could be read */
} Look;

static BOOL fills(NSRect r, NSRect screen) { return r.size.width >= screen.size.width - 1 && r.size.height >= screen.size.height - 1; }
static BOOL right(NSRect frame, NSRect content, NSRect screen)
{
    return !fills(frame, screen) && content.size.width >= 200 && content.size.height >= 120 && NSMaxY(frame) <= NSMaxY(screen) + 1;
}

/* the size to go back to */
static NSRect window_place(const Guard *g, NSRect screen)
{
    if (g->has && right(g->good, g->good, screen) && NSMinX(g->good) < NSMaxX(screen) && NSMaxX(g->good) > NSMinX(screen) && NSMaxY(g->good) > NSMinY(screen)) return g->good;
    CGFloat w = round(screen.size.width * 0.8), h = round(screen.size.height * 0.8);
    return NSMakeRect(screen.origin.x + round((screen.size.width - w) / 2), screen.origin.y + round((screen.size.height - h) / 2), w, h);
}

/* what to do now; called twice a second */
static Step next(Guard *g, Look l)
{
    if (l.native) {
        g->left = YES;
        g->still = g->tries = 0;
        if (!l.knows) return LEAVE;
        if (right(l.saved, l.saved, l.screen)) { g->good = l.saved; g->has = YES; return LEAVE; }
        return MEND_SAVED;
    }
    if (l.titled && right(l.frame, l.content, l.screen)) {
        g->good = l.frame;
        g->has = YES;
        g->left = NO;
        g->still = g->tries = 0;
        return LEAVE;
    }
    /* (not out of macOS's full screen: then the player asked the game itself for it. And Wine often needs a second of its own) */
    if (!g->left || !fills(l.frame, l.screen) || ++g->still < 3 || g->tries >= 4) return LEAVE;
    g->still = -1; /* (two seconds until the next try) */
    g->tries++;
    return !l.titled && g->tries == 1 ? PRESS_F11 : MEND_WINDOW;
}

static id app(void)
{
    id *there = dlsym(RTLD_DEFAULT, "NSApp");
    return there ? *there : nil;
}

/* the game's window: Wine's biggest one that is shown */
static NSWindow *game_window(void)
{
    Class wine = objc_getClass("WineWindow");
    if (!wine || !app()) return nil;
    NSWindow *best = nil;
    CGFloat size = 200 * 120;
    for (NSWindow *w in [(NSApplication *)app() windows]) {
        if (![w isKindOfClass:wine] || !w.visible || w.miniaturized || !w.screen) continue;
        CGFloat s = w.frame.size.width * w.frame.size.height;
        if (s > size) { best = w; size = s; }
    }
    return best;
}

/* where Wine keeps the size from before full screen; NULL: another Wine, then it is left alone */
static NSRect *saved_place(NSWindow *window)
{
    Ivar at = class_getInstanceVariable(object_getClass(window), "nonFullscreenFrame");
    const char *type = at ? ivar_getTypeEncoding(at) : NULL;
    return type && !strncmp(type, "{CGRect=", 8) ? (NSRect *)((char *)(void *)window + ivar_getOffset(at)) : NULL;
}

static BOOL in_full_screen(NSWindow *window)
{
    SEL native = sel_registerName("isInNativeFullScreen"); /* (also on the way in and out) */
    if ([window respondsToSelector:native]) return ((BOOL (*)(id, SEL))objc_msgSend)(window, native);
    return (window.styleMask & NSWindowStyleMaskFullScreen) != 0;
}

static Look look(NSWindow *window)
{
    NSRect *saved = saved_place(window);
    return (Look){ .frame = window.frame, .content = [window contentRectForFrameRect:window.frame], .screen = window.screen.frame,
                   .saved = saved ? *saved : NSMakeRect(0, 0, 0, 0), .knows = saved != NULL, .native = in_full_screen(window),
                   .titled = (window.styleMask & NSWindowStyleMaskTitled) != 0 };
}

/* F11, as a player presses it: the game's own switch. Handed to Wine's window, as Blockintosh's helper does it (metal_frame_pacing.m, AGPL-3.0) */
static void press_f11(NSWindow *window)
{
    unichar f11 = NSF11FunctionKey;
    SEL post = sel_registerName("postKeyEvent:");
    if (![window respondsToSelector:post]) return;
    NSString *key = [(Class)objc_getClass("NSString") stringWithCharacters:&f11 length:1];
    NSTimeInterval now = [[(Class)objc_getClass("NSProcessInfo") processInfo] systemUptime];
    for (int up = 0; up < 2; up++) {
        NSEvent *e = [(Class)objc_getClass("NSEvent") keyEventWithType:up ? NSEventTypeKeyUp : NSEventTypeKeyDown location:NSMakePoint(0, 0) modifierFlags:0
                                timestamp:now windowNumber:window.windowNumber context:nil characters:key charactersIgnoringModifiers:key isARepeat:NO keyCode:0x67];
        ((void (*)(id, SEL, NSEvent *))objc_msgSend)(window, post, e);
    }
}

/* the same two steps Wine makes when full screen ends, with a size that is right */
static void mend_window(NSWindow *window, NSRect place)
{
    NSWindowStyleMask whole = NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable | NSWindowStyleMaskResizable;
    if ((window.styleMask & whole) != whole) window.styleMask |= whole;
    window.collectionBehavior = (window.collectionBehavior & ~NSWindowCollectionBehaviorFullScreenAuxiliary) | NSWindowCollectionBehaviorFullScreenPrimary;
    NSRect *saved = saved_place(window);
    if (saved) *saved = place;
    SEL both = sel_registerName("setFrameAndWineFrame:"), tell = sel_registerName("windowDidResize:");
    if ([window respondsToSelector:both]) ((void (*)(id, SEL, NSRect))objc_msgSend)(window, both, place);
    else [window setFrame:place display:YES];
    if ([window respondsToSelector:tell]) ((void (*)(id, SEL, id))objc_msgSend)(window, tell, nil);
}

static Guard guard;

static void say(const char *what, Look l)
{
    fprintf(stderr, "HAVEN_WINDOW %s native=%d titled=%d frame=%.0f,%.0f,%.0f,%.0f saved=%.0f,%.0f,%.0f,%.0f\n", what, l.native, l.titled,
            l.frame.origin.x, l.frame.origin.y, l.frame.size.width, l.frame.size.height,
            l.saved.origin.x, l.saved.origin.y, l.saved.size.width, l.saved.size.height);
}

static void act(NSWindow *window, Step step, Look l)
{
    NSRect place = window_place(&guard, l.screen);
    switch (step) {
    case LEAVE: return;
    case MEND_SAVED:
        say("remembered size put right", l);
        *saved_place(window) = place;
        return;
    case PRESS_F11:
        say("out of the game's full screen", l);
        press_f11(window);
        return;
    case MEND_WINDOW:
        say("window put right", l);
        mend_window(window, place);
    }
}

/* ---- dragging the window */
static void (*wine_moved)(id, SEL, NSNotification *);
static void (*wine_sets)(id, SEL, NSRect);
static NSWindow *dragged; /* its steps are held back */
static BOOL by_wine;      /* this move is Wine's own, not the player's */
static int steps;

#ifdef HAVEN_TEST
static BOOL held;
static BOOL mouse_held(void) { return held; }
#else
static BOOL mouse_held(void) { return ([(Class)objc_getClass("NSEvent") pressedMouseButtons] & 1) != 0; }
#endif

/* the mouse was let go: Windows is told where the window is now, as a move that needs no new picture */
static BOOL drag_over(void)
{
    if (!dragged || mouse_held()) return NO;
    NSWindow *window = dragged;
    dragged = nil;
    SEL tell = sel_registerName("windowDidResize:skipSizeMove:");
    if ([window respondsToSelector:tell]) ((void (*)(id, SEL, id, BOOL))objc_msgSend)(window, tell, nil, YES);
    else wine_moved(window, sel_registerName("windowDidMove:"), nil);
    fprintf(stderr, "HAVEN_WINDOW dragged, %d steps held back\n", steps);
    [window release];
    return YES;
}
static void wait_for_mouse(void)
{
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, NSEC_PER_SEC / 30), dispatch_get_main_queue(), ^{ @autoreleasepool { if (dragged && !drag_over()) wait_for_mouse(); } });
}
static void moved(id self, SEL name, NSNotification *n)
{
    NSWindow *window = self;
    if (dragged == window && mouse_held()) { steps++; return; }
    if (dragged || by_wine || !mouse_held() || window.inLiveResize || in_full_screen(window) || !(window.styleMask & NSWindowStyleMaskTitled)) {
        wine_moved(self, name, n);
        return;
    }
    dragged = [window retain];
    steps = 1;
    wait_for_mouse();
}
static void sets(id self, SEL name, NSRect content)
{
    NSWindow *window = self;
    if (dragged == window) {
        NSSize now = window.frame.size, then = [window frameRectForContentRect:content].size;
        /* (an old place. Another size is the game's wish and counts) */
        if (fabs(now.width - then.width) < 1 && fabs(now.height - then.height) < 1) return;
    }
    BOOL before = by_wine;
    by_wine = YES;
    wine_sets(self, name, content);
    by_wine = before;
}
/* both or none: in another Wine they may be named otherwise, then it stays as it is */
static void hold_steps(void)
{
    static BOOL done;
    Class wine = done ? Nil : objc_getClass("WineWindow");
    if (!wine) return;
    done = YES;
    Method move = class_getInstanceMethod(wine, sel_registerName("windowDidMove:")), set = class_getInstanceMethod(wine, sel_registerName("setFrameFromWine:"));
    const char *type = set ? method_getTypeEncoding(set) : NULL;
    if (!move || !type || !strstr(type, "{CGRect=")) return;
    wine_moved = (void (*)(id, SEL, NSNotification *))method_getImplementation(move);
    wine_sets = (void (*)(id, SEL, NSRect))method_getImplementation(set);
    method_setImplementation(move, (IMP)moved);
    method_setImplementation(set, (IMP)sets);
}

/* ---- quiet while the player is somewhere else */
typedef struct { UInt32 what, where, which; } Place; /* CoreAudio's AudioObjectPropertyAddress. The library is only used when the game has loaded it */
static BOOL wants_hush;

static BOOL set_heard(BOOL yes)
{
    OSStatus (*set)(UInt32, const Place *, UInt32, const void *, UInt32, const void *) = dlsym(RTLD_DEFAULT, "AudioObjectSetPropertyData");
    Place place = { 'pmut', 'glob', 0 }; /* kAudioHardwarePropertyProcessIsAudible */
    UInt32 value = yes;
    return set && set(1, &place, 0, NULL, sizeof value, &value) == 0;
}
static void hush(void)
{
    static int heard = -1; /* what macOS was told last. -1: nothing yet, then a program is heard */
    if (!wants_hush || !app()) return;
    int now = [(NSApplication *)app() isActive] != NO;
    if (now == heard || (heard < 0 && now) || !set_heard(now)) return;
    heard = now;
    fprintf(stderr, "HAVEN_WINDOW sound %s\n", now ? "on" : "off");
}
/* at once, not only at the next look */
static void on_change(void)
{
    static BOOL done;
    Class posts = done || !wants_hush || !app() ? Nil : objc_getClass("NSNotificationCenter"), text = objc_getClass("NSString");
    if (!posts || !text) return;
    done = YES;
    const char *names[] = { "NSApplicationDidBecomeActiveNotification", "NSApplicationDidResignActiveNotification" };
    for (int i = 0; i < 2; i++)
        [[[posts defaultCenter] addObserverForName:[text stringWithUTF8String:names[i]] object:nil queue:nil usingBlock:^(NSNotification *n) { (void)n; hush(); }] retain];
}

/* ---- its clocks ring on time while it can be seen */
static BOOL on_time;
static void keep_time(BOOL seen)
{
    static id activity;
    Class info = on_time == seen ? Nil : objc_getClass("NSProcessInfo"), text = objc_getClass("NSString");
    if (!info || !text) return;
    on_time = seen;
    /* (the screen may still go dark, and the Mac may sleep, as with any other program) */
    if (seen) activity = [[(NSProcessInfo *)[info processInfo] beginActivityWithOptions:NSActivityUserInitiatedAllowingIdleSystemSleep | NSActivityLatencyCritical
                            reason:[text stringWithUTF8String:"Minecraft can be seen"]] retain];
    else {
        [(NSProcessInfo *)[info processInfo] endActivity:activity];
        [activity release];
        activity = nil;
    }
    fprintf(stderr, "HAVEN_WINDOW clocks %s\n", seen ? "on time" : "as macOS likes");
}

static void tick(void)
{
    hold_steps();
    NSWindow *window = game_window();
    keep_time(window && (window.occlusionState & NSWindowOcclusionStateVisible));
    if (!window) return;
    Look l = look(window);
    static int seen = -1;
    int now = l.native | l.titled << 1 | fills(l.frame, l.screen) << 2;
    if (now != seen) say("is", l);
    seen = now;
    act(window, next(&guard, l), l);
}

/* Control + Command + F on a window that lies over the whole screen without being in macOS's full screen: back to a window */
static BOOL way_out(NSEvent *e)
{
    NSEventModifierFlags held = e.modifierFlags & (NSEventModifierFlagCommand | NSEventModifierFlagControl | NSEventModifierFlagOption | NSEventModifierFlagShift);
    if (held != (NSEventModifierFlagCommand | NSEventModifierFlagControl) || e.keyCode != 3) return NO;
    NSWindow *window = game_window();
    if (!window) return NO;
    Look l = look(window);
    if (l.native || !fills(l.content, l.screen)) return NO; /* (the usual way) */
    if (!e.isARepeat) {
        act(window, l.titled ? MEND_WINDOW : PRESS_F11, l);
        guard.left = YES; /* (should the game not do it, it is put right two seconds later) */
        guard.still = -1;
        guard.tries = 1;
    }
    return YES;
}

static void keys(void)
{
    static id kept;
    Class events = objc_getClass("NSEvent");
    if (kept || !events || !app()) return;
    kept = [events addLocalMonitorForEventsMatchingMask:NSEventMaskKeyDown handler:^NSEvent *(NSEvent *e) { return way_out(e) ? nil : e; }];
    [kept retain];
}

#ifndef HAVEN_TEST
__attribute__((constructor)) static void start(void)
{
    /* (Wine starts many small programs beside the game, and they get this file too: only the one with the game's window needs it) */
    const char *name = getprogname();
    if (!name || strcmp(name, "MinecraftGameHost")) return;
    const char *quiet = getenv("HAVEN_HUSH");
    wants_hush = quiet && !strcmp(quiet, "1");
    dispatch_source_t clock = dispatch_source_create(DISPATCH_SOURCE_TYPE_TIMER, 0, 0, dispatch_get_main_queue());
    dispatch_source_set_timer(clock, dispatch_time(DISPATCH_TIME_NOW, NSEC_PER_SEC), NSEC_PER_SEC / 2, NSEC_PER_SEC / 10);
    dispatch_source_set_event_handler(clock, ^{ @autoreleasepool { keys(); on_change(); hush(); tick(); } });
    dispatch_resume(clock);
}
#endif
