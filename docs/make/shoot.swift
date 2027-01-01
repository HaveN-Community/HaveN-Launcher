// Opens the drawn desktop in the web view the launcher uses too, and saves one picture a name: swift shoot.swift <folder> <name> ...
import WebKit
final class Shot: NSObject {
  let view: WKWebView, window: NSWindow, name: String, done: () -> Void
  init(_ name: String, _ done: @escaping () -> Void) {
    let size = NSRect(x: 0, y: 0, width: 1600, height: 1000)
    let fresh = WKWebViewConfiguration(); fresh.websiteDataStore = .nonPersistent()                        // (it kept an old style sheet and showed a page that was long changed)
    view = WKWebView(frame: size, configuration: fresh); window = NSWindow(contentRect: size, styleMask: .borderless, backing: .buffered, defer: false)
    self.name = name; self.done = done; super.init()
    window.contentView = view; window.setFrameOrigin(NSPoint(x: -9000, y: -9000))
    view.load(URLRequest(url: URL(string: "http://localhost:8473/docs/make/desktop.html#\(name)")!, cachePolicy: .reloadIgnoringLocalAndRemoteCacheData)); look(60)
  }
  func look(_ tries: Int) {
    DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { [self] in
      view.evaluateJavaScript("document.title") { [self] title, _ in
        if title as? String == "ready" || tries == 0 { snap() } else { look(tries - 1) }
      }
    }
  }
  func snap() {
    let how = WKSnapshotConfiguration(); how.snapshotWidth = 1200
    view.takeSnapshot(with: how) { [self] image, problem in
      if let tiff = image?.tiffRepresentation, let map = NSBitmapImageRep(data: tiff), let png = map.representation(using: .png, properties: [:]) {
        try! png.write(to: URL(fileURLWithPath: CommandLine.arguments[1] + "/" + name + ".png")); print(name, map.pixelsWide, map.pixelsHigh)
      } else { print(name, "failed", problem as Any) }
      done()
    }
  }
}
NSApplication.shared.setActivationPolicy(.prohibited)
var left = Array(CommandLine.arguments.dropFirst(2)), now: Shot?
func next() { if left.isEmpty { exit(0) }; now = Shot(left.removeFirst(), next) }
next(); NSApplication.shared.run()
