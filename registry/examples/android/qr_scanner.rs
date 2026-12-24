//! QR Scanner
//!
//! Scan an address: point the camera at a wallet's QR code, then tap Use address to send to it. In
//! the browser a drawn sample code stands in for the camera. Tap the scan button to scan again.
//! @order 15

use gpui::{div, prelude::*, Context, SharedString, Window};

use crate::android::list::{List, ListGroup, ListItem};
use crate::android::qr_scanner::{QrScanner, Scan, QR_CODE_SCANNER};
use crate::android::top_app_bar::{page_background, TopAppBar};

pub struct ScanAddress {
    scanning: bool,
    to: Option<Scan>,
}

impl Default for ScanAddress {
    fn default() -> Self {
        Self { scanning: true, to: None }
    }
}

impl Render for ScanAddress {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.scanning {
            let use_scan = cx.listener(|this, scan: &Scan, _, cx| {
                this.to = Some(scan.clone());
                this.scanning = false;
                cx.notify();
            });
            let close = cx.listener(|this, _: &(), _, cx| {
                this.scanning = false;
                cx.notify();
            });
            return div().size_full().child(
                QrScanner::new("scan-address")
                    .on_use(move |scan, w, cx| use_scan(scan, w, cx))
                    .on_close(move |w, cx| close(&(), w, cx)),
            );
        }

        let scan = cx.listener(|this, _: &(), _, cx| {
            this.scanning = true;
            cx.notify();
        });
        let to: SharedString = match &self.to {
            Some(scan) => scan.display(),
            None => "Scan a wallet's QR code".into(),
        };
        let kind = self.to.as_ref().map_or("To", |scan| scan.title());
        div().size_full().bg(page_background(cx)).child(
            TopAppBar::new("send", "Send").action("scan", QR_CODE_SCANNER, move |w, cx| scan(&(), w, cx)).child(
                List::new().group(
                    ListGroup::new()
                        .item(ListItem::new("to", kind).supporting(to))
                        .item(ListItem::new("amount", "Amount").supporting("0.05 ETH")),
                ),
            ),
        )
    }
}
