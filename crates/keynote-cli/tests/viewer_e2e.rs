//! Browser end-to-end tests of the `kn serve` viewer (ADR 0019): the real `kn` binary serves
//! decks built with `iwork-testkit`, a headless Chrome drives the page through chromedriver
//! (`WebDriver`, `thirtyfour`). Skipped with a note when Chrome or chromedriver is missing;
//! `make e2e` fetches chromedriver and requires them.

#[path = "viewer_e2e/builds.rs"]
mod builds;
#[path = "viewer_e2e/decks.rs"]
mod decks;
#[path = "viewer_e2e/harness.rs"]
mod harness;
#[path = "viewer_e2e/overlay.rs"]
mod overlay;
#[path = "viewer_e2e/page.rs"]
mod page;
#[path = "viewer_e2e/show.rs"]
mod show;

use thirtyfour::{By, Key};

use harness::browser_test;
use page::{current, eval, open, press, text, wait_explained, wait_for, CURRENT_FITS, FIT_REPORT};

#[test]
fn deck_page_shows_every_slide_and_the_counter() {
    browser_test("count", |client, url| async move {
        open(&client, &url, "/deck/five.key").await;
        assert_eq!(
            eval(&client, "document.querySelectorAll('.frame').length").await,
            5
        );
        assert_eq!(
            text(&client, "document.querySelector('.counter').textContent").await,
            "1 / 5"
        );
        let files = text(&client, "document.querySelector('.files-pane').textContent").await;
        assert!(files.contains("five") && files.contains("thumbs"), "{files}");
    });
}

#[test]
fn keys_move_the_current_slide() {
    browser_test("keys", |client, url| async move {
        open(&client, &url, "/deck/five.key").await;
        assert_eq!(current(&client).await, 1);
        press(&client, Key::Right).await;
        press(&client, Key::Right).await;
        wait_for(&client, "location.hash === '#3'").await;
        assert_eq!(current(&client).await, 3);
        press(&client, Key::Left).await;
        wait_for(&client, "location.hash === '#2'").await;
        press(&client, Key::End).await;
        wait_for(&client, "location.hash === '#5'").await;
        assert_eq!(current(&client).await, 5);
        let info = text(&client, "document.querySelector('.info-pane').textContent").await;
        assert!(info.contains("Slide 5 of 5"), "{info}");
        // A reload stays on the slide in the URL.
        open(&client, &url, "/deck/five.key#4").await;
        assert_eq!(current(&client).await, 4);
    });
}

/// The web player shows the page in a frame without an address of its own, where the slide
/// number cannot be kept in the URL (`replaceState` throws): the keys still move the slides.
#[test]
fn keys_move_the_slides_where_the_address_cannot_change() {
    browser_test("noaddress", |client, url| async move {
        open(&client, &url, "/deck/five.key").await;
        eval(
            &client,
            "(history.replaceState = () => { throw new DOMException('no address', 'SecurityError'); }, true)",
        )
        .await;
        press(&client, Key::Right).await;
        press(&client, Key::Right).await;
        wait_for(
            &client,
            "document.querySelector('.counter').textContent === '3 / 5'",
        )
        .await;
        assert_eq!(current(&client).await, 3);
        wait_for(&client, "document.querySelector('.deck').scrollTop > 0").await;
    });
}

#[test]
fn slides_fit_the_window_with_and_without_notes() {
    browser_test("fit", |client, url| async move {
        open(&client, &url, "/deck/five.key").await;
        for (width, height) in [(1440, 900), (1100, 1200)] {
            client.set_window_rect(0, 0, width, height).await.unwrap();
            for notes in [false, true] {
                let shown = eval(&client, "!document.body.classList.contains('no-notes')").await;
                if shown.as_bool() != Some(notes) {
                    press(&client, 'n').await;
                }
                let class = if notes { "!" } else { "" };
                wait_for(
                    &client,
                    &format!("{class}document.body.classList.contains('no-notes')"),
                )
                .await;
                let state = format!("{width}x{height}, notes {notes}");
                let pane = eval(
                    &client,
                    "getComputedStyle(document.querySelector('.notes-pane')).display",
                )
                .await;
                assert_eq!(pane == "none", !notes, "{state}");
                wait_explained(&client, CURRENT_FITS, FIT_REPORT).await;
            }
        }
    });
}

#[test]
fn info_pane_follows_scrolling() {
    browser_test("scroll", |client, url| async move {
        open(&client, &url, "/deck/five.key").await;
        let info = "document.querySelector('.info-pane').textContent";
        wait_for(&client, &format!("{info}.includes('Slide 1 of 5')")).await;
        eval(
            &client,
            "(() => { const deck = document.querySelector('.deck'); const frame = document.querySelectorAll('.frame')[2]; \
deck.scrollTop += frame.getBoundingClientRect().top - deck.getBoundingClientRect().top - 20; return true; })()",
        )
        .await;
        wait_for(&client, &format!("{info}.includes('Slide 3 of 5')")).await;
        assert_eq!(current(&client).await, 3);
        let notes = text(&client, "document.querySelector('.notes-pane').textContent").await;
        assert_eq!(notes, "Note 3");
    });
}

#[test]
fn markdown_view_switches_between_preview_and_source() {
    browser_test("markdown", |client, url| async move {
        open(&client, &url, "/deck/five.key?view=markdown").await;
        assert_eq!(
            eval(&client, "document.body.classList.contains('view-markdown')").await,
            true
        );
        let preview = text(&client, "document.querySelector('.md-preview').innerHTML").await;
        assert!(
            preview.contains("Slide 3 title") && preview.contains("<h"),
            "{preview}"
        );
        client
            .find(By::LinkText("Source"))
            .await
            .unwrap()
            .click()
            .await
            .unwrap();
        wait_for(&client, "!!document.querySelector('.markdown-view pre')").await;
        assert_eq!(
            eval(&client, "!document.querySelector('.md-preview')").await,
            true
        );
        let source = text(
            &client,
            "document.querySelector('.markdown-view pre').textContent",
        )
        .await;
        assert!(
            source.contains("Slide 3 title") && source.contains("# "),
            "{source}"
        );
        assert!(text(&client, "location.search").await.contains("mode=source"));
        client
            .find(By::LinkText("Preview"))
            .await
            .unwrap()
            .click()
            .await
            .unwrap();
        wait_for(&client, "!!document.querySelector('.md-preview')").await;
    });
}
