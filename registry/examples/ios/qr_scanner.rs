//! QR Scanner
//!
//! Scan an address: point the camera at a wallet's QR code, then tap Use Address to send to it. In
//! the browser a drawn sample code stands in for the camera. Tap Scan QR Code to scan again.
//! @order 17

use gpui::{div, prelude::*, Context, SharedString, Window};

use crate::ios::kit::{grouped_background, safe_area, system};
use crate::ios::list::{List, ListRow, ListSection};
use crate::ios::qr_scanner::{QrScanner, Scan, QRCODE_VIEWFINDER};
use crate::theme::ActiveTheme;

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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
        div().size_full().bg(grouped_background(cx.theme())).pt(safe_area(window, cx).top).child(
            List::new()
                .section(
                    ListSection::new()
                        .row(ListRow::new("to", kind).subtitle(to))
                        .row(ListRow::new("amount", "Amount").value("0.05 ETH")),
                )
                .section(
                    ListSection::new().row(
                        ListRow::new("scan", "Scan QR Code")
                            .icon(QRCODE_VIEWFINDER, system::blue())
                            .chevron(true)
                            .on_click(move |_, w, cx| scan(&(), w, cx)),
                    ),
                ),
        )
    }
}
