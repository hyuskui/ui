// StoreKit 2 for registry/ios/storekit.rs.
//
// Rust starts a request with one of the hyuskui_storekit_* functions, which returns a request id,
// then polls hyuskui_storekit_take(id) until the answer arrives and frees it with
// hyuskui_storekit_free. StoreKit runs on Swift's own tasks and never calls into Rust.
//
// Answers are lines: the first is a status ("ok", "purchased", "pending", "cancelled" or
// "error"), then one line per record with tab-separated fields.

import Foundation
import StoreKit
import UIKit

private let lock = NSLock()
private var nextId: Int32 = 1
private var answers: [Int32: String] = [:]
private var loaded: [String: Product] = [:]
private var updates: Task<Void, Never>?

private func newRequest() -> Int32 {
    lock.lock()
    defer { lock.unlock() }
    let id = nextId
    nextId += 1
    return id
}

private func answer(_ id: Int32, _ text: String) {
    lock.lock()
    answers[id] = text
    lock.unlock()
}

private func clean(_ s: String) -> String {
    s.replacingOccurrences(of: "\t", with: " ").replacingOccurrences(of: "\n", with: " ")
}

private func join(_ fields: [String]) -> String {
    fields.map(clean).joined(separator: "\t")
}

private func failure(_ kind: String, _ error: Error) -> String {
    "error\n" + join([kind, error.localizedDescription]) + "\n"
}

/// Finishes transactions that arrive outside a purchase: renewals, Ask to Buy approvals and
/// purchases made on another device. Apple asks apps to listen from launch.
private func listenForUpdates() {
    lock.lock()
    defer { lock.unlock() }
    if updates != nil { return }
    updates = Task.detached {
        for await result in Transaction.updates {
            // A consumable finished here would be paid for and never delivered, since nothing
            // tells the app about it; leave those unfinished. This store sells subscriptions and
            // one-time unlocks, which entitlements pick up.
            if case .verified(let transaction) = result, transaction.productType != .consumable {
                await transaction.finish()
            }
        }
    }
}

/// ISO 8601, as Play reports it, so Rust reads both stores the same way.
private func period(_ p: Product.SubscriptionPeriod?) -> String {
    guard let p else { return "" }
    switch p.unit {
    case .day: return "P\(p.value)D"
    case .week: return "P\(p.value)W"
    case .month: return "P\(p.value)M"
    case .year: return "P\(p.value)Y"
    @unknown default: return ""
    }
}

private func record(_ t: Transaction) -> String {
    join([t.productID, String(t.id)])
}

@_cdecl("hyuskui_storekit_take")
public func hyuskui_storekit_take(_ id: Int32) -> UnsafeMutablePointer<CChar>? {
    lock.lock()
    let text = answers.removeValue(forKey: id)
    lock.unlock()
    guard let text else { return nil }
    return strdup(text)
}

@_cdecl("hyuskui_storekit_free")
public func hyuskui_storekit_free(_ text: UnsafeMutablePointer<CChar>?) {
    free(text)
}

/// Looks up products by id. `ids` is newline-separated.
@_cdecl("hyuskui_storekit_products")
public func hyuskui_storekit_products(_ ids: UnsafePointer<CChar>) -> Int32 {
    let id = newRequest()
    let wanted = String(cString: ids).split(separator: "\n").map(String.init)
    listenForUpdates()
    Task.detached {
        do {
            let products = try await Product.products(for: wanted)
            var out = "ok\n"
            lock.lock()
            for p in products { loaded[p.id] = p }
            lock.unlock()
            for p in products {
                // price is a Decimal in the buyer's currency.
                let micros = NSDecimalNumber(decimal: p.price * 1_000_000).int64Value
                out += join([
                    p.id, p.displayName, p.displayPrice, String(micros),
                    p.priceFormatStyle.currencyCode, period(p.subscription?.subscriptionPeriod), "",
                ]) + "\n"
            }
            answer(id, out)
        } catch {
            answer(id, failure("failed", error))
        }
    }
    return id
}

/// Shows Apple's purchase sheet for a product returned by hyuskui_storekit_products.
@_cdecl("hyuskui_storekit_purchase")
public func hyuskui_storekit_purchase(_ productId: UnsafePointer<CChar>) -> Int32 {
    let id = newRequest()
    let wanted = String(cString: productId)
    Task.detached {
        lock.lock()
        let product = loaded[wanted]
        lock.unlock()
        guard let product else {
            answer(id, "error\n" + join(["failed", "Load the product before buying it."]) + "\n")
            return
        }
        do {
            let result: Product.PurchaseResult
            if #available(iOS 17.0, *), let scene = await activeScene() {
                result = try await product.purchase(confirmIn: scene)
            } else {
                result = try await product.purchase()
            }
            switch result {
            case .success(.verified(let transaction)):
                await transaction.finish()
                answer(id, "purchased\n" + record(transaction) + "\n")
            case .success(.unverified(_, let error)):
                // StoreKit couldn't verify Apple's signature on the receipt; don't unlock anything.
                answer(id, failure("unverified", error))
            case .pending:
                answer(id, "pending\n")
            case .userCancelled:
                answer(id, "cancelled\n")
            @unknown default:
                answer(id, "cancelled\n")
            }
        } catch StoreKitError.notAvailableInStorefront {
            answer(id, "error\n" + join(["unavailable", "This plan isn't sold in your country."]) + "\n")
        } catch {
            answer(id, failure("failed", error))
        }
    }
    return id
}

@MainActor
private func activeScene() -> UIWindowScene? {
    UIApplication.shared.connectedScenes
        .compactMap { $0 as? UIWindowScene }
        .first { $0.activationState == .foregroundActive }
}

/// Everything the buyer is entitled to now. `sync` first asks the App Store to bring this device up
/// to date, which can show a sign-in sheet; Apple wants that only on a tap of Restore Purchases.
@_cdecl("hyuskui_storekit_restore")
public func hyuskui_storekit_restore(_ sync: Bool) -> Int32 {
    let id = newRequest()
    listenForUpdates()
    Task.detached {
        do {
            if sync { try await AppStore.sync() }
            var out = "ok\n"
            for await result in Transaction.currentEntitlements {
                if case .verified(let transaction) = result, transaction.revocationDate == nil {
                    out += record(transaction) + "\n"
                }
            }
            answer(id, out)
        } catch StoreKitError.userCancelled {
            answer(id, "cancelled\n")
        } catch {
            answer(id, failure("failed", error))
        }
    }
    return id
}

/// Opens Apple's sheet for managing and canceling subscriptions.
@_cdecl("hyuskui_storekit_manage")
public func hyuskui_storekit_manage() {
    Task { @MainActor in
        if let scene = activeScene() {
            try? await AppStore.showManageSubscriptions(in: scene)
        }
    }
}
