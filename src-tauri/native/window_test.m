/* Checks window.m with a window that is never shown and behaves like Wine's. Built and run by `cargo test` (src/window.rs). */
#define HAVEN_TEST
#import "window.m"

@interface WineWindow : NSWindow {
@public
    NSRect nonFullscreenFrame;
    BOOL native, obeys; /* obeys: the game leaves its own full screen when F11 comes */
    int told, pressed;
}
@end
@implementation WineWindow
- (BOOL)isVisible { return YES; }
- (NSScreen *)screen { return NSScreen.mainScreen; }
- (BOOL)isInNativeFullScreen { return native; }
- (NSRect)constrainFrameRect:(NSRect)f toScreen:(NSScreen *)s { return f; } /* (Wine: as big as the screen is as the game wants it) */
- (void)setFrameAndWineFrame:(NSRect)f { [self setFrame:f display:NO]; }
- (void)windowDidResize:(NSNotification *)n { told++; }
- (void)postKeyEvent:(NSEvent *)e
{
    if (e.keyCode != 0x67 || e.type != NSEventTypeKeyDown) return;
    pressed++;
    if (obeys) { self.styleMask = 15; [self setFrame:NSMakeRect(200, 200, 900, 600) display:NO]; }
}
@end

static WineWindow *w;
static NSRect screen, old;
static int wrong;
#define CHECK(what, ok) do { BOOL fine = (ok); printf("%s %s\n", fine ? "ok  " : "WRONG", what); wrong += !fine; } while (0)

static void ticks(int n) { while (n--) tick(); }
static BOOL at(NSRect r) { return NSEqualRects(w.frame, r); }
static void fresh(void)
{
    guard = (Guard){0};
    w->native = NO; w->obeys = YES; w->told = w->pressed = 0;
    w.styleMask = 15;
    [w setFrame:old display:NO];
    ticks(2);
}
/* Wine's own steps (cocoa_window.m) */
static void enter(void) { w->nonFullscreenFrame = w.frame; w->native = YES; [w setFrame:screen display:NO]; }
static void game_sets_size(void) { w->nonFullscreenFrame = w.frame; }
static void leave(void) { w->native = NO; [w setFrameAndWineFrame:w->nonFullscreenFrame]; }
static BOOL stuck(void) { return fills(w.frame, screen) || NSMaxY(w.frame) > NSMaxY(screen) + 1; }
static BOOL press(void)
{
    /* through the program, as a real key: what the guard does not take would reach the window */
    NSString *f = @"f";
    [NSApp sendEvent:[NSEvent keyEventWithType:NSEventTypeKeyDown location:NSZeroPoint modifierFlags:NSEventModifierFlagCommand | NSEventModifierFlagControl
        timestamp:0 windowNumber:w.windowNumber context:nil characters:f charactersIgnoringModifiers:f isARepeat:NO keyCode:3]];
    return !stuck();
}

int main(void)
{
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyProhibited];
        if (!NSScreen.mainScreen) { printf("no screen here: nothing checked\n"); return 0; }
        screen = NSScreen.mainScreen.frame;
        old = NSMakeRect(screen.origin.x + 81, screen.origin.y + 90, 900, 600);
        w = [[WineWindow alloc] initWithContentRect:old styleMask:15 backing:NSBackingStoreBuffered defer:YES];
        w.releasedWhenClosed = NO;

        fresh(); enter(); game_sets_size(); leave();
        CHECK("without the guard it is stuck, as in the real game", stuck());

        fresh(); enter(); ticks(1); game_sets_size(); ticks(1); leave();
        CHECK("the remembered size is put right while in full screen", at(old));
        enter(); ticks(1); game_sets_size(); ticks(1); leave();
        CHECK("and the second time", at(old));

        fresh(); enter(); ticks(3); game_sets_size(); leave(); ticks(2);
        CHECK("Wine gets a second of its own", w->told == 0);
        ticks(2);
        CHECK("then the window is put right, and Windows is told", at(old) && w->told == 1);
        ticks(40);
        CHECK("once", w->told == 1);
        fresh(); enter(); ticks(1); leave(); [w setFrame:[w frameRectForContentRect:screen] display:NO]; ticks(4);
        CHECK("the same with the title bar above the screen", at(old));

        fresh(); enter(); game_sets_size(); leave(); enter(); ticks(1);
        CHECK("into full screen again while it is too big", right(w->nonFullscreenFrame, w->nonFullscreenFrame, screen));
        leave();
        CHECK("and out again", at(old));

        guard = (Guard){0}; w->native = YES; w->nonFullscreenFrame = screen; [w setFrame:screen display:NO]; ticks(2); leave(); ticks(2);
        CHECK("a game that started in full screen gets a good size", !stuck() && w.frame.size.width > screen.size.width * 0.7);

        fresh(); enter(); ticks(2); w.styleMask = 0; game_sets_size(); w->native = NO; [w setFrame:screen display:NO]; ticks(4);
        CHECK("left in the game's own full screen: F11 leads out", w->pressed == 1 && !stuck());
        fresh(); enter(); ticks(2); w.styleMask = 0; w->obeys = NO; w->native = NO; [w setFrame:screen display:NO]; ticks(9);
        CHECK("and without the game's help after two seconds", w->pressed == 1 && at(old) && (w.styleMask & 15) == 15);
        CHECK("it can go to full screen again", (w.collectionBehavior & NSWindowCollectionBehaviorFullScreenPrimary) != 0);

        fresh(); w.styleMask = 0; [w setFrame:screen display:NO]; ticks(60);
        CHECK("F11 from a window is the player's wish and stays", at(screen) && w->pressed == 0 && w->told == 0);
        keys();
        CHECK("Control + Command + F leads out of it", press() && w->pressed == 1);
        fresh(); w->obeys = NO; w.styleMask = 0; [w setFrame:screen display:NO]; ticks(2); press(); ticks(6);
        CHECK("also when the game does not listen", !stuck());
        fresh(); [w setFrame:[w frameRectForContentRect:screen] display:NO]; ticks(2);
        CHECK("Control + Command + F on a window that is too big", press() && at(old));
        fresh(); press(); CHECK("on a window that is right it stays what it was", at(old) && w->pressed == 0);

        Guard g = {0};
        Look other = { .native = YES, .knows = NO, .screen = screen };
        CHECK("another Wine is left alone", next(&g, other) == LEAVE);
        fresh(); [w setFrame:NSMakeRect(screen.origin.x, screen.origin.y + 40, screen.size.width, screen.size.height - 80) display:NO]; ticks(20);
        CHECK("a zoomed window is left alone", w->told == 0);
        printf("%d wrong\n", wrong);
    }
    return wrong != 0;
}
