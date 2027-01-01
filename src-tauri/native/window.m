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
 * It only looks at the window and changes its size. It needs nothing but what every program has: AppKit is used only where it is there. */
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

static void tick(void)
{
    NSWindow *window = game_window();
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
    dispatch_source_t clock = dispatch_source_create(DISPATCH_SOURCE_TYPE_TIMER, 0, 0, dispatch_get_main_queue());
    dispatch_source_set_timer(clock, dispatch_time(DISPATCH_TIME_NOW, NSEC_PER_SEC), NSEC_PER_SEC / 2, NSEC_PER_SEC / 10);
    dispatch_source_set_event_handler(clock, ^{ @autoreleasepool { keys(); tick(); } });
    dispatch_resume(clock);
}
#endif
