// UIKit's feedback generators for registry/ios/haptics.rs.
//
// Rust calls hyuskui_haptics_play(kind, style) and returns at once; nothing comes back. kind 0 is
// an impact (style 0 light, 1 medium, 2 heavy, 3 soft, 4 rigid), 1 a selection change, 2 a
// notification (style 0 success, 1 warning, 2 error). Devices without a Taptic Engine, and people
// who turned System Haptics off, feel nothing.

import Foundation
import UIKit

private var impacts: [Int32: UIImpactFeedbackGenerator] = [:]
private var selection: UISelectionFeedbackGenerator?
private var notification: UINotificationFeedbackGenerator?

private func impactStyle(_ style: Int32) -> UIImpactFeedbackGenerator.FeedbackStyle {
    switch style {
    case 1: return .medium
    case 2: return .heavy
    case 3: return .soft
    case 4: return .rigid
    default: return .light
    }
}

private func notificationType(_ style: Int32) -> UINotificationFeedbackGenerator.FeedbackType {
    switch style {
    case 1: return .warning
    case 2: return .error
    default: return .success
    }
}

/// Plays on the main thread, keeping one generator of each kind so the engine stays warm between
/// taps; prepare() readies it for the next one.
private func play(_ kind: Int32, _ style: Int32) {
    switch kind {
    case 0:
        let generator = impacts[style] ?? UIImpactFeedbackGenerator(style: impactStyle(style))
        impacts[style] = generator
        generator.impactOccurred()
        generator.prepare()
    case 1:
        let generator = selection ?? UISelectionFeedbackGenerator()
        selection = generator
        generator.selectionChanged()
        generator.prepare()
    case 2:
        let generator = notification ?? UINotificationFeedbackGenerator()
        notification = generator
        generator.notificationOccurred(notificationType(style))
        generator.prepare()
    default:
        break
    }
}

@_cdecl("hyuskui_haptics_play")
public func hyuskui_haptics_play(_ kind: Int32, _ style: Int32) {
    if Thread.isMainThread {
        play(kind, style)
    } else {
        DispatchQueue.main.async { play(kind, style) }
    }
}
