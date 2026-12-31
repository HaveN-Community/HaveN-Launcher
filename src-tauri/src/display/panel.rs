//! The debug display's window. It is made as macOS wants an overlay to be made: a panel that never wakes its program up, from its first moment on.
//! (Until 0.7.0 it was a web window turned into a panel afterwards. macOS had already noted it as a plain window by then, so a click on it
//! woke the launcher up and took the player out of the game's full screen: https://philz.blog/nspanel-nonactivating-style-mask-flag/)
//! Everything here runs on the main thread.

use super::face::{Face, Key};
use objc2::encode::{Encode, Encoding};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel};
use objc2::{class, msg_send, sel};
use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::OnceLock;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Point(f64, f64);
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rect {
    at: Point,
    size: Point,
}
// SAFETY: the same numbers in the same order as macOS's own CGPoint and CGRect
unsafe impl Encode for Point {
    const ENCODING: Encoding = Encoding::Struct("CGPoint", &[Encoding::Double, Encoding::Double]);
}
// SAFETY: as above
unsafe impl Encode for Rect {
    const ENCODING: Encoding = Encoding::Struct("CGRect", &[Point::ENCODING, Encoding::Struct("CGSize", &[Encoding::Double, Encoding::Double])]);
}
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGColorSpaceCreateDeviceRGB() -> *mut c_void;
    fn CGColorSpaceRelease(it: *mut c_void);
    fn CGBitmapContextCreate(dots: *mut c_void, wide: usize, high: usize, bits: usize, row: usize, space: *mut c_void, info: u32) -> *mut c_void;
    fn CGBitmapContextCreateImage(it: *mut c_void) -> *mut AnyObject;
    fn CGContextRelease(it: *mut c_void);
    fn CGImageRelease(it: *mut AnyObject);
}

const WAKES_NOBODY: usize = 1 << 7;
/// on every desktop, still when they change, not in the list of windows, and beside a program in full screen
const EVERYWHERE: usize = 1 | 1 << 4 | 1 << 6 | 1 << 8;
const OVER_GAMES: isize = 1000;
const MARK: &[u8] = include_bytes!("../../../ui/art/h.png");

struct Panel {
    window: Retained<AnyObject>,
    view: Retained<AnyObject>,
    mark: Retained<AnyObject>,
    keys: Vec<(Key, [i32; 4])>,
    /// points for one dot
    dot: f64,
}
thread_local! {
    static PANEL: RefCell<Option<Panel>> = const { RefCell::new(None) };
}

/// a click: one of its buttons, or it is dragged
extern "C-unwind" fn down(view: &AnyObject, _: Sel, event: *mut AnyObject) {
    // SAFETY: macOS gives the click and the view it was on
    let (at, window): (Point, *mut AnyObject) = unsafe { (msg_send![event, locationInWindow], msg_send![view, window]) };
    let hit = PANEL.with_borrow(|p| {
        let p = p.as_ref()?;
        // (macOS counts from the bottom)
        let size: Rect = unsafe { msg_send![view, bounds] };
        let (x, y) = ((at.0 / p.dot) as i32, ((size.size.1 - at.1) / p.dot) as i32);
        p.keys.iter().find(|(_, k)| x >= k[0] && x < k[0] + k[2] && y >= k[1] && y < k[1] + k[3]).map(|(key, _)| *key)
    });
    match hit {
        Some(key) => super::pressed(key),
        // SAFETY: the window of a view that is on the screen
        None => unsafe { msg_send![window, performWindowDragWithEvent: event] },
    }
}
extern "C-unwind" fn at_once(_: &AnyObject, _: Sel, _: *mut AnyObject) -> Bool {
    Bool::YES
}
fn view_class() -> &'static AnyClass {
    static CLASS: OnceLock<&'static AnyClass> = OnceLock::new();
    CLASS.get_or_init(|| {
        let mut b = ClassBuilder::new(c"HaveNDebugDisplay", class!(NSView)).expect("only made once");
        // SAFETY: both take and give what macOS expects of these methods
        unsafe {
            b.add_method(sel!(mouseDown:), down as extern "C-unwind" fn(_, _, _));
            b.add_method(sel!(acceptsFirstMouse:), at_once as extern "C-unwind" fn(_, _, _) -> _);
        }
        b.register()
    })
}
fn string(s: &std::ffi::CStr) -> *mut AnyObject {
    // SAFETY: a plain text; it lives until the end of this round of the main loop
    unsafe { msg_send![class!(NSString), stringWithUTF8String: s.as_ptr()] }
}

fn make() -> Option<Panel> {
    // SAFETY: plain AppKit calls on the main thread; what is made here is kept by Panel
    unsafe {
        let (first, buffered) = (Rect { at: Point(0.0, 0.0), size: Point(100.0, 100.0) }, 2usize);
        let new: *mut AnyObject = msg_send![class!(NSPanel), alloc];
        let new: *mut AnyObject = msg_send![new, initWithContentRect: first, styleMask: WAKES_NOBODY, backing: buffered, defer: false];
        let window = Retained::from_raw(new)?;
        let w = &*window;
        let _: () = msg_send![w, setReleasedWhenClosed: false];
        let _: () = msg_send![w, setTitle: string(c"HaveN debug display")];
        let _: () = msg_send![w, setHidesOnDeactivate: false];
        // (it stays when the launcher is hidden)
        let _: () = msg_send![w, setCanHide: false];
        let _: () = msg_send![w, setBecomesKeyOnlyIfNeeded: true];
        let _: () = msg_send![w, setHasShadow: false];
        let _: () = msg_send![w, setAnimationBehavior: 2isize];
        let _: () = msg_send![w, setCollectionBehavior: EVERYWHERE];
        let _: () = msg_send![w, setLevel: OVER_GAMES];
        let view: *mut AnyObject = msg_send![view_class(), alloc];
        let view: *mut AnyObject = msg_send![view, initWithFrame: first];
        let view = Retained::from_raw(view)?;
        let _: () = msg_send![&*view, setWantsLayer: true];
        let layer: *mut AnyObject = msg_send![&*view, layer];
        // (its dots stay sharp at every size)
        let _: () = msg_send![layer, setMagnificationFilter: string(c"nearest")];
        let _: () = msg_send![layer, setContentsGravity: string(c"resize")];
        let mark: *mut AnyObject = msg_send![class!(CALayer), layer];
        let mark = Retained::retain(mark)?;
        let data: *mut AnyObject = msg_send![class!(NSData), dataWithBytes: MARK.as_ptr().cast::<c_void>(), length: MARK.len()];
        let picture: *mut AnyObject = msg_send![class!(NSImage), alloc];
        let picture: *mut AnyObject = msg_send![picture, initWithData: data];
        if let Some(picture) = Retained::from_raw(picture) {
            let _: () = msg_send![&*mark, setContents: &*picture];
        }
        let _: () = msg_send![layer, addSublayer: &*mark];
        let _: () = msg_send![w, setContentView: &*view];
        Some(Panel { window, view, mark, keys: vec![], dot: 2.0 })
    }
}
/// how high the first screen is: macOS counts all places from its lower left corner, we from its upper one
fn top() -> f64 {
    // SAFETY: on the main thread; without a screen the list is empty
    unsafe {
        let all: *mut AnyObject = msg_send![class!(NSScreen), screens];
        let one: *mut AnyObject = msg_send![all, firstObject];
        one.as_ref().map_or(0.0, |s| {
            let r: Rect = msg_send![s, frame];
            r.size.1
        })
    }
}
impl Panel {
    fn frame(&self) -> Rect {
        // SAFETY: on the main thread, and the window lives
        unsafe { msg_send![&*self.window, frame] }
    }
    fn paint(&mut self, face: &mut Face, size: (f64, f64)) {
        let (w, h) = (face.canvas.wide as usize, face.canvas.high as usize);
        self.dot = size.0 / w as f64;
        // SAFETY: the picture is a copy of the dots, and is given back once the layer holds it
        unsafe {
            let space = CGColorSpaceCreateDeviceRGB();
            // (four bytes a dot, the first one unused, as numbers of this processor)
            let context = CGBitmapContextCreate(face.canvas.dots.as_mut_ptr().cast(), w, h, 8, w * 4, space, 2 << 12 | 6);
            let picture = CGBitmapContextCreateImage(context);
            let layer: *mut AnyObject = msg_send![&*self.view, layer];
            // (nothing fades: a number is there or it is not)
            let _: () = msg_send![class!(CATransaction), begin];
            let _: () = msg_send![class!(CATransaction), setDisableActions: true];
            let _: () = msg_send![layer, setContents: picture];
            let _: () = msg_send![&*self.mark, setHidden: face.mark.is_none()];
            if let Some([x, y, wide, high]) = face.mark.map(|m| m.map(|v| v as f64 * self.dot)) {
                let _: () = msg_send![&*self.mark, setFrame: Rect { at: Point(x, size.1 - y - high), size: Point(wide, high) }];
            }
            let _: () = msg_send![class!(CATransaction), commit];
            CGImageRelease(picture);
            CGContextRelease(context);
            CGColorSpaceRelease(space);
        }
        self.keys = std::mem::take(&mut face.keys);
    }
}

/// where it is now (its upper left corner, counted from the first screen's), and how big. None: it is not there
pub fn stands() -> Option<((f64, f64), (f64, f64))> {
    PANEL.with_borrow(|p| p.as_ref().map(|p| { let f = p.frame(); ((f.at.0, top() - f.at.1 - f.size.1), (f.size.0, f.size.1)) }))
}
/// shows this picture. `at`: a new place for it; None: it stays where it is
pub fn show(mut face: Face, at: Option<(f64, f64)>, size: (f64, f64), solid: f64) {
    PANEL.with_borrow_mut(|slot| {
        let new = slot.is_none();
        if new {
            *slot = make();
        }
        let Some(p) = slot else { return };
        // SAFETY: on the main thread, and the window lives
        unsafe {
            if let Some((x, y)) = at {
                let to = Rect { at: Point(x, top() - y - size.1), size: Point(size.0, size.1) };
                if to != p.frame() {
                    let _: () = msg_send![&*p.window, setFrame: to, display: false];
                }
            }
            p.paint(&mut face, size);
            let _: () = msg_send![&*p.window, setAlphaValue: solid];
            if new {
                let _: () = msg_send![&*p.window, orderFrontRegardless];
            }
        }
    });
}
pub fn close() {
    if let Some(p) = PANEL.with_borrow_mut(Option::take) {
        // SAFETY: on the main thread; it is let go right after
        unsafe {
            let _: () = msg_send![&*p.window, orderOut: std::ptr::null::<AnyObject>()];
            let _: () = msg_send![&*p.window, close];
        }
    }
}

#[cfg(debug_assertions)]
#[repr(C)]
struct Context([u8; 0]);
#[cfg(debug_assertions)]
#[repr(C)]
struct Image([u8; 0]);
// SAFETY: macOS's own names for these two
#[cfg(debug_assertions)]
unsafe impl objc2::encode::RefEncode for Context {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("CGContext", &[]));
}
// SAFETY: as above
#[cfg(debug_assertions)]
unsafe impl objc2::encode::RefEncode for Image {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("CGImage", &[]));
}
#[cfg(debug_assertions)]
extern "C" {
    fn CGContextScaleCTM(it: *mut c_void, x: f64, y: f64);
}
/// for developers of the launcher: what macOS says about it, and a picture of it as it is drawn (a .png)
#[cfg(debug_assertions)]
pub fn tell(file: Option<&std::path::Path>) -> String {
    PANEL.with_borrow(|p| {
        let Some(p) = p else { return "not there".into() };
        // SAFETY: on the main thread, and the window lives
        unsafe {
            let (w, v) = (&*p.window, &*p.view);
            let (style, level, spaces): (usize, isize, usize) = (msg_send![w, styleMask], msg_send![w, level], msg_send![w, collectionBehavior]);
            let (seen, key, panel, solid): (bool, bool, bool, f64) = (msg_send![w, isVisible], msg_send![w, canBecomeKeyWindow], msg_send![w, isKindOfClass: class!(NSPanel)], msg_send![w, alphaValue]);
            if let Some(file) = file {
                let (size, by) = (stands().unwrap_or_default().1, 2.0);
                let (wide, high) = ((size.0 * by) as usize, (size.1 * by) as usize);
                let space = CGColorSpaceCreateDeviceRGB();
                let context = CGBitmapContextCreate(std::ptr::null_mut(), wide, high, 8, 0, space, 2 << 12 | 6);
                CGContextScaleCTM(context, by, by);
                let layer: *mut AnyObject = msg_send![v, layer];
                let _: () = msg_send![layer, renderInContext: context.cast::<Context>()];
                let picture = CGBitmapContextCreateImage(context);
                let rep: *mut AnyObject = msg_send![class!(NSBitmapImageRep), alloc];
                let rep: *mut AnyObject = msg_send![rep, initWithCGImage: picture.cast::<Image>()];
                let nothing: *mut AnyObject = msg_send![class!(NSDictionary), dictionary];
                let data: *mut AnyObject = msg_send![rep, representationUsingType: 4usize, properties: nothing];
                let name = std::ffi::CString::new(file.to_string_lossy().as_bytes()).unwrap();
                let _: bool = msg_send![data, writeToFile: string(&name), atomically: true];
            }
            format!("style {style}, level {level}, spaces {spaces}, visible {seen}, takes the keyboard {key}, panel {panel}, solid {solid}, {:?}", stands())
        }
    })
}
