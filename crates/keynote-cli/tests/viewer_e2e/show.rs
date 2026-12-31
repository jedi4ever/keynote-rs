//! Present mode honours the show settings and the grid shows slide groups (ADR 0044). The
//! deck stores a normal show played once; the other types are set on the page the way a
//! deck that stores them would carry them (`data-show`), since no sample deck stores them.

use thirtyfour::Key;

use super::harness::browser_test;
use super::page::{current, eval, open, press, text, wait_for};

const SET: &str = "document.querySelector('.deck').dataset.show";

async fn present(client: &thirtyfour::WebDriver) {
    press(client, 'p').await;
    wait_for(client, "document.body.classList.contains('present')").await;
}

#[test]
fn a_show_played_once_stops_at_the_end_and_a_looping_one_starts_again() {
    browser_test("loop", |client, url| async move {
        open(&client, &url, "/deck/show.key").await;
        let stored = text(&client, SET).await;
        assert!(
            stored.contains("\"kind\":\"normal\"") && stored.contains("\"loop\":false"),
            "{stored}"
        );
        present(&client).await;
        press(&client, Key::End).await;
        wait_for(&client, "location.hash === '#3'").await;
        press(&client, Key::Right).await;
        assert_eq!(current(&client).await, 3, "played once: stays on the last slide");
        eval(&client, &format!("({SET} = '{{\"loop\":true}}', true)")).await;
        press(&client, Key::Right).await;
        wait_for(&client, "location.hash === '#1'").await;
    });
}

#[test]
fn a_self_playing_show_moves_on_by_itself() {
    browser_test("selfplay", |client, url| async move {
        open(&client, &url, "/deck/show.key").await;
        eval(
            &client,
            &format!("({SET} = '{{\"kind\":\"self-playing\",\"slide\":0.2,\"build\":0.1}}', true)"),
        )
        .await;
        present(&client).await;
        wait_for(&client, "location.hash === '#3'").await;
        press(&client, Key::Escape).await;
        wait_for(&client, "!document.body.classList.contains('present')").await;
    });
}

#[test]
fn a_links_only_show_ignores_the_keys() {
    browser_test("linksonly", |client, url| async move {
        open(&client, &url, "/deck/show.key").await;
        eval(&client, &format!("({SET} = '{{\"kind\":\"links-only\"}}', true)")).await;
        present(&client).await;
        press(&client, Key::Right).await;
        press(&client, ' ').await;
        assert_eq!(current(&client).await, 1);
    });
}

#[test]
fn indented_slides_sit_in_on_the_grid_and_name_their_group() {
    browser_test("groups", |client, url| async move {
        open(&client, &url, "/deck/show.key#2").await;
        let info = text(&client, "document.querySelector('.info-pane').textContent").await;
        assert!(
            info.contains("Outline level1 (in the group of slide 1)"),
            "{info}"
        );
        press(&client, 'g').await;
        wait_for(&client, "document.body.classList.contains('grid')").await;
        let margin =
            |n: usize| format!("getComputedStyle(document.querySelectorAll('.frame')[{n}]).marginLeft");
        assert_eq!(text(&client, &margin(1)).await, "16px");
        assert_eq!(text(&client, &margin(0)).await, "0px");
        press(&client, 'g').await;
    });
}
