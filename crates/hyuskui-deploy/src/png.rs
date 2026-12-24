//! Just enough PNG reading to check an App Store icon: its size and whether it has an alpha
//! channel, which App Store Connect rejects on the 1024-point icon.

use std::path::Path;

pub struct PngInfo {
    pub width: u32,
    pub height: u32,
    pub alpha: bool,
}

pub fn read(path: &Path) -> Option<PngInfo> {
    parse(&std::fs::read(path).ok()?)
}

pub fn parse(bytes: &[u8]) -> Option<PngInfo> {
    const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
    if !bytes.starts_with(SIGNATURE) {
        return None;
    }
    let mut at = SIGNATURE.len();
    let mut info: Option<PngInfo> = None;
    while at + 8 <= bytes.len() {
        let len = u32::from_be_bytes(bytes[at..at + 4].try_into().ok()?) as usize;
        let kind = &bytes[at + 4..at + 8];
        let data = bytes.get(at + 8..at + 8 + len)?;
        match kind {
            b"IHDR" => {
                let width = u32::from_be_bytes(data.get(0..4)?.try_into().ok()?);
                let height = u32::from_be_bytes(data.get(4..8)?.try_into().ok()?);
                // Colour types 4 (grey + alpha) and 6 (RGBA) carry alpha.
                let color_type = *data.get(9)?;
                info = Some(PngInfo {
                    width,
                    height,
                    alpha: color_type == 4 || color_type == 6,
                });
            }
            // A transparency chunk gives a palette or RGB image alpha too.
            b"tRNS" => {
                if let Some(i) = info.as_mut() {
                    i.alpha = true;
                }
            }
            b"IDAT" | b"IEND" => break,
            _ => {}
        }
        at += 12 + len;
    }
    info
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(color_type: u8, trns: bool) -> Vec<u8> {
        let mut v = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut ihdr = Vec::new();
        ihdr.extend(1024u32.to_be_bytes());
        ihdr.extend(1024u32.to_be_bytes());
        ihdr.extend([8, color_type, 0, 0, 0]);
        v.extend((ihdr.len() as u32).to_be_bytes());
        v.extend(b"IHDR");
        v.extend(&ihdr);
        v.extend([0; 4]);
        if trns {
            v.extend(2u32.to_be_bytes());
            v.extend(b"tRNS");
            v.extend([0, 0]);
            v.extend([0; 4]);
        }
        v.extend(0u32.to_be_bytes());
        v.extend(b"IEND");
        v.extend([0; 4]);
        v
    }

    #[test]
    fn spots_alpha() {
        assert!(parse(&png(6, false)).unwrap().alpha);
        assert!(!parse(&png(2, false)).unwrap().alpha);
        assert!(parse(&png(2, true)).unwrap().alpha);
        assert_eq!(parse(&png(2, false)).unwrap().width, 1024);
        assert!(parse(b"not a png").is_none());
    }
}
