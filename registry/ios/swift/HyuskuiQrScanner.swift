// The camera for registry/ios/qr_scanner.rs: AVFoundation reads QR codes and hands over frames.
//
// Rust polls on GPUI's thread: hyuskui_qr_take_frame for the newest upright BGRA frame and
// hyuskui_qr_take_code for a code that was read, then frees what it took with hyuskui_qr_free.
// AVFoundation never calls into Rust. Nothing is recorded or saved: frames live in memory until
// the next one replaces them.
//
// A code comes as "text\nx0 y0 x1 y1 x2 y2 x3 y3": its corners as fractions of the upright frame.

import AVFoundation
import Foundation
import UIKit

private let granted: Int32 = 0
private let notAsked: Int32 = 1
private let denied: Int32 = 3
private let noCamera: Int32 = 4

private final class Scanner: NSObject, AVCaptureVideoDataOutputSampleBufferDelegate,
    AVCaptureMetadataOutputObjectsDelegate
{
    static let shared = Scanner()

    let queue = DispatchQueue(label: "dev.hyuskui.qr")
    let lock = NSLock()

    // Guarded by lock.
    var session: AVCaptureSession?
    var device: AVCaptureDevice?
    var video: AVCaptureVideoDataOutput?
    var asking = false
    var starting = false
    /// Bumped by every stop, so a session still being set up knows to stand down.
    var generation = 0
    /// The newest frame. Polling doesn't clear it: a code that arrives between polls still needs
    /// its size and its frame.
    var latest: (Data, Int, Int)?
    /// Whether `latest` arrived since the last hyuskui_qr_take_frame.
    var fresh = false
    var codeFrame: (Data, Int, Int)?
    var code: String?
    /// Set once a code is taken: no more frames or reads until resume.
    var paused = false

    func start() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        if starting { return true }
        if let session = session {
            // iOS stops the session for calls and other apps; start it again.
            if !session.isRunning { queue.async { session.startRunning() } }
            return true
        }
        guard AVCaptureDevice.authorizationStatus(for: .video) == .authorized,
            let camera = AVCaptureDevice.default(.builtInWideAngleCamera, for: .video, position: .back)
                ?? AVCaptureDevice.default(for: .video)
        else { return false }
        starting = true
        let mine = generation
        queue.async { self.configure(camera, mine) }
        return true
    }

    private func configure(_ camera: AVCaptureDevice, _ mine: Int) {
        let session = AVCaptureSession()
        // Fresh outputs for every session: an output stays tied to the session it was added to.
        let video = AVCaptureVideoDataOutput()
        let metadata = AVCaptureMetadataOutput()
        session.beginConfiguration()
        session.sessionPreset = session.canSetSessionPreset(.hd1280x720) ? .hd1280x720 : .high
        guard let input = try? AVCaptureDeviceInput(device: camera), session.canAddInput(input),
            session.canAddOutput(video)
        else {
            lock.lock()
            if mine == generation { starting = false }
            lock.unlock()
            return
        }
        session.addInput(input)
        video.videoSettings = [kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA]
        video.alwaysDiscardsLateVideoFrames = true
        video.setSampleBufferDelegate(self, queue: queue)
        session.addOutput(video)
        if session.canAddOutput(metadata) {
            session.addOutput(metadata)
            metadata.setMetadataObjectsDelegate(self, queue: queue)
            if metadata.availableMetadataObjectTypes.contains(.qr) {
                metadata.metadataObjectTypes = [.qr]
            }
        }
        if let connection = video.connection(with: .video) {
            if #available(iOS 17.0, *) {
                if connection.isVideoRotationAngleSupported(90) { connection.videoRotationAngle = 90 }
            } else if connection.isVideoOrientationSupported {
                connection.videoOrientation = .portrait
            }
        }
        if (try? camera.lockForConfiguration()) != nil {
            if camera.isFocusModeSupported(.continuousAutoFocus) { camera.focusMode = .continuousAutoFocus }
            camera.unlockForConfiguration()
        }
        session.commitConfiguration()
        session.startRunning()
        lock.lock()
        let stale = mine != generation
        if !stale {
            self.session = session
            self.device = camera
            self.video = video
            starting = false
            paused = false
        }
        lock.unlock()
        // The scanner closed while this session was being set up.
        if stale { session.stopRunning() }
    }

    func stop() {
        lock.lock()
        generation += 1
        starting = false
        let old = session
        session = nil
        device = nil
        video = nil
        latest = nil
        fresh = false
        codeFrame = nil
        code = nil
        paused = false
        lock.unlock()
        if let old = old { queue.async { old.stopRunning() } }
    }

    func running() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        return (session?.isRunning ?? false) || starting
    }

    func resume() {
        lock.lock()
        paused = false
        code = nil
        codeFrame = nil
        lock.unlock()
    }

    func captureOutput(_ output: AVCaptureOutput, didOutput sample: CMSampleBuffer, from _: AVCaptureConnection) {
        lock.lock()
        let skip = paused || output !== video
        lock.unlock()
        if skip { return }
        guard let buffer = CMSampleBufferGetImageBuffer(sample) else { return }
        CVPixelBufferLockBaseAddress(buffer, .readOnly)
        defer { CVPixelBufferUnlockBaseAddress(buffer, .readOnly) }
        guard let base = CVPixelBufferGetBaseAddress(buffer) else { return }
        let width = CVPixelBufferGetWidth(buffer)
        let height = CVPixelBufferGetHeight(buffer)
        let stride = CVPixelBufferGetBytesPerRow(buffer)
        let row = width * 4
        var data = Data(count: row * height)
        data.withUnsafeMutableBytes { (out: UnsafeMutableRawBufferPointer) in
            guard let out = out.baseAddress else { return }
            // Rows can be padded past the image's width; copy only the pixels.
            for y in 0..<height {
                memcpy(out + y * row, base + y * stride, row)
            }
        }
        lock.lock()
        latest = (data, width, height)
        fresh = true
        lock.unlock()
    }

    func metadataOutput(_: AVCaptureMetadataOutput, didOutput objects: [AVMetadataObject], from _: AVCaptureConnection) {
        guard let found = objects.first as? AVMetadataMachineReadableCodeObject, found.type == .qr,
            let text = found.stringValue, !text.isEmpty
        else { return }
        lock.lock()
        let video = self.video
        let frame = latest
        let skip = paused || session == nil
        lock.unlock()
        if skip { return }
        let corners = upright(found, video, frame.map { CGSize(width: $0.1, height: $0.2) })
        guard corners.count == 4 else { return }
        let numbers = corners.map { String(format: "%.4f %.4f", $0.x, $0.y) }.joined(separator: " ")
        lock.lock()
        defer { lock.unlock() }
        if paused || session == nil { return }
        code = text.replacingOccurrences(of: "\n", with: " ") + "\n" + numbers
        codeFrame = frame
    }

    /// The code's corners as fractions of the upright frames the video output hands over.
    private func upright(_ found: AVMetadataMachineReadableCodeObject, _ video: AVCaptureVideoDataOutput?,
                         _ size: CGSize?) -> [CGPoint]
    {
        if let video = video, let connection = video.connection(with: .video),
            let turned = video.transformedMetadataObject(for: found, connection: connection)
                as? AVMetadataMachineReadableCodeObject,
            turned.corners.count == 4
        {
            // Apple's header says these "may be" fractions; if they come in pixels, scale them.
            if turned.corners.contains(where: { $0.x > 1.5 || $0.y > 1.5 }) {
                guard let size = size else { return [] }
                return turned.corners.map { CGPoint(x: $0.x / size.width, y: $0.y / size.height) }
            }
            return turned.corners
        }
        // Metadata comes in the sensor's landscape space; turn it upright for a portrait back camera.
        return found.corners.map { CGPoint(x: 1 - $0.y, y: $0.x) }
    }
}

/// iOS ends an app that asks for the camera without saying why in its Info.plist.
private func explained() -> Bool {
    Bundle.main.object(forInfoDictionaryKey: "NSCameraUsageDescription") != nil
}

private func access() -> Int32 {
    if !explained() {
        NSLog("hyuskui QR scanner: add NSCameraUsageDescription to Info.plist to use the camera")
        return noCamera
    }
    // Ask before checking for a camera, so the prompt and its answer come first everywhere; the
    // Simulator then says it has no camera.
    switch AVCaptureDevice.authorizationStatus(for: .video) {
    case .notDetermined:
        return notAsked
    case .authorized:
        return AVCaptureDevice.default(for: .video) == nil ? noCamera : granted
    default:
        return denied
    }
}

@_cdecl("hyuskui_qr_access")
public func hyuskui_qr_access() -> Int32 {
    access()
}

/// Shows iOS's camera prompt. hyuskui_qr_asking turns false once it closes.
@_cdecl("hyuskui_qr_request")
public func hyuskui_qr_request() {
    if !explained() { return }
    let scanner = Scanner.shared
    scanner.lock.lock()
    scanner.asking = true
    scanner.lock.unlock()
    AVCaptureDevice.requestAccess(for: .video) { _ in
        scanner.lock.lock()
        scanner.asking = false
        scanner.lock.unlock()
    }
}

@_cdecl("hyuskui_qr_asking")
public func hyuskui_qr_asking() -> Bool {
    let scanner = Scanner.shared
    scanner.lock.lock()
    defer { scanner.lock.unlock() }
    return scanner.asking
}

/// Opens this app's page in Settings, where the camera can be turned back on.
@_cdecl("hyuskui_qr_open_settings")
public func hyuskui_qr_open_settings() {
    DispatchQueue.main.async {
        if let url = URL(string: UIApplication.openSettingsURLString) {
            UIApplication.shared.open(url)
        }
    }
}

@_cdecl("hyuskui_qr_start")
public func hyuskui_qr_start() -> Bool {
    Scanner.shared.start()
}

@_cdecl("hyuskui_qr_stop")
public func hyuskui_qr_stop() {
    Scanner.shared.stop()
}

@_cdecl("hyuskui_qr_running")
public func hyuskui_qr_running() -> Bool {
    Scanner.shared.running()
}

/// Looks for codes again after hyuskui_qr_take_code returned one, forgetting any read since.
@_cdecl("hyuskui_qr_resume")
public func hyuskui_qr_resume() {
    Scanner.shared.resume()
}

@_cdecl("hyuskui_qr_has_torch")
public func hyuskui_qr_has_torch() -> Bool {
    let scanner = Scanner.shared
    scanner.lock.lock()
    defer { scanner.lock.unlock() }
    return scanner.device?.hasTorch ?? false
}

@_cdecl("hyuskui_qr_set_torch")
public func hyuskui_qr_set_torch(_ on: Bool) {
    let scanner = Scanner.shared
    scanner.lock.lock()
    let device = scanner.device
    scanner.lock.unlock()
    guard let device = device, device.hasTorch, (try? device.lockForConfiguration()) != nil else { return }
    device.torchMode = on ? .on : .off
    device.unlockForConfiguration()
}

private func hand(_ frame: (Data, Int, Int)?, _ width: UnsafeMutablePointer<UInt32>,
                  _ height: UnsafeMutablePointer<UInt32>) -> UnsafeMutablePointer<UInt8>?
{
    guard let frame = frame, !frame.0.isEmpty else { return nil }
    let out = UnsafeMutablePointer<UInt8>.allocate(capacity: frame.0.count)
    frame.0.copyBytes(to: out, count: frame.0.count)
    width.pointee = UInt32(frame.1)
    height.pointee = UInt32(frame.2)
    return out
}

/// The newest frame as upright BGRA rows, width * 4 bytes each, or null when there's none new.
@_cdecl("hyuskui_qr_take_frame")
public func hyuskui_qr_take_frame(_ width: UnsafeMutablePointer<UInt32>,
                                  _ height: UnsafeMutablePointer<UInt32>) -> UnsafeMutablePointer<UInt8>?
{
    let scanner = Scanner.shared
    scanner.lock.lock()
    let frame = scanner.fresh ? scanner.latest : nil
    scanner.fresh = false
    scanner.lock.unlock()
    return hand(frame, width, height)
}

/// The frame the last code from hyuskui_qr_take_code was read from, laid out like take_frame's.
@_cdecl("hyuskui_qr_take_code_frame")
public func hyuskui_qr_take_code_frame(_ width: UnsafeMutablePointer<UInt32>,
                                       _ height: UnsafeMutablePointer<UInt32>) -> UnsafeMutablePointer<UInt8>?
{
    let scanner = Scanner.shared
    scanner.lock.lock()
    let frame = scanner.codeFrame
    scanner.codeFrame = nil
    scanner.lock.unlock()
    return hand(frame, width, height)
}

@_cdecl("hyuskui_qr_take_code")
public func hyuskui_qr_take_code() -> UnsafeMutablePointer<CChar>? {
    let scanner = Scanner.shared
    scanner.lock.lock()
    let code = scanner.code
    scanner.code = nil
    if code != nil { scanner.paused = true }
    scanner.lock.unlock()
    return code.flatMap { strdup($0) }
}

@_cdecl("hyuskui_qr_free_frame")
public func hyuskui_qr_free_frame(_ pointer: UnsafeMutablePointer<UInt8>?) {
    pointer?.deallocate()
}

@_cdecl("hyuskui_qr_free")
public func hyuskui_qr_free(_ text: UnsafeMutablePointer<CChar>?) {
    free(text)
}
