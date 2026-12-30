# Embedding the player: link to a deck, iframe, `<keynote-player>`, postMessage

The web player ([web-player.md](web-player.md), ADR 0017) can open a deck that is on the web,
and other pages can embed it. The deck is still read and drawn only in the reader's browser:
the player has no server. Examples use `https://jedi4ever.github.io/keynote-rs/`, where the
Pages workflow publishes it once Pages is enabled; any copy of `web/dist` works the same way.

## Link to a deck: URL parameters

```text
https://jedi4ever.github.io/keynote-rs/?src=<https URL of the deck>&slide=3
```

| Parameter | Values | What |
| --- | --- | --- |
| `src` | an `https://` URL, at most 2048 characters, URL-encoded | fetched once and opened as if dropped. Refused: `http:`, `javascript:`, `data:`, `blob:`, `file:` and every other scheme, a user name or password in the URL, spaces and control characters |
| `slide` | a whole number from 1 | the slide shown first (the deck's `#N` from then on) |
| `embed` | `1` | minimal chrome: no landing text; the bar keeps the title, *Markdown*, *open in full player ↗* (for `src`) and *download .key* |

A bad value is ignored and the page says which one. The fetch uses `credentials: "omit"` (no
cookies, no HTTP authentication), `referrerPolicy: "no-referrer"` and CORS mode, and is capped
like a dropped file: a `Content-Length` over 512 MiB is refused before reading, and the
download stops as soon as more than 512 MiB arrived. Parsing then uses `Limits::default()` as
every other entry point does.

The deck must be one file: a zipped `.key` (Keynote 6 and later save that by default) or a
`.zip` of a package folder.

### CORS: which hosts work

A page may read a file from another site only when that site allows it with the
`Access-Control-Allow-Origin` response header (`*`, or the player's origin such as
`https://jedi4ever.github.io`). Without it the browser blocks the read and the player says
so.

- **GitHub**: link to the raw file; `raw.githubusercontent.com` sends
  `Access-Control-Allow-Origin: *`. The `github.com/OWNER/REPO/blob/...` page is HTML, not the
  file. Raw files of a private repository need a token and do not work.

  ```text
  https://jedi4ever.github.io/keynote-rs/?src=https%3A%2F%2Fraw.githubusercontent.com%2FOWNER%2FREPO%2Fmain%2Ftalk.key
  ```

- **GitHub Pages** sites send `Access-Control-Allow-Origin: *` too.
- **Your own server**: add the header for the decks, e.g. nginx
  `add_header Access-Control-Allow-Origin *;` in the location that serves them.
- Hosts that need a login or a cookie do not work: the player never sends credentials. Use
  postMessage (below) from a page that already has the bytes.

## Iframe

```html
<iframe src="https://jedi4ever.github.io/keynote-rs/?embed=1&amp;src=https%3A%2F%2Fraw.githubusercontent.com%2FOWNER%2FREPO%2Fmain%2Ftalk.key&amp;slide=1"
  width="100%" height="540" style="border:1px solid #ccc"
  sandbox="allow-scripts allow-same-origin allow-downloads allow-popups allow-popups-to-escape-sandbox"
  allow="fullscreen" referrerpolicy="no-referrer" loading="lazy" title="Keynote deck"></iframe>
```

| Token | Why |
| --- | --- |
| `allow-scripts` | the player is JavaScript and a WebAssembly module |
| `allow-same-origin` | the player keeps its own origin, so it can load its module and fill its deck frame. It gives the frame no access to the host page, which is another origin. (Never combine these two tokens for a frame of your *own* origin: that frame could remove its sandbox.) |
| `allow-downloads` | *Markdown* and *download .key* |
| `allow-popups`, `allow-popups-to-escape-sandbox` | *open in full player ↗* opens a normal tab |

`allow="fullscreen"` lets present mode (`P`) fill the screen. Not given, and not needed:
`allow-forms`, `allow-modals`, `allow-top-navigation*`.

## The custom element

```html
<script src="https://jedi4ever.github.io/keynote-rs/embed.js" defer></script>
<keynote-player src="https://raw.githubusercontent.com/OWNER/REPO/main/talk.key"
  slide="1" height="540"></keynote-player>
```

`embed.js` (no dependencies, `web/src/embed.js`, a classic script) defines `<keynote-player>`,
which draws the iframe above in its shadow root:

| Attribute | Default | What |
| --- | --- | --- |
| `src` | none | the deck; relative URLs resolve against the host page; must end up `https:` |
| `slide` | none | the slide shown first |
| `height` | `540` | pixels, 100 to 10000 |
| `title` | `Keynote deck` | the frame's accessible name |
| `player` | the folder `embed.js` was loaded from | another copy of the player |

Without `src` the element shows the embed-mode drop zone and waits for `open()`:

```js
const player = document.querySelector("keynote-player");
player.addEventListener("keynote-opened", (event) => console.log(event.detail)); // {type, slides}
const bytes = await (await fetch("/private/talk.key", { credentials: "include" })).arrayBuffer();
await player.open("talk.key", bytes); // waits for keynote:ready, then transfers the bytes
```

The element re-dispatches the frame's messages as `keynote-ready`, `keynote-opened` and
`keynote-failed` DOM events, after checking they come from its own frame and the player's
origin.

## postMessage protocol

For hosts that have the bytes but cannot (or should not) expose the deck to CORS: a page
behind a login, a deck the host's user picked, generated bytes.

| Direction | Message | When |
| --- | --- | --- |
| player → parent | `{type: "keynote:ready", protocol: 1}` | once, when the player listens (target origin `*`; it says nothing about a deck) |
| parent → player | `{type: "keynote:open", name, bytes}` | any time after `ready`; `bytes` an `ArrayBuffer`, best transferred: `frame.contentWindow.postMessage(msg, "https://jedi4ever.github.io", [msg.bytes])` |
| player → parent | `{type: "keynote:opened", slides}` | the deck the parent sent (or the iframe's `src=`) is shown; `slides` counts the slide frames on the page |
| player → parent | `{type: "keynote:failed"}` | that deck did not open (no reason: it could quote the file) |

The player checks every incoming message exactly: it must come from `window.parent`; the
object must have exactly the keys `type`, `name`, `bytes`; `name` 1 to 255 characters with no
control characters or slashes; `bytes` a non-empty `ArrayBuffer` of at most 512 MiB.
Anything else is ignored silently. Nothing in a message is evaluated or put into the page as
HTML: the deck goes through the same parser and renderer as a dropped file.

**Origins.** The player accepts a deck from a parent of any origin: data only flows in. What
goes out is limited to the messages above, never a deck's text, name, pictures or bytes.
`opened`/`failed` go to the sender's origin for a posted deck (to `*` when that origin is
`null`, a `file://` or sandboxed host), and to `*` for an iframe's `src=` deck. A deck the
reader drops into an embedded player produces no message. Hosts should check that
`event.origin` is the player's origin before trusting `ready`/`opened` (the custom element
does).

## Security summary

ADR 0017 has the decision. The remote fetch happens only for the URL the reader opened (or a
page they visit embeds), without credentials or referrer. The deck page is built by the Rust
renderer (all deck text escaped) and shown in an `<iframe srcdoc>` under a
Content-Security-Policy that allows scripts only from the player's origin (`viewer.js`) and
media only from `blob:`/`data:`. The player page's own policy is a `<meta>` tag (GitHub Pages
cannot send headers); `frame-ancestors` cannot be set that way, so any page may frame the
player: by design, that is what embedding is.
