// Keychain Services and LocalAuthentication for registry/ios/keychain.rs.
//
// Rust starts a request with one of the hyuskui_keychain_* functions, which returns a request id,
// then polls hyuskui_keychain_take(id) until the answer arrives and frees it with
// hyuskui_keychain_free. Keychain calls run on a background queue (a protected read can wait on
// Face ID) and never call into Rust. Values travel as bytes with a length, never as C strings, so
// any byte survives; answers are zeroed when freed and dropped if Rust stops waiting.
//
// Status codes, shared with keychain.rs: 0 ok, 1 not found, 2 cancelled, 3 not recognized,
// 4 locked out, 5 not enrolled, 6 not available, 7 passcode not set, 8 invalidated, 9 storage
// error (the bytes are its message).

import Foundation
import LocalAuthentication
import Security

private let lock = NSLock()
private var nextId: Int32 = 1
/// Answers waiting for Rust, in buffers of their own so they can be zeroed for certain (an Array
/// or Data would copy on write and zero the copy).
private var answers: [Int32: (Int32, UnsafeMutableBufferPointer<UInt8>?)] = [:]
/// Requests Rust stopped waiting for; their answers are thrown away on arrival.
private var forgotten = Set<Int32>()
private let queue = DispatchQueue(label: "dev.hyuskui.keychain")

private let OK: Int32 = 0
private let NOT_FOUND: Int32 = 1
private let CANCELLED: Int32 = 2
private let FAILED: Int32 = 3
private let LOCKED_OUT: Int32 = 4
private let NOT_ENROLLED: Int32 = 5
private let NOT_AVAILABLE: Int32 = 6
private let PASSCODE_NOT_SET: Int32 = 7
private let INVALIDATED: Int32 = 8
private let STORAGE: Int32 = 9

/// Protection, as keychain.rs sends it.
private let PROTECT_NONE: Int32 = 0
private let PROTECT_BIOMETRICS: Int32 = 1
private let PROTECT_PRESENCE: Int32 = 2

/// The app's own service, so items never mix with another library's in the same app.
private let service = (Bundle.main.bundleIdentifier ?? "app") + ".hyuskui.secure"
/// Unprotected markers that remember which items are protected, and how. A protected item that is
/// missing while its marker is there was invalidated by a change to Face ID or Touch ID.
private let markers = service + ".protection"

private func newRequest() -> Int32 {
    lock.lock()
    defer { lock.unlock() }
    let id = nextId
    nextId += 1
    return id
}

private func answer(_ id: Int32, _ status: Int32, _ bytes: UnsafeRawBufferPointer = UnsafeRawBufferPointer(start: nil, count: 0)) {
    var buffer: UnsafeMutableBufferPointer<UInt8>?
    if bytes.count > 0 {
        let out = UnsafeMutableBufferPointer<UInt8>.allocate(capacity: bytes.count)
        _ = out.initialize(from: bytes)
        buffer = out
    }
    lock.lock()
    defer { lock.unlock() }
    if forgotten.remove(id) != nil { return wipe(buffer) }
    answers[id] = (status, buffer)
}

private func answer(_ id: Int32, _ status: Int32, _ bytes: [UInt8]) {
    bytes.withUnsafeBytes { answer(id, status, $0) }
}

private func wipe(_ buffer: UnsafeMutableBufferPointer<UInt8>?) {
    guard let buffer else { return }
    buffer.update(repeating: 0)
    buffer.deallocate()
}

private func storage(_ id: Int32, _ what: String, _ status: OSStatus) {
    let detail = (SecCopyErrorMessageString(status, nil) as String?) ?? "OSStatus \(status)"
    answer(id, STORAGE, Array("\(what): \(detail)".utf8))
}

private func string(_ s: UnsafePointer<CChar>) -> String {
    String(cString: s)
}

/// Turns what LocalAuthentication said into a status code.
private func status(_ error: Error?) -> Int32 {
    guard let error = error as? LAError else { return FAILED }
    switch error.code {
    case .userCancel, .systemCancel, .appCancel, .userFallback: return CANCELLED
    case .authenticationFailed: return FAILED
    case .biometryLockout: return LOCKED_OUT
    case .biometryNotEnrolled: return NOT_ENROLLED
    case .passcodeNotSet: return PASSCODE_NOT_SET
    case .biometryNotAvailable, .notInteractive: return NOT_AVAILABLE
    case .invalidContext: return CANCELLED
    default: return FAILED
    }
}

private func accessibility(_ accessible: Int32) -> CFString {
    accessible == 1 ? kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly : kSecAttrAccessibleWhenUnlockedThisDeviceOnly
}

/// Protected items are WhenPasscodeSetThisDeviceOnly whatever `accessible` says: a prompt only
/// shows on an unlocked device anyway, and iOS deletes these items when the passcode is turned
/// off, so turning it off can't leave a protected secret behind.
private func accessControl(_ protection: Int32) -> SecAccessControl? {
    let flags: SecAccessControlCreateFlags = protection == PROTECT_BIOMETRICS ? .biometryCurrentSet : .userPresence
    return SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleWhenPasscodeSetThisDeviceOnly, flags, nil)
}

private func base(_ service: String, _ key: String) -> [CFString: Any] {
    [kSecClass: kSecClassGenericPassword, kSecAttrService: service, kSecAttrAccount: key]
}

/// The protection and accessibility recorded for `key`, if it's protected.
private func marker(_ key: String) -> (Int32, Int32)? {
    var query = base(markers, key)
    query[kSecReturnData] = true
    var out: CFTypeRef?
    guard SecItemCopyMatching(query as CFDictionary, &out) == errSecSuccess, let data = out as? Data, data.count == 2
    else { return nil }
    return (Int32(data[0]), Int32(data[1]))
}

/// Whether the device can protect an item this way now, so a write that would fail doesn't first
/// delete the value it replaces.
private func canProtect(_ protection: Int32) -> Int32 {
    let context = LAContext()
    var error: NSError?
    let policy: LAPolicy =
        protection == PROTECT_BIOMETRICS ? .deviceOwnerAuthenticationWithBiometrics : .deviceOwnerAuthentication
    if context.canEvaluatePolicy(policy, error: &error) { return OK }
    // Locked out still lets the item be stored; it's only reading that needs the match.
    if let code = (error as? LAError)?.code, code == .biometryLockout { return OK }
    return status(error)
}

@_cdecl("hyuskui_keychain_take")
public func hyuskui_keychain_take(
    _ id: Int32, _ outStatus: UnsafeMutablePointer<Int32>, _ outBytes: UnsafeMutablePointer<UnsafeMutablePointer<UInt8>?>,
    _ outLen: UnsafeMutablePointer<Int>
) -> Bool {
    lock.lock()
    let taken = answers.removeValue(forKey: id)
    lock.unlock()
    guard let (code, buffer) = taken else { return false }
    // Rust gets the buffer itself and gives it back to hyuskui_keychain_free.
    outStatus.pointee = code
    outLen.pointee = buffer?.count ?? 0
    outBytes.pointee = buffer?.baseAddress
    return true
}

/// Zeroes and frees bytes handed out by hyuskui_keychain_take.
@_cdecl("hyuskui_keychain_free")
public func hyuskui_keychain_free(_ bytes: UnsafeMutablePointer<UInt8>?, _ len: Int) {
    guard let bytes else { return }
    bytes.update(repeating: 0, count: len)
    bytes.deallocate()
}

/// Rust stopped waiting for `id`: drop its answer now, or when it comes.
@_cdecl("hyuskui_keychain_forget")
public func hyuskui_keychain_forget(_ id: Int32) {
    lock.lock()
    defer { lock.unlock() }
    if let taken = answers.removeValue(forKey: id) {
        wipe(taken.1)
    } else {
        forgotten.insert(id)
    }
}

/// What the device can authenticate with: 0 none, 1 passcode only, then 10 + kind when ready,
/// 20 + kind when not enrolled and 30 + kind when locked out, where kind is 1 Face ID, 2 Touch
/// ID, 3 Optic ID.
@_cdecl("hyuskui_keychain_availability")
public func hyuskui_keychain_availability() -> Int32 {
    let context = LAContext()
    var error: NSError?
    let ready = context.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &error)
    // biometryType is only filled in once canEvaluatePolicy has run.
    var kind: Int32 = 0
    switch context.biometryType {
    case .faceID: kind = 1
    case .touchID: kind = 2
    default:
        if #available(iOS 17.0, *), context.biometryType == .opticID { kind = 3 }
    }
    let passcode = LAContext().canEvaluatePolicy(.deviceOwnerAuthentication, error: nil)
    if ready, kind != 0 { return 10 + kind }
    if kind != 0, let code = (error as? LAError)?.code {
        if code == .biometryLockout { return 30 + kind }
        if code == .biometryNotEnrolled { return 20 + kind }
    }
    return passcode ? 1 : 0
}

/// Shows Face ID, Touch ID or (with `policy` 1) the passcode, with `reason` under the app's name.
@_cdecl("hyuskui_keychain_authenticate")
public func hyuskui_keychain_authenticate(_ reason: UnsafePointer<CChar>, _ policy: Int32) -> Int32 {
    let id = newRequest()
    let reason = string(reason)
    let context = LAContext()
    // Biometrics only: no "Enter Password" button after a miss.
    if policy == 0 { context.localizedFallbackTitle = "" }
    let laPolicy: LAPolicy = policy == 0 ? .deviceOwnerAuthenticationWithBiometrics : .deviceOwnerAuthentication
    // The reply holds the context: freeing it would cancel the evaluation.
    context.evaluatePolicy(laPolicy, localizedReason: reason) { ok, error in
        withExtendedLifetime(context) { answer(id, ok ? OK : status(error)) }
    }
    return id
}

/// Stores `len` bytes under `key`, replacing what was there. `protection` 0 none, 1 biometrics
/// (current set), 2 biometrics or passcode; `accessible` 0 when unlocked, 1 after first unlock.
@_cdecl("hyuskui_keychain_set")
public func hyuskui_keychain_set(
    _ key: UnsafePointer<CChar>, _ bytes: UnsafePointer<UInt8>?, _ len: Int, _ protection: Int32, _ accessible: Int32
) -> Int32 {
    let id = newRequest()
    let key = string(key)
    // A copy of our own, zeroed once stored. The Data below only points at it.
    nonisolated(unsafe) let value = UnsafeMutableRawBufferPointer.allocate(byteCount: max(len, 1), alignment: 1)
    if let bytes, len > 0 { value.copyMemory(from: UnsafeRawBufferPointer(start: bytes, count: len)) }
    queue.async {
        defer {
            value.initializeMemory(as: UInt8.self, repeating: 0)
            value.deallocate()
        }
        // Points at our buffer without copying it, so zeroing the buffer zeroes the only copy.
        let data = CFDataCreateWithBytesNoCopy(nil, value.baseAddress!.assumingMemoryBound(to: UInt8.self), len, kCFAllocatorNull)!
        if protection != PROTECT_NONE {
            let can = canProtect(protection)
            if can != OK { return answer(id, can) }
        }
        var item = base(service, key)
        if protection == PROTECT_NONE && marker(key) == nil {
            // Unprotected over unprotected: update in place, so a failed write keeps the old value.
            let changes: [CFString: Any] = [kSecValueData: data, kSecAttrAccessible: accessibility(accessible)]
            let updated = SecItemUpdate(item as CFDictionary, changes as CFDictionary)
            if updated == errSecSuccess { return answer(id, OK) }
            if updated != errSecItemNotFound { return storage(id, "Couldn't save the item", updated) }
        }
        // Anything else is replaced: delete, then add. Access control can't be changed in place.
        var status = SecItemDelete(item as CFDictionary)
        if status != errSecSuccess && status != errSecItemNotFound {
            return storage(id, "Couldn't replace the saved item", status)
        }
        SecItemDelete(base(markers, key) as CFDictionary)
        if protection != PROTECT_NONE {
            // The marker goes in first: if the app dies before the item is added, the next read
            // finds a marker without an item, reports Invalidated and cleans up.
            var mark = base(markers, key)
            mark[kSecValueData] = Data([UInt8(protection), UInt8(accessible)])
            mark[kSecAttrAccessible] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
            status = SecItemAdd(mark as CFDictionary, nil)
            guard status == errSecSuccess else { return storage(id, "Couldn't save the item", status) }
        }
        item[kSecValueData] = data
        if protection == PROTECT_NONE {
            item[kSecAttrAccessible] = accessibility(accessible)
        } else {
            // Access control carries the accessibility too; setting both is an error.
            guard let access = accessControl(protection) else {
                SecItemDelete(base(markers, key) as CFDictionary)
                return answer(id, NOT_AVAILABLE, Array("This device can't protect items this way.".utf8))
            }
            item[kSecAttrAccessControl] = access
        }
        status = SecItemAdd(item as CFDictionary, nil)
        guard status == errSecSuccess else {
            SecItemDelete(base(markers, key) as CFDictionary)
            return storage(id, "Couldn't save the item", status)
        }
        answer(id, OK)
    }
    return id
}

/// Reads `key`. A protected item shows Face ID, Touch ID or the passcode with `reason` first; the
/// Keychain only releases it once the Secure Enclave has seen the match.
@_cdecl("hyuskui_keychain_get")
public func hyuskui_keychain_get(_ key: UnsafePointer<CChar>, _ reason: UnsafePointer<CChar>) -> Int32 {
    let id = newRequest()
    let key = string(key)
    let reason = string(reason)
    queue.async {
        let context = LAContext()
        let mark = marker(key)
        if let (protection, _) = mark {
            // The marker outlived its item: iOS dropped it when Face ID or Touch ID changed, or
            // when the passcode was turned off. Say so before asking for a match that can't help.
            if itemMissing(key) { return invalidate(id, key) }
            if protection == PROTECT_BIOMETRICS { context.localizedFallbackTitle = "" }
            // Authenticate on this context first, with the policy matching the item's access
            // control: the person sees the prompt now, and failures come back as
            // LocalAuthentication errors (locked out, not enrolled) rather than bare OSStatus
            // codes. This is not the gate. The Keychain checks the item's own access control
            // against this context's credential when reading below, and refuses the item if
            // the match didn't happen or doesn't satisfy it (evaluateAccessControl would tie the
            // two even closer, but the Simulator doesn't support it).
            let policy: LAPolicy =
                protection == PROTECT_BIOMETRICS ? .deviceOwnerAuthenticationWithBiometrics : .deviceOwnerAuthentication
            let done = DispatchSemaphore(value: 0)
            var result: (Bool, Error?) = (false, nil)
            context.evaluatePolicy(policy, localizedReason: reason) { ok, error in
                result = (ok, error)
                done.signal()
            }
            done.wait()
            if !result.0 {
                let code = status(result.1)
                // A biometry-only item can't be unlocked once nothing is enrolled; it's gone.
                if code == NOT_ENROLLED && protection == PROTECT_BIOMETRICS && itemMissing(key) {
                    return invalidate(id, key)
                }
                return answer(id, code)
            }
            // Never fall back to a second, Keychain-drawn prompt.
            context.interactionNotAllowed = true
        } else {
            // An unprotected item never needs a prompt; never show one.
            context.interactionNotAllowed = true
        }
        var query = base(service, key)
        query[kSecReturnData] = true
        query[kSecMatchLimit] = kSecMatchLimitOne
        query[kSecUseAuthenticationContext] = context
        var out: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &out)
        switch status {
        case errSecSuccess:
            // Copied straight from the Keychain's buffer into ours; the Keychain's own copy is
            // immutable and freed by the system.
            guard let data = out as? Data else { return answer(id, NOT_FOUND) }
            data.withUnsafeBytes { answer(id, OK, $0) }
        case errSecItemNotFound:
            // The marker outlived its item: Face ID or Touch ID changed and iOS dropped it.
            if mark != nil { return invalidate(id, key) }
            answer(id, NOT_FOUND)
        case errSecUserCanceled:
            answer(id, CANCELLED)
        case errSecAuthFailed:
            // Not proof the item is gone for good; missing items were caught above.
            answer(id, FAILED)
        case errSecInteractionNotAllowed:
            answer(id, STORAGE, Array("The item can't be read while the device is locked.".utf8))
        default:
            storage(id, "Couldn't read the item", status)
        }
    }
    return id
}

private func itemMissing(_ key: String) -> Bool {
    var query = base(service, key)
    query[kSecReturnAttributes] = true
    let quiet = LAContext()
    quiet.interactionNotAllowed = true
    query[kSecUseAuthenticationContext] = quiet
    return SecItemCopyMatching(query as CFDictionary, nil) == errSecItemNotFound
}

private func invalidate(_ id: Int32, _ key: String) {
    SecItemDelete(base(service, key) as CFDictionary)
    SecItemDelete(base(markers, key) as CFDictionary)
    answer(id, INVALIDATED)
}

/// Whether `key` holds an item, without reading it or prompting: status 0 when it does, 1 when not.
@_cdecl("hyuskui_keychain_contains")
public func hyuskui_keychain_contains(_ key: UnsafePointer<CChar>) -> Int32 {
    let id = newRequest()
    let key = string(key)
    queue.async {
        if marker(key) != nil { return answer(id, OK) }
        var query = base(service, key)
        query[kSecReturnAttributes] = true
        let quiet = LAContext()
        quiet.interactionNotAllowed = true
        query[kSecUseAuthenticationContext] = quiet
        let status = SecItemCopyMatching(query as CFDictionary, nil)
        // A protected item that would need a prompt still counts as there.
        answer(id, status == errSecSuccess || status == errSecInteractionNotAllowed ? OK : NOT_FOUND)
    }
    return id
}

@_cdecl("hyuskui_keychain_delete")
public func hyuskui_keychain_delete(_ key: UnsafePointer<CChar>) -> Int32 {
    let id = newRequest()
    let key = string(key)
    queue.async {
        let status = SecItemDelete(base(service, key) as CFDictionary)
        SecItemDelete(base(markers, key) as CFDictionary)
        if status == errSecSuccess || status == errSecItemNotFound {
            answer(id, OK)
        } else {
            storage(id, "Couldn't delete the item", status)
        }
    }
    return id
}
