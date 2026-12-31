//! macOS's own points and rectangles, and a word as macOS takes it: for the parts that talk to its windows.

use objc2::encode::{Encode, Encoding};
use objc2::{class, msg_send, runtime::AnyObject};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point(pub f64, pub f64);
/// its corner at the bottom left, and how wide and high it is
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub at: Point,
    pub size: Point,
}
impl From<[f64; 4]> for Rect {
    fn from([x, y, wide, high]: [f64; 4]) -> Rect {
        Rect { at: Point(x, y), size: Point(wide, high) }
    }
}
impl From<Rect> for [f64; 4] {
    fn from(r: Rect) -> [f64; 4] {
        [r.at.0, r.at.1, r.size.0, r.size.1]
    }
}
// SAFETY: the same numbers in the same order as macOS's own CGPoint and CGRect
unsafe impl Encode for Point {
    const ENCODING: Encoding = Encoding::Struct("CGPoint", &[Encoding::Double, Encoding::Double]);
}
// SAFETY: as above
unsafe impl Encode for Rect {
    const ENCODING: Encoding = Encoding::Struct("CGRect", &[Point::ENCODING, Encoding::Struct("CGSize", &[Encoding::Double, Encoding::Double])]);
}

/// a word for macOS. It lives until the pool around it is emptied: call it inside of an `autoreleasepool`, or on the main thread
pub fn word(text: &str) -> *mut AnyObject {
    let text = std::ffi::CString::new(text.replace('\0', "")).unwrap_or_default();
    // SAFETY: the text ends with a zero, and macOS copies it
    unsafe { msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()] }
}

/// puts a file or a folder into the Trash, where the player can take it out again
pub fn to_trash(path: &std::path::Path) -> bool {
    objc2::rc::autoreleasepool(|_| {
        let none = std::ptr::null_mut::<*mut AnyObject>();
        // SAFETY: plain calls of Foundation with things that live until the end of this block; both answers may be left out
        unsafe {
            let files: *mut AnyObject = msg_send![class!(NSFileManager), defaultManager];
            let url: *mut AnyObject = msg_send![class!(NSURL), fileURLWithPath: word(&path.to_string_lossy())];
            files.as_ref().is_some_and(|f| msg_send![f, trashItemAtURL: url, resultingItemURL: none, error: none])
        }
    })
}
