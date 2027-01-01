//! Keynote 4-5 Instant Alpha (`docs/format/apxl.md`, "Media"): `sf:alpha-mask-path`.

use iwork_testkit::zip_package;
use keynote::{open_bytes, PathOp};

/// The outline is stored in the picture's natural size and read scaled to its frame.
#[test]
fn an_instant_alpha_outline_is_read_scaled_to_the_frame() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:media><sf:geometry><sf:naturalSize sfa:w="400" sfa:h="200"/><sf:size sfa:w="200" sfa:h="50"/><sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
        <sf:content><sf:image-media><sf:filtered-image><sf:unfiltered><sf:size sfa:w="400" sfa:h="200"/><sf:data sf:path="pic.png"/></sf:unfiltered></sf:filtered-image>
          <sf:alpha-mask-path sfa:path="M 0 0 L 400 0 L 400 200 Z"/></sf:image-media></sf:content></sf:media>
      <sf:media><sf:geometry><sf:size sfa:w="50" sfa:h="40"/><sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
        <sf:content><sf:image-media><sf:filtered-image><sf:unfiltered><sf:data sf:path="plain.png"/></sf:unfiltered></sf:filtered-image></sf:image-media></sf:content></sf:media>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let media = &deck.slides()[0].media;
    assert_eq!(
        media[0].cutout.as_deref(),
        Some(
            &[
                PathOp::Move(0.0, 0.0),
                PathOp::Line(200.0, 0.0),
                PathOp::Line(200.0, 50.0),
                PathOp::Close
            ][..]
        )
    );
    assert_eq!(media[1].cutout, None);
}
