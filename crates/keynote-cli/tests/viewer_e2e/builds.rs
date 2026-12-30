//! Present mode plays builds: an object with a build-in is hidden when its slide arrives and
//! shows after one key press; the next press moves on. Outside present mode it shows.

use fantoccini::key::Key;

use super::harness::browser_test;
use super::page::{current, eval, open, press, wait_explained, wait_for};

const BUILT: &str = "document.querySelector('.frame .layer[data-layer=\"t0\"]')";

fn visibility() -> String {
    format!("getComputedStyle({BUILT}.firstElementChild).visibility")
}

#[test]
fn a_build_in_object_is_hidden_in_present_mode_until_a_key_press() {
    browser_test("builds", |client, url| async move {
        open(&client, &url, "/deck/builds.key").await;
        // Normal view: every object shows.
        assert_eq!(eval(&client, &visibility()).await, "visible");
        press(&client, 'p').await;
        wait_for(&client, "document.body.classList.contains('present')").await;
        wait_explained(&client, &format!("{} === 'hidden'", visibility()), &visibility()).await;
        press(&client, Key::Right).await;
        wait_explained(&client, &format!("{} === 'visible'", visibility()), &visibility()).await;
        assert_eq!(current(&client).await, 1, "the key press played the build");
        press(&client, Key::Right).await;
        wait_for(&client, "location.hash === '#2'").await;
        // Back to slide 1: shown as built.
        press(&client, Key::Left).await;
        wait_for(&client, "location.hash === '#1'").await;
        assert_eq!(eval(&client, &visibility()).await, "visible");
        press(&client, Key::Escape).await;
        wait_for(&client, "!document.body.classList.contains('present')").await;
        assert_eq!(eval(&client, &visibility()).await, "visible");
    });
}
