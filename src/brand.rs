//! The shortcut, PE file and window all use the same multi-resolution crest.
use macroquad::{miniquad::conf::Icon, prelude::Image};
const CREST: &[u8] = include_bytes!("../assets/embervale.ico");

fn frame<const N: usize>(edge: u8) -> [u8; N] {
    let count = u16::from_le_bytes(CREST[4..6].try_into().unwrap()) as usize;
    let info = CREST[6..6 + 16 * count]
        .chunks_exact(16)
        .find(|e| e[0] == edge && e[1] == edge)
        .expect("Missing Embervale icon size");
    let n = u32::from_le_bytes(info[8..12].try_into().unwrap()) as usize;
    let start = u32::from_le_bytes(info[12..16].try_into().unwrap()) as usize;
    let image =
        Image::from_file_with_format(&CREST[start..start + n], None).expect("Invalid icon PNG");
    assert_eq!((image.width, image.height), (edge as u16, edge as u16));
    image
        .bytes
        .try_into()
        .ok()
        .expect("Incorrect icon byte count")
}

pub fn icon() -> Icon {
    Icon {
        small: frame(16),
        medium: frame(32),
        big: frame(64),
    }
}

#[test]
fn crest_uses_transparent_edges_and_opaque_interior() {
    let icon = icon();
    for pixels in [&icon.small[..], &icon.medium[..], &icon.big[..]] {
        // Downsampling a 16px crest leaves a small antialiasing fringe.
        assert!(pixels[3] <= 4);
        assert!(pixels.chunks_exact(4).filter(|p| p[3] >= 250).count() > pixels.len() / 12);
    }
}
