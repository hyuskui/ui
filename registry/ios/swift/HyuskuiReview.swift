// StoreKit's review prompt for registry/ios/review.rs.
//
// hyuskui_review_request asks StoreKit to show its rating prompt in the active window scene and
// returns whether there was one to ask in. StoreKit decides whether the prompt appears: at most
// three times in 365 days in an App Store build, every time in a development build, never in
// TestFlight. It never says whether it appeared or what the person chose.

import Foundation
import StoreKit
import UIKit

private func activeScene() -> UIWindowScene? {
    UIApplication.shared.connectedScenes
        .compactMap { $0 as? UIWindowScene }
        .first { $0.activationState == .foregroundActive }
}

@_cdecl("hyuskui_review_request")
public func hyuskui_review_request() -> Bool {
    guard let scene = activeScene() else { return false }
    // On the next turn of the main queue, so StoreKit never runs inside the GPUI event that asked.
    Task { @MainActor in
        if #available(iOS 16.0, *) {
            AppStore.requestReview(in: scene)
        } else {
            SKStoreReviewController.requestReview(in: scene)
        }
    }
    return true
}
