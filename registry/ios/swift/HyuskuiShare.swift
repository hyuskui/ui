// UIActivityViewController for registry/ios/share.rs.
//
// Rust opens the sheet with hyuskui_share_open, which returns a request id, then polls
// hyuskui_share_take(id) until the sheet closes and frees the answer with hyuskui_share_free.
// UIKit never calls into Rust. The sheet is presented on the next turn of the main queue, so UIKit
// never runs inside the GPUI event that asked for it.
//
// Answers: "shared\t<activity type>", "dismissed", or "error\t<message>".

import Foundation
import LinkPresentation
import UIKit

private let lock = NSLock()
private var nextId: Int32 = 1
private var answers: [Int32: String] = [:]

private func answer(_ id: Int32, _ text: String) {
    lock.lock()
    answers[id] = text
    lock.unlock()
}

/// One shared item that also gives Mail and other apps with a subject line their subject, and
/// gives a link the title the sheet's header shows above it.
private final class Item: NSObject, UIActivityItemSource {
    let value: Any
    let subject: String
    let title: String?

    init(_ value: Any, subject: String, title: String? = nil) {
        self.value = value
        self.subject = subject
        self.title = title
    }

    func activityViewControllerPlaceholderItem(_ controller: UIActivityViewController) -> Any {
        value
    }

    func activityViewController(
        _ controller: UIActivityViewController, itemForActivityType activityType: UIActivity.ActivityType?
    ) -> Any? {
        value
    }

    func activityViewController(
        _ controller: UIActivityViewController, subjectForActivityType activityType: UIActivity.ActivityType?
    ) -> String {
        subject
    }

    func activityViewControllerLinkMetadata(_ controller: UIActivityViewController) -> LPLinkMetadata? {
        guard let url = value as? URL else { return nil }
        let metadata = LPLinkMetadata()
        metadata.originalURL = url
        metadata.url = url
        metadata.title = title
        return metadata
    }
}

private func string(_ text: UnsafePointer<CChar>?) -> String? {
    guard let text else { return nil }
    let s = String(cString: text)
    return s.isEmpty ? nil : s
}

private func activeWindow() -> UIWindow? {
    let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
    let scene = scenes.first { $0.activationState == .foregroundActive } ?? scenes.first
    return scene?.windows.first { $0.isKeyWindow } ?? scene?.windows.first
}

/// The controller on top, which is the one that can present.
private func topController(_ window: UIWindow) -> UIViewController? {
    var top = window.rootViewController
    while let presented = top?.presentedViewController, !presented.isBeingDismissed {
        top = presented
    }
    return top
}

/// Opens the share sheet. `text`, `url` and `subject` may be null. The anchor is the Share button
/// in window points, for the popover on iPad; a zero-size anchor means the middle of the window.
@_cdecl("hyuskui_share_open")
public func hyuskui_share_open(
    _ text: UnsafePointer<CChar>?, _ url: UnsafePointer<CChar>?, _ subject: UnsafePointer<CChar>?,
    _ x: Double, _ y: Double, _ width: Double, _ height: Double
) -> Int32 {
    lock.lock()
    let id = nextId
    nextId += 1
    lock.unlock()

    let text = string(text)
    let link = string(url).flatMap { URL(string: $0) }
    let subject = string(subject) ?? ""
    var items: [Any] = []
    if let text { items.append(Item(text, subject: subject)) }
    if let link { items.append(Item(link, subject: subject, title: subject.isEmpty ? text : subject)) }
    if items.isEmpty, let raw = string(url) {
        // Not a URL UIKit can parse: share it as text rather than drop it.
        items.append(Item(raw, subject: subject))
    }

    DispatchQueue.main.async {
        guard let window = activeWindow(), let presenter = topController(window) else {
            answer(id, "error\tThere's no window to show the share sheet in.")
            return
        }
        let sheet = UIActivityViewController(activityItems: items, applicationActivities: nil)
        sheet.completionWithItemsHandler = { type, completed, _, error in
            if let error {
                answer(id, "error\t\(error.localizedDescription)")
            } else if completed {
                answer(id, "shared\t\(type?.rawValue ?? "")")
            } else {
                answer(id, "dismissed")
            }
        }
        // iPad shows the sheet as a popover, which must point at something or UIKit raises.
        if let popover = sheet.popoverPresentationController, let view = presenter.view {
            var anchor = CGRect(x: x, y: y, width: width, height: height)
            if anchor.isEmpty {
                anchor = CGRect(x: window.bounds.midX, y: window.bounds.midY, width: 1, height: 1)
                popover.permittedArrowDirections = []
            }
            popover.sourceView = view
            popover.sourceRect = window.convert(anchor, to: view)
        }
        presenter.present(sheet, animated: true)
    }
    return id
}

@_cdecl("hyuskui_share_take")
public func hyuskui_share_take(_ id: Int32) -> UnsafeMutablePointer<CChar>? {
    lock.lock()
    let text = answers.removeValue(forKey: id)
    lock.unlock()
    guard let text else { return nil }
    return strdup(text)
}

@_cdecl("hyuskui_share_free")
public func hyuskui_share_free(_ text: UnsafeMutablePointer<CChar>?) {
    free(text)
}
