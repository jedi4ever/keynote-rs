//! Present mode plays builds: an object with a build-in is hidden when its slide arrives and
//! shows after one key press; the next press moves on. Outside present mode it shows.

use thirtyfour::Key;

use super::harness::browser_test;
use super::page::{current, eval, open, press, wait_explained, wait_for};

const BUILT: &str = "document.querySelector('.frame .layer[data-layer=\"t0\"]')";

fn visibility() -> String {
    format!("getComputedStyle({BUILT}.firstElementChild).visibility")
}

/// Which paragraphs of slide `slide`'s built text show, as `1` / `0` per paragraph.
fn shown(slide: usize) -> String {
    format!(
        "Array.from(document.querySelectorAll('.frame')[{}].querySelectorAll('[data-p]'))\
.map((p) => getComputedStyle(p).visibility === 'visible' ? '1' : '0').join('')",
        slide - 1
    )
}

/// Waits until slide `slide`'s paragraphs show as `want`.
async fn wait_shown(client: &thirtyfour::WebDriver, slide: usize, want: &str) {
    let expression = format!("{} === '{want}'", shown(slide));
    wait_explained(client, &expression, &shown(slide)).await;
}

#[test]
fn a_by_bullet_build_reveals_one_paragraph_per_key_press() {
    browser_test("bullets", |client, url| async move {
        open(&client, &url, "/deck/bullets.key").await;
        // Normal view: every paragraph shows.
        assert_eq!(eval(&client, &shown(1)).await, "1111");
        press(&client, 'p').await;
        wait_for(&client, "document.body.classList.contains('present')").await;
        wait_shown(&client, 1, "0000").await;
        for want in ["1000", "1100", "1110", "1111"] {
            press(&client, Key::Right).await;
            wait_shown(&client, 1, want).await;
            assert_eq!(current(&client).await, 1, "{want}: still on slide 1");
        }
        // Slide 2 builds by bullet group: a top-level bullet with its sub-bullet per press.
        press(&client, Key::Right).await;
        wait_for(&client, "location.hash === '#2'").await;
        wait_shown(&client, 2, "0000").await;
        press(&client, Key::Right).await;
        wait_shown(&client, 2, "1100").await;
        press(&client, Key::Right).await;
        wait_shown(&client, 2, "1111").await;
        press(&client, Key::Right).await;
        wait_for(&client, "location.hash === '#3'").await;
        press(&client, Key::Escape).await;
        wait_for(&client, "!document.body.classList.contains('present')").await;
        assert_eq!(eval(&client, &shown(1)).await, "1111");
    });
}

/// Pauses the arriving slide's transition a tenth of the way in and reports where the slide
/// sits against its frame: `left`, `right` or `still`.
const TRANSITION_SIDE: &str = "(() => { const frame = document.querySelectorAll('.frame')[1]; \
const slide = frame.querySelector('.slide'); const running = slide.getAnimations(); \
if (!running.length) return 'still'; running[0].pause(); running[0].currentTime = 200; \
const dx = slide.getBoundingClientRect().left - frame.getBoundingClientRect().left; \
return Math.abs(dx) < 1 ? 'still' : dx < 0 ? 'left' : 'right'; })()";

#[test]
fn a_push_from_the_left_brings_the_next_slide_in_from_the_left() {
    browser_test("push-left", |client, url| async move {
        open(&client, &url, "/deck/bullets.key").await;
        press(&client, 'p').await;
        wait_for(&client, "document.body.classList.contains('present')").await;
        wait_shown(&client, 1, "0000").await;
        for want in ["1000", "1100", "1110", "1111"] {
            press(&client, Key::Right).await;
            wait_shown(&client, 1, want).await;
        }
        press(&client, Key::Right).await;
        wait_for(&client, "location.hash === '#2'").await;
        assert_eq!(eval(&client, TRANSITION_SIDE).await, "left");
    });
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
