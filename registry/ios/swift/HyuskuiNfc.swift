// Core NFC for registry/ios/nfc.rs: reads and writes NDEF tags with NFCNDEFReaderSession.
//
// Rust calls hyuskui_nfc_start with a request id and a function to answer on. Every request is
// answered exactly once, on the main thread, with a status, what the tag holds and, after a read,
// its message as NDEF bytes. Starting a request while one is running cancels the first.
//
// Everything here runs on the main queue: the session is made with it, and the tag's completion
// handlers hop back to it.

import CoreNFC
import Foundation

/// (request id, status, capacity or -1, writable, bytes, byte count). The bytes are the tag's
/// message after a read and the reason after `failed`; they are valid only during the call.
public typealias NfcCompletion = @convention(c) (Int32, Int32, Int, Bool, UnsafePointer<UInt8>?, Int) -> Void

/// Keep in step with registry/ios/nfc.rs.
private enum Status: Int32 {
    case ok = 0, unsupported, cancelled, timeout, lost, notNdef, readOnly, tooLarge, failed
}

private let hold = "Hold your iPhone near an NFC tag."

/// Records as one NDEF message. Core NFC parses NDEF bytes but can't give them back, so this
/// writes them again: every record with a four-byte length and an id length, which NDEF allows.
func ndefBytes(_ records: [NFCNDEFPayload]) -> Data {
    var parts: [(tnf: UInt8, type: Data, id: Data, payload: Data)] = []
    for record in records {
        // A later chunk of a chunked record.
        if record.typeNameFormat == .unchanged, !parts.isEmpty {
            parts[parts.count - 1].payload.append(record.payload)
        } else {
            parts.append((record.typeNameFormat.rawValue, record.type, record.identifier, record.payload))
        }
    }
    // One empty record stands for an empty message.
    if parts.isEmpty { return Data([0xD0, 0x00, 0x00]) }
    var out = Data()
    for (index, part) in parts.enumerated() {
        var header = part.tnf | 0x08
        if index == 0 { header |= 0x80 }
        if index == parts.count - 1 { header |= 0x40 }
        out.append(header)
        out.append(UInt8(truncatingIfNeeded: part.type.count))
        let length = UInt32(truncatingIfNeeded: part.payload.count)
        out.append(contentsOf: [24, 16, 8, 0].map { UInt8(truncatingIfNeeded: length >> $0) })
        out.append(UInt8(truncatingIfNeeded: part.id.count))
        out.append(part.type)
        out.append(part.id)
        out.append(part.payload)
    }
    return out
}

private struct Request {
    let id: Int32
    /// The NDEF bytes to write, or nil to read.
    let message: Data?
    let completion: NfcCompletion
    /// Nil until the previous session has closed.
    var session: NFCNDEFReaderSession?
    var retried = false

    func answer(_ status: Status, capacity: Int = -1, writable: Bool = false, data: Data = Data()) {
        data.withUnsafeBytes { bytes in
            completion(
                id, status.rawValue, capacity, writable,
                bytes.baseAddress?.assumingMemoryBound(to: UInt8.self), bytes.count)
        }
    }
}

private final class NfcController: NSObject, NFCNDEFReaderSessionDelegate {
    static let shared = NfcController()

    /// The request waiting for an answer. Taking it out is what answers only once.
    private var current: Request?
    /// A session told to invalidate that hasn't yet. A new one begun before it has closed fails
    /// as "system busy".
    private var closing: NFCNDEFReaderSession?
    /// The request whose write reached the tag, and the tag's capacity. Set on the queue the tag
    /// answers on, so a cancel that lands before the answer is handled still reports the write.
    private var written: (id: Int32, capacity: Int)?
    private let writtenLock = NSLock()

    func start(id: Int32, message: Data?, completion: @escaping NfcCompletion) {
        cancel()
        let request = Request(id: id, message: message, completion: completion)
        guard NFCNDEFReaderSession.readingAvailable else {
            request.answer(.unsupported)
            return
        }
        current = request
        if closing == nil { begin() }
    }

    func cancel() {
        guard let request = current else { return }
        current = nil
        if let session = request.session { close(session) }
        end(request, .cancelled)
    }

    /// Answers a request that stopped early with `status`, unless its write is already on the tag.
    private func end(_ request: Request, _ status: Status, data: Data = Data()) {
        writtenLock.lock()
        let done = written
        writtenLock.unlock()
        if let done, done.id == request.id {
            request.answer(.ok, capacity: done.capacity, writable: true)
        } else {
            request.answer(status, data: data)
        }
    }

    private func begin() {
        guard current != nil, current?.session == nil else { return }
        let session = NFCNDEFReaderSession(delegate: self, queue: .main, invalidateAfterFirstRead: false)
        session.alertMessage = hold
        current?.session = session
        session.begin()
    }

    /// Ends a session, showing `error` on the sheet if there is one.
    private func close(_ session: NFCNDEFReaderSession, error: String? = nil) {
        closing = session
        if let error {
            session.invalidate(errorMessage: error)
        } else {
            session.invalidate()
        }
    }

    /// The request this session is running, unless it was answered or replaced meanwhile.
    private func request(for session: NFCNDEFReaderSession) -> Request? {
        current?.session === session ? current : nil
    }

    private func succeed(
        _ session: NFCNDEFReaderSession, alert: String, capacity: Int, writable: Bool, data: Data = Data()
    ) {
        guard let request = request(for: session) else { return }
        current = nil
        session.alertMessage = alert
        close(session)
        request.answer(.ok, capacity: capacity, writable: writable, data: data)
    }

    private func fail(
        _ session: NFCNDEFReaderSession, _ status: Status, _ sheet: String, capacity: Int = -1,
        reason: String = ""
    ) {
        guard let request = request(for: session) else { return }
        current = nil
        close(session, error: sheet)
        request.answer(status, capacity: capacity, data: Data(reason.utf8))
    }

    /// Fails the request for an error from a tag's completion handler.
    private func fail(_ session: NFCNDEFReaderSession, error: Error, capacity: Int = -1) {
        switch (error as? NFCReaderError)?.code {
        // The session is ending; didInvalidateWithError says why.
        case .readerTransceiveErrorSessionInvalidated:
            return
        case .readerTransceiveErrorTagConnectionLost, .readerTransceiveErrorTagNotConnected,
            .readerTransceiveErrorRetryExceeded:
            fail(session, .lost, "The tag moved away too soon.")
        case .ndefReaderSessionErrorTagNotWritable:
            fail(session, .readOnly, "This tag is locked.")
        case .ndefReaderSessionErrorTagSizeTooSmall:
            fail(session, .tooLarge, "This doesn't fit on the tag.", capacity: capacity)
        default:
            fail(session, .failed, "Something went wrong. Try again.", reason: error.localizedDescription)
        }
    }

    /// Runs a tag's answer on the main queue, if its request is still waiting.
    private func resume(_ session: NFCNDEFReaderSession, _ body: @escaping (Request) -> Void) {
        DispatchQueue.main.async {
            if let request = self.request(for: session) { body(request) }
        }
    }

    // MARK: NFCNDEFReaderSessionDelegate

    func readerSessionDidBecomeActive(_ session: NFCNDEFReaderSession) {}

    // Required by the protocol; not called, since didDetect tags: is implemented.
    func readerSession(_ session: NFCNDEFReaderSession, didDetectNDEFs messages: [NFCNDEFMessage]) {}

    func readerSession(_ session: NFCNDEFReaderSession, didDetect tags: [NFCNDEFTag]) {
        guard request(for: session) != nil, let tag = tags.first else { return }
        if tags.count > 1 {
            session.alertMessage = "More than one tag. Hold just one near your iPhone."
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) {
                if self.request(for: session) != nil { session.restartPolling() }
            }
            return
        }
        session.connect(to: tag) { error in
            self.resume(session) { _ in
                if let error { return self.fail(session, error: error) }
                tag.queryNDEFStatus { status, capacity, error in
                    self.resume(session) { request in
                        if let error { return self.fail(session, error: error) }
                        self.use(tag, status: status, capacity: capacity, request: request, session: session)
                    }
                }
            }
        }
    }

    private func use(
        _ tag: NFCNDEFTag, status: NFCNDEFStatus, capacity: Int, request: Request,
        session: NFCNDEFReaderSession
    ) {
        guard status != .notSupported else {
            return fail(session, .notNdef, "This tag can't hold a link or text.")
        }
        let writable = status == .readWrite
        guard let bytes = request.message else {
            tag.readNDEF { message, error in
                self.resume(session) { _ in
                    // A formatted tag with nothing on it answers with an error.
                    let blank = (error as? NFCReaderError)?.code == .ndefReaderSessionErrorZeroLengthMessage
                    if let error, !blank { return self.fail(session, error: error) }
                    self.succeed(
                        session, alert: "Tag read", capacity: capacity, writable: writable,
                        data: ndefBytes(message?.records ?? []))
                }
            }
            return
        }
        guard writable else { return fail(session, .readOnly, "This tag is locked.") }
        guard bytes.count <= capacity else {
            return fail(session, .tooLarge, "This doesn't fit on the tag.", capacity: capacity)
        }
        guard let message = NFCNDEFMessage(data: bytes) else {
            return fail(
                session, .failed, "Something went wrong. Try again.",
                reason: "iOS couldn't read the message to write")
        }
        tag.writeNDEF(message) { error in
            if error == nil {
                self.writtenLock.lock()
                self.written = (request.id, capacity)
                self.writtenLock.unlock()
            }
            self.resume(session) { _ in
                if let error { return self.fail(session, error: error, capacity: capacity) }
                self.succeed(session, alert: "Tag written", capacity: capacity, writable: true)
            }
        }
    }

    func readerSession(_ session: NFCNDEFReaderSession, didInvalidateWithError error: Error) {
        // A session this file closed: its request was already answered.
        if session === closing {
            closing = nil
            begin()
            return
        }
        guard let request = request(for: session) else { return }
        let code = (error as? NFCReaderError)?.code
        if code == .readerSessionInvalidationErrorSystemIsBusy && !request.retried {
            current?.retried = true
            current?.session = nil
            DispatchQueue.main.asyncAfter(deadline: .now() + 1) {
                if self.current?.id == request.id && self.closing == nil { self.begin() }
            }
            return
        }
        current = nil
        switch code {
        case .readerSessionInvalidationErrorUserCanceled:
            end(request, .cancelled)
        case .readerSessionInvalidationErrorSessionTimeout:
            end(request, .timeout)
        case .readerSessionInvalidationErrorSystemIsBusy:
            end(request, .failed, data: Data("NFC is busy. Try again in a moment".utf8))
        case .readerErrorSecurityViolation:
            end(request, .failed, data: Data("This app isn't set up to use NFC".utf8))
        default:
            end(request, .failed, data: Data(error.localizedDescription.utf8))
        }
    }
}

private func onMain(_ body: @escaping () -> Void) {
    if Thread.isMainThread { body() } else { DispatchQueue.main.async(execute: body) }
}

@_cdecl("hyuskui_nfc_available")
public func hyuskui_nfc_available() -> Bool {
    NFCNDEFReaderSession.readingAvailable
}

/// Reads when `message` is nil, and writes its `count` bytes otherwise.
@_cdecl("hyuskui_nfc_start")
public func hyuskui_nfc_start(
    _ id: Int32, _ message: UnsafePointer<UInt8>?, _ count: Int, _ completion: NfcCompletion
) {
    // Copied now: Rust's bytes are gone once this returns.
    let bytes = message.map { Data(bytes: $0, count: count) }
    onMain { NfcController.shared.start(id: id, message: bytes, completion: completion) }
}

@_cdecl("hyuskui_nfc_cancel")
public func hyuskui_nfc_cancel() {
    onMain { NfcController.shared.cancel() }
}
