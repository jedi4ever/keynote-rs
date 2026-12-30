//! Keynote's thumbnail on the slides: the corner thumbnail (T) and the diff overlay (D:
//! difference, then onion skin, then off; also the toolbar's Diff button).

use fantoccini::Locator;

use super::harness::browser_test;
use super::page::{eval, open, press, text, wait_for};

const BODY: &str = "document.body.classList";
const OVERLAY: &str = "document.querySelector('.frame .thumb-overlay')";

async fn overlay_style(client: &fantoccini::Client, property: &str) -> String {
    text(client, &format!("getComputedStyle({OVERLAY}).{property}")).await
}

#[test]
fn thumbs_toggle_shows_keynotes_thumbnail_in_a_corner() {
    browser_test("thumbs", |client, url| async move {
        open(&client, &url, "/deck/thumbs.key").await;
        assert_eq!(overlay_style(&client, "display").await, "none");
        press(&client, 't').await;
        wait_for(&client, &format!("{BODY}.contains('thumbs')")).await;
        assert_eq!(overlay_style(&client, "display").await, "block");
        wait_for(
            &client,
            &format!("{OVERLAY}.complete && {OVERLAY}.naturalWidth === 1"),
        )
        .await;
        // A corner: a third of the slide's width or less.
        let ratio = eval(
            &client,
            &format!("{OVERLAY}.getBoundingClientRect().width / document.querySelector('.frame').getBoundingClientRect().width"),
        )
        .await;
        assert!(ratio.as_f64().unwrap() < 0.35, "{ratio}");
        press(&client, 't').await;
        wait_for(&client, &format!("!{BODY}.contains('thumbs')")).await;
    });
}

/// The overlay covers the whole frame (to the pixel), as a JS expression.
const COVERS_FRAME: &str = "(() => {
  const frame = document.querySelector('.frame').getBoundingClientRect();
  const thumb = document.querySelector('.frame .thumb-overlay').getBoundingClientRect();
  return ['left', 'top', 'width', 'height'].every((k) => Math.abs(frame[k] - thumb[k]) < 1);
})()";

#[test]
fn diff_toggle_cycles_difference_onion_skin_and_off() {
    browser_test("diff", |client, url| async move {
        open(&client, &url, "/deck/thumbs.key").await;
        let note =
            "getComputedStyle(document.querySelectorAll('.frame')[1].querySelector('.no-thumb')).display";
        assert_eq!(text(&client, note).await, "none");

        press(&client, 'd').await;
        wait_for(&client, &format!("{BODY}.contains('diff')")).await;
        assert_eq!(overlay_style(&client, "display").await, "block");
        assert_eq!(overlay_style(&client, "mixBlendMode").await, "difference");
        assert_eq!(overlay_style(&client, "opacity").await, "1");
        wait_for(
            &client,
            &format!("{OVERLAY}.complete && {OVERLAY}.naturalWidth === 1"),
        )
        .await;
        wait_for(&client, COVERS_FRAME).await;
        // The slide without a thumbnail says so.
        assert_eq!(text(&client, note).await, "block");
        let said = text(
            &client,
            "document.querySelectorAll('.frame')[1].querySelector('.no-thumb').textContent",
        )
        .await;
        assert_eq!(said, "no thumbnail");
        let button = "document.querySelector('[data-action=diff]')";
        assert_eq!(
            text(&client, &format!("{button}.getAttribute('aria-pressed')")).await,
            "true"
        );

        // Remembered across visits.
        open(&client, &url, "/deck/thumbs.key").await;
        assert_eq!(eval(&client, &format!("{BODY}.contains('diff')")).await, true);

        // Never in present mode.
        press(&client, 'p').await;
        wait_for(&client, &format!("{BODY}.contains('present')")).await;
        assert_eq!(overlay_style(&client, "display").await, "none");
        press(&client, fantoccini::key::Key::Escape).await;
        wait_for(&client, &format!("!{BODY}.contains('present')")).await;

        press(&client, 'd').await;
        wait_for(
            &client,
            &format!("{BODY}.contains('onion') && !{BODY}.contains('diff')"),
        )
        .await;
        assert_eq!(overlay_style(&client, "mixBlendMode").await, "normal");
        assert_eq!(overlay_style(&client, "opacity").await, "0.5");
        assert_eq!(text(&client, &format!("{button}.textContent")).await, "Onion");
        wait_for(&client, COVERS_FRAME).await;

        press(&client, 'd').await;
        wait_for(
            &client,
            &format!("!{BODY}.contains('onion') && !{BODY}.contains('diff')"),
        )
        .await;
        assert_eq!(overlay_style(&client, "display").await, "none");
        assert_eq!(text(&client, note).await, "none");

        // The toolbar button cycles the same way.
        client
            .find(Locator::Css("[data-action=diff]"))
            .await
            .unwrap()
            .click()
            .await
            .unwrap();
        wait_for(&client, &format!("{BODY}.contains('diff')")).await;
        assert_eq!(overlay_style(&client, "mixBlendMode").await, "difference");
    });
}
