//! Small steps on the page: run a script, wait for a condition, press a key.

use std::time::{Duration, Instant};

use fantoccini::actions::{InputSource, KeyAction, KeyActions};
use fantoccini::Client;
use serde_json::Value;

/// The value of `expression` evaluated in the page.
pub async fn eval(client: &Client, expression: &str) -> Value {
    client
        .execute(&format!("return ({expression});"), vec![])
        .await
        .unwrap_or_else(|e| panic!("{expression}: {e}"))
}

pub async fn text(client: &Client, expression: &str) -> String {
    match eval(client, expression).await {
        Value::String(s) => s,
        other => other.to_string(),
    }
}

/// Waits (up to 5 s) until `expression` is true in the page.
pub async fn wait_for(client: &Client, expression: &str) {
    wait_explained(client, expression, "''").await;
}

/// [`wait_for`], reporting the value of `explain` when it times out.
pub async fn wait_explained(client: &Client, expression: &str, explain: &str) {
    let start = Instant::now();
    loop {
        if eval(client, expression).await == Value::Bool(true) {
            return;
        }
        if start.elapsed() > Duration::from_secs(5) {
            let why = eval(client, explain).await;
            panic!("timed out waiting for {expression}: {why}");
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Opens `path` on the server and waits until the viewer has shown a slide (or the page is
/// a view without slides).
pub async fn open(client: &Client, url: &str, path: &str) {
    client.goto(&format!("{url}{path}")).await.unwrap();
    wait_for(
        client,
        "document.readyState === 'complete' && (!document.querySelector('.frame') || !!document.querySelector('.frame.current'))",
    )
    .await;
}

/// Presses and releases `key` (a character or a `fantoccini::key::Key`).
pub async fn press(client: &Client, key: impl Into<char>) {
    let value = key.into();
    let actions = KeyActions::new("keyboard".into())
        .then(KeyAction::Down { value })
        .then(KeyAction::Up { value });
    client.perform_actions(actions).await.unwrap();
}

/// The current slide's number (1-based) as the viewer marks it.
pub async fn current(client: &Client) -> i64 {
    let index = eval(
        client,
        "[...document.querySelectorAll('.frame')].findIndex((f) => f.classList.contains('current'))",
    )
    .await;
    index.as_i64().unwrap() + 1
}

/// Whether the current slide's frame lies inside the viewport and the slide area, and fills
/// the slide area in at least one direction (the fit), as a JS expression.
pub const CURRENT_FITS: &str = "(() => {
  const frame = document.querySelector('.frame.current').getBoundingClientRect();
  const deck = document.querySelector('.deck').getBoundingClientRect();
  const inside = (r, b) => r.left >= b.left - 0.5 && r.top >= b.top - 0.5 && r.right <= b.right + 0.5 && r.bottom <= b.bottom + 0.5;
  const viewport = { left: 0, top: 0, right: innerWidth, bottom: innerHeight };
  const big = frame.width >= deck.width - 80 || frame.height >= deck.height - 80;
  return inside(frame, viewport) && inside(frame, deck) && big;
})()";

/// The current frame, the slide area and the viewport, for a failing [`CURRENT_FITS`].
pub const FIT_REPORT: &str = "JSON.stringify({
  frame: document.querySelector('.frame.current').getBoundingClientRect(),
  deck: document.querySelector('.deck').getBoundingClientRect(),
  viewport: [innerWidth, innerHeight], body: document.body.className,
})";
