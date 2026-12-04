# hyuskui-qrcode

A QR code encoder with no dependencies and no `unsafe` code. It backs the `QrCode` component in
[hyuskui](https://ui.hyuskui.com), where it draws wallet receive addresses, so the whole encoder
lives in one file you can read.

- QR Model 2 (ISO/IEC 18004), versions 1–40, error correction L, M, Q and H
- Numeric, alphanumeric and byte mode, picking the densest one that fits the input
- Smallest version chosen automatically; optional ECC boost when it fits the same version
- All eight masks scored with the standard penalty rules, or a mask of your choosing
- `#![no_std]` with `alloc`

```rust
use hyuskui_qrcode::{Ecc, QrCode};

let qr = QrCode::encode_text("BITCOIN:BC1QXY2KGDYGJRSQTZQ2N0YRF2493P83KKFJHX0WLH", Ecc::Medium)?;
for y in 0..qr.size() {
    for x in 0..qr.size() {
        if qr.module(x, y) {
            // draw a dark square at (x, y)
        }
    }
}
# Ok::<(), hyuskui_qrcode::DataTooLong>(())
```

Leave a light quiet zone of a few modules around the symbol when you draw it.

Uppercase URIs where the format allows it (`BITCOIN:BC1Q...`): uppercase letters, digits and `:`
fit the alphanumeric mode, which needs fewer modules than bytes.

The tests check against the tables in the standard and against whole symbols produced by
libqrencode.

## License

MIT
