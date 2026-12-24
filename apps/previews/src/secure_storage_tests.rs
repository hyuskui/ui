//! Native tests for registry/ui/secure_storage.rs, through its demo vault. Run them on macOS with:
//!
//! ```sh
//! cargo test --features gpui_platform/runtime_shaders,gpui/test-support secure_storage
//! ```

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{Task, TestAppContext};

use crate::ui::secure_storage::{self, Availability, Biometry, DemoAnswer, DemoVault, Policy, Protection, SecureError};

/// Runs `task` to the end, past the demo prompt's wait.
fn finish<T: 'static>(task: Task<T>, cx: &mut TestAppContext) -> T {
    let out = Rc::new(RefCell::new(None));
    let slot = out.clone();
    cx.foreground_executor()
        .spawn(async move {
            *slot.borrow_mut() = Some(task.await);
        })
        .detach();
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    out.borrow_mut().take().expect("the task didn't finish")
}

#[gpui::test]
fn nothing_is_stored_until_a_vault_is_installed(cx: &mut TestAppContext) {
    let set = cx.update(|cx| secure_storage::set("k", b"v".to_vec(), Protection::None, cx));
    assert!(matches!(finish(set, cx), Err(SecureError::NotAvailable(_))));
    let get = cx.update(|cx| secure_storage::get("k", "why", cx));
    assert!(matches!(finish(get, cx), Err(SecureError::NotAvailable(_))));
    assert_eq!(cx.update(secure_storage::availability), Availability::None);
}

#[gpui::test]
fn set_get_and_delete(cx: &mut TestAppContext) {
    cx.update(|cx| secure_storage::init(DemoVault::new(), cx));
    let value = b"he\0llo\t\nworld\xff".to_vec();
    finish(
        cx.update(|cx| secure_storage::set("k", value.clone(), Protection::None, cx)),
        cx,
    )
    .unwrap();
    assert_eq!(
        finish(cx.update(|cx| secure_storage::get("k", "why", cx)), cx),
        Ok(Some(value))
    );
    assert_eq!(finish(cx.update(|cx| secure_storage::contains("k", cx)), cx), Ok(true));
    finish(cx.update(|cx| secure_storage::delete("k", cx)), cx).unwrap();
    assert_eq!(
        finish(cx.update(|cx| secure_storage::get("k", "why", cx)), cx),
        Ok(None)
    );
    assert_eq!(finish(cx.update(|cx| secure_storage::contains("k", cx)), cx), Ok(false));
    // Deleting what isn't there is fine.
    finish(cx.update(|cx| secure_storage::delete("k", cx)), cx).unwrap();
}

#[gpui::test]
fn a_protected_item_needs_the_match(cx: &mut TestAppContext) {
    let vault = DemoVault::new();
    cx.update(|cx| secure_storage::init(vault.clone(), cx));
    finish(
        cx.update(|cx| secure_storage::set_string("seed", "words", Protection::Biometrics, cx)),
        cx,
    )
    .unwrap();

    vault.set_answer(DemoAnswer::NoMatch);
    assert_eq!(
        finish(cx.update(|cx| secure_storage::get_string("seed", "why", cx)), cx),
        Err(SecureError::Failed)
    );
    vault.set_answer(DemoAnswer::Cancel);
    assert_eq!(
        finish(cx.update(|cx| secure_storage::get_string("seed", "why", cx)), cx),
        Err(SecureError::Cancelled)
    );
    vault.set_answer(DemoAnswer::Match);
    assert_eq!(
        finish(cx.update(|cx| secure_storage::get_string("seed", "why", cx)), cx),
        Ok(Some("words".into()))
    );

    vault.set_answer(DemoAnswer::LockedOut);
    assert_eq!(
        finish(cx.update(|cx| secure_storage::get_string("seed", "why", cx)), cx),
        Err(SecureError::LockedOut)
    );
    assert_eq!(
        cx.update(secure_storage::availability),
        Availability::LockedOut(Biometry::FaceId)
    );
    assert_eq!(
        finish(
            cx.update(|cx| secure_storage::authenticate("why", Policy::Biometrics, cx)),
            cx
        ),
        Err(SecureError::LockedOut)
    );
    // The passcode still works while biometrics are locked out.
    assert_eq!(
        finish(
            cx.update(|cx| secure_storage::authenticate("why", Policy::BiometricsOrPasscode, cx)),
            cx
        ),
        Ok(())
    );
}

#[gpui::test]
fn biometrics_must_be_set_up_to_protect(cx: &mut TestAppContext) {
    let vault = DemoVault::with(Biometry::Fingerprint);
    vault.set_availability(Availability::NotEnrolled(Biometry::Fingerprint));
    cx.update(|cx| secure_storage::init(vault.clone(), cx));
    assert_eq!(
        finish(
            cx.update(|cx| secure_storage::set("k", b"v".to_vec(), Protection::Biometrics, cx)),
            cx
        ),
        Err(SecureError::NotEnrolled)
    );
    vault.set_availability(Availability::None);
    assert_eq!(
        finish(
            cx.update(|cx| secure_storage::set("k", b"v".to_vec(), Protection::BiometricsOrPasscode, cx)),
            cx
        ),
        Err(SecureError::PasscodeNotSet)
    );
}

#[gpui::test]
fn removing_biometrics_drops_items_bound_to_them(cx: &mut TestAppContext) {
    let vault = DemoVault::new();
    cx.update(|cx| secure_storage::init(vault.clone(), cx));
    finish(
        cx.update(|cx| secure_storage::set("bio", b"1".to_vec(), Protection::Biometrics, cx)),
        cx,
    )
    .unwrap();
    finish(
        cx.update(|cx| secure_storage::set("any", b"2".to_vec(), Protection::BiometricsOrPasscode, cx)),
        cx,
    )
    .unwrap();
    vault.set_availability(Availability::NotEnrolled(Biometry::FaceId));
    assert_eq!(
        finish(cx.update(|cx| secure_storage::contains("bio", cx)), cx),
        Ok(false)
    );
    assert_eq!(
        finish(cx.update(|cx| secure_storage::get("any", "why", cx)), cx),
        Ok(Some(b"2".to_vec()))
    );
}
