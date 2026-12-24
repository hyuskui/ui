// Notifications for registry/ios/push.rs: UNUserNotificationCenter for permission, local
// notifications, foreground delivery and taps, and the app delegate's remote notification
// callbacks for the APNs device token.
//
// Everything that happens here becomes a JSON event in a queue. Swift calls the wake function Rust
// handed to hyuskui_push_start on the main thread; Rust then takes the queue with
// hyuskui_push_take on GPUI's thread and frees it with hyuskui_push_free. Nothing else calls Rust.

import Foundation
import ObjectiveC
import UIKit
import UserNotifications

private var events: [String] = []
private var wake: (@convention(c) () -> Void)?
private var delegate: PushDelegate?
private var observing = false
/// Until the app first becomes active, a tap is the one that launched it.
private var launching = true
private var patched = false
/// UIKit lets go of the delegate it made when the delegate is set again; this keeps it alive.
private var appDelegateKeeper: UIApplicationDelegate?
private var nextRequest: Int32 = 1

private func emit(_ event: [String: Any]) {
    let send = {
        guard let data = try? JSONSerialization.data(withJSONObject: event),
              let text = String(data: data, encoding: .utf8) else { return }
        events.append(text)
        wake?()
    }
    if Thread.isMainThread { send() } else { DispatchQueue.main.async(execute: send) }
}

/// A payload value as text: strings as they are, anything else as JSON.
private func text(_ value: Any) -> String {
    if let s = value as? String { return s }
    if let n = value as? NSNumber {
        if CFGetTypeID(n) == CFBooleanGetTypeID() { return n.boolValue ? "true" : "false" }
        return n.stringValue
    }
    if JSONSerialization.isValidJSONObject(value),
       let data = try? JSONSerialization.data(withJSONObject: value),
       let s = String(data: data, encoding: .utf8) {
        return s
    }
    return "\(value)"
}

private func describe(_ notification: UNNotification) -> [String: Any] {
    let request = notification.request
    var data: [String: String] = [:]
    for (key, value) in request.content.userInfo {
        guard let key = key as? String, key != "aps" else { continue }
        data[key] = text(value)
    }
    return [
        "id": request.identifier,
        "title": request.content.title,
        "body": request.content.body,
        "data": data,
        "remote": request.trigger is UNPushNotificationTrigger,
    ]
}

private func status(_ settings: UNNotificationSettings) -> String {
    switch settings.authorizationStatus {
    case .authorized, .ephemeral: return "granted"
    case .provisional: return "provisional"
    case .denied: return "denied"
    case .notDetermined: return "not_determined"
    @unknown default: return "denied"
    }
}

private final class PushDelegate: NSObject, UNUserNotificationCenterDelegate {
    /// One policy on both platforms: a notification that arrives in the foreground shows as a
    /// banner and reaches on_notification.
    func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        willPresent notification: UNNotification,
        withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void
    ) {
        emit(["type": "received", "notification": describe(notification)])
        completionHandler([.banner, .list, .sound, .badge])
    }

    func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        didReceive response: UNNotificationResponse,
        withCompletionHandler completionHandler: @escaping () -> Void
    ) {
        if response.actionIdentifier == UNNotificationDefaultActionIdentifier {
            emit(["type": "tapped", "launched": launching, "notification": describe(response.notification)])
        }
        completionHandler()
    }
}

/// Becomes the notification center's delegate. Apple asks for this before launch finishes, or the
/// tap that launched the app is never told.
private func setUp() {
    if delegate != nil { return }
    let d = PushDelegate()
    delegate = d
    UNUserNotificationCenter.current().delegate = d
    NotificationCenter.default.addObserver(
        forName: UIApplication.didBecomeActiveNotification, object: nil, queue: .main
    ) { _ in launching = false }
}

/// Called before UIApplicationMain: sets up as soon as launch finishes.
@_cdecl("hyuskui_push_install")
public func hyuskui_push_install() {
    if observing { return }
    observing = true
    NotificationCenter.default.addObserver(
        forName: UIApplication.didFinishLaunchingNotification, object: nil, queue: .main
    ) { _ in setUp() }
}

/// Called once GPUI runs, with the function that tells Rust there are events to take.
@_cdecl("hyuskui_push_start")
public func hyuskui_push_start(_ callback: @convention(c) () -> Void) {
    wake = callback
    setUp()
    if !events.isEmpty { callback() }
}

/// The events waiting for Rust as a JSON array, or nil when there are none.
@_cdecl("hyuskui_push_take")
public func hyuskui_push_take() -> UnsafeMutablePointer<CChar>? {
    if events.isEmpty { return nil }
    let text = "[" + events.joined(separator: ",") + "]"
    events.removeAll()
    return strdup(text)
}

@_cdecl("hyuskui_push_free")
public func hyuskui_push_free(_ text: UnsafeMutablePointer<CChar>?) {
    free(text)
}

/// Reports the permission as {"type": "permission", "request": id, "status": ...}, asking first
/// when `prompt` is set.
@_cdecl("hyuskui_push_permission")
public func hyuskui_push_permission(_ prompt: Bool, _ provisional: Bool) -> Int32 {
    let id = nextRequest
    nextRequest += 1
    let center = UNUserNotificationCenter.current()
    let report = {
        center.getNotificationSettings { settings in
            emit(["type": "permission", "request": id, "status": status(settings)])
        }
    }
    if prompt {
        var options: UNAuthorizationOptions = [.alert, .sound, .badge]
        if provisional { options.insert(.provisional) }
        center.requestAuthorization(options: options) { _, _ in report() }
    } else {
        report()
    }
    return id
}

/// The app delegate is GPUI's and has no remote notification callbacks; add them to its class.
/// UIKit reads which callbacks a delegate has when it is set, so set it again afterwards.
private func patchAppDelegate(_ app: UIApplication) {
    if patched { return }
    patched = true
    guard let appDelegate = app.delegate, let cls = object_getClass(appDelegate) else { return }
    let token: @convention(block) (AnyObject, UIApplication, Data) -> Void = { _, _, token in
        emit(["type": "token", "value": token.map { String(format: "%02x", $0) }.joined()])
    }
    let failed: @convention(block) (AnyObject, UIApplication, NSError) -> Void = { _, _, error in
        // 3000: no aps-environment entitlement; 3010: a Simulator that can't register.
        let unavailable = error.domain == NSCocoaErrorDomain && (error.code == 3000 || error.code == 3010)
        emit(["type": "register_failed", "error": error.localizedDescription, "unavailable": unavailable])
    }
    let added = [
        class_addMethod(
            cls, NSSelectorFromString("application:didRegisterForRemoteNotificationsWithDeviceToken:"),
            imp_implementationWithBlock(token), "v@:@@"),
        class_addMethod(
            cls, NSSelectorFromString("application:didFailToRegisterForRemoteNotificationsWithError:"),
            imp_implementationWithBlock(failed), "v@:@@"),
    ]
    if added.contains(false) {
        NSLog("HyuskuiPush: the app delegate already handles remote notification registration; its callbacks win")
    }
    appDelegateKeeper = appDelegate
    app.delegate = nil
    app.delegate = appDelegate
}

/// Asks APNs for a device token: {"type": "token"} or {"type": "register_failed"} follows.
@_cdecl("hyuskui_push_register")
public func hyuskui_push_register() {
    DispatchQueue.main.async {
        let app = UIApplication.shared
        patchAppDelegate(app)
        app.registerForRemoteNotifications()
    }
}

/// Schedules {"id", "title", "body", "delay", "data"}; answers {"type": "scheduled", "request",
/// "error"?}.
@_cdecl("hyuskui_push_schedule")
public func hyuskui_push_schedule(_ json: UnsafePointer<CChar>) -> Int32 {
    let id = nextRequest
    nextRequest += 1
    guard let data = String(cString: json).data(using: .utf8),
          let spec = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any],
          let identifier = spec["id"] as? String else {
        emit(["type": "scheduled", "request": id, "error": "The notification couldn't be read."])
        return id
    }
    let content = UNMutableNotificationContent()
    content.title = spec["title"] as? String ?? ""
    content.body = spec["body"] as? String ?? ""
    content.sound = .default
    content.userInfo = spec["data"] as? [String: String] ?? [:]
    let delay = max(spec["delay"] as? Double ?? 1, 1)
    let trigger = UNTimeIntervalNotificationTrigger(timeInterval: delay, repeats: false)
    let request = UNNotificationRequest(identifier: identifier, content: content, trigger: trigger)
    UNUserNotificationCenter.current().add(request) { error in
        var answer: [String: Any] = ["type": "scheduled", "request": id]
        if let error { answer["error"] = error.localizedDescription }
        emit(answer)
    }
    return id
}

@_cdecl("hyuskui_push_cancel")
public func hyuskui_push_cancel(_ id: UnsafePointer<CChar>) {
    let identifier = String(cString: id)
    let center = UNUserNotificationCenter.current()
    center.removePendingNotificationRequests(withIdentifiers: [identifier])
    center.removeDeliveredNotifications(withIdentifiers: [identifier])
}

@_cdecl("hyuskui_push_open_settings")
public func hyuskui_push_open_settings() {
    DispatchQueue.main.async {
        var link = UIApplication.openSettingsURLString
        if #available(iOS 16.0, *) { link = UIApplication.openNotificationSettingsURLString }
        if let url = URL(string: link) { UIApplication.shared.open(url) }
    }
}
