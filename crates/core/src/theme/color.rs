//! A colour as a theme file writes it, the contrast between two, and a colour by its hue,
//! saturation and value, as a colour picker moves it.

/// A colour: sRGB bytes and a straight (not premultiplied) alpha, 255 being opaque.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgba(pub [u8; 4]);

/// A colour by its hue, from 0 to 360 in degrees (360 is 0 again), its saturation and its
/// value, each from 0 to 1. Its alpha is kept apart. The default is black.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

impl Rgba {
    /// The colour by its hue, saturation and value, its alpha left out. A grey, white and black
    /// among them, has a saturation of 0 and a hue of 0.
    pub fn to_hsv(self) -> Hsv {
        let [r, g, b, _] = self.0.map(|byte| f32::from(byte) / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let range = max - min;
        let s = if max > 0.0 { range / max } else { 0.0 };
        let sixths = if range <= 0.0 {
            0.0
        } else if max == r {
            ((g - b) / range).rem_euclid(6.0)
        } else if max == g {
            (b - r) / range + 2.0
        } else {
            (r - g) / range + 4.0
        };
        let h = sixths * 60.0;
        Hsv {
            h: if h < 360.0 { h } else { 0.0 },
            s,
            v: max,
        }
    }

    /// The colour of `hsv` with `alpha`. A hue past 360 or under 0 goes round again, a
    /// saturation or value past its range is held at its end, and what is no number is 0.
    pub fn from_hsv(hsv: Hsv, alpha: u8) -> Rgba {
        let share = |x: f32| if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) };
        let h = if hsv.h.is_finite() {
            hsv.h.rem_euclid(360.0)
        } else {
            0.0
        };
        let (s, v) = (share(hsv.s), share(hsv.v));
        let sixths = h / 60.0;
        let chroma = v * s;
        let x = chroma * (1.0 - (sixths % 2.0 - 1.0).abs());
        let (r, g, b) = match sixths as u8 {
            0 => (chroma, x, 0.0),
            1 => (x, chroma, 0.0),
            2 => (0.0, chroma, x),
            3 => (0.0, x, chroma),
            4 => (x, 0.0, chroma),
            _ => (chroma, 0.0, x),
        };
        let m = v - chroma;
        let byte = |c: f32| ((c + m) * 255.0).round().clamp(0.0, 255.0) as u8;
        Rgba([byte(r), byte(g), byte(b), alpha])
    }

    /// Reads `#RGB`, `#RGBA`, `#RRGGBB` or `#RRGGBBAA`, in either case. Nothing else is a
    /// colour: no name, no space around it.
    pub fn parse(text: &str) -> Option<Rgba> {
        let digits = text.strip_prefix('#')?.as_bytes();
        if !digits.iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        let value = |digit: u8| match digit {
            b'0'..=b'9' => digit - b'0',
            b'a'..=b'f' => digit - b'a' + 10,
            _ => digit - b'A' + 10,
        };
        let mut bytes = [0xff; 4];
        match digits.len() {
            3 | 4 => {
                for (byte, &digit) in bytes.iter_mut().zip(digits) {
                    *byte = value(digit) * 17;
                }
            }
            6 | 8 => {
                for (byte, pair) in bytes.iter_mut().zip(digits.chunks(2)) {
                    *byte = value(pair[0]) * 16 + value(pair[1]);
                }
            }
            _ => return None,
        }
        Some(Rgba(bytes))
    }

    /// The colour as a file writes it: `#rrggbb`, or `#rrggbbaa` when it is not opaque.
    pub fn to_hex(self) -> String {
        let [r, g, b, a] = self.0;
        if a == 0xff {
            format!("#{r:02x}{g:02x}{b:02x}")
        } else {
            format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
        }
    }

    /// The opaque colour this one makes laid over `under`, whose own alpha is not looked at.
    pub fn over(self, under: Rgba) -> Rgba {
        let alpha = u32::from(self.0[3]);
        let mix = |top: u8, below: u8| {
            let sum = u32::from(top) * alpha + u32::from(below) * (255 - alpha);
            ((sum + 127) / 255) as u8
        };
        Rgba([
            mix(self.0[0], under.0[0]),
            mix(self.0[1], under.0[1]),
            mix(self.0[2], under.0[2]),
            0xff,
        ])
    }

    /// The WCAG relative luminance of the colour without its alpha: 0.0 for black, 1.0 for
    /// white.
    pub fn luminance(self) -> f32 {
        let linear = |byte: u8| {
            let c = f32::from(byte) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.0[0]) + 0.7152 * linear(self.0[1]) + 0.0722 * linear(self.0[2])
    }

    /// The WCAG contrast ratio of this colour laid over `under`: 1.0 for none, 21.0 for black
    /// against white.
    pub fn contrast(self, under: Rgba) -> f32 {
        let top = self.over(under).luminance();
        let below = under.luminance();
        (top.max(below) + 0.05) / (top.min(below) + 0.05)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_hex_shapes_are_read_and_nothing_else() {
        assert_eq!(Rgba::parse("#0f8"), Some(Rgba([0x00, 0xff, 0x88, 0xff])));
        assert_eq!(Rgba::parse("#0F8C"), Some(Rgba([0x00, 0xff, 0x88, 0xcc])));
        assert_eq!(Rgba::parse("#3D7FD9"), Some(Rgba([0x3d, 0x7f, 0xd9, 0xff])));
        assert_eq!(Rgba::parse("#3d7fd980").unwrap().to_hex(), "#3d7fd980");
        for bad in [
            "",
            "#",
            "#12",
            "#12345",
            "3d7fd9",
            "#3d7fdg",
            "red",
            "rgb(1,2,3)",
            " #fff",
            "#ffffffffff",
        ] {
            assert_eq!(Rgba::parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn contrast_is_the_wcag_ratio() {
        let black = Rgba([0, 0, 0, 0xff]);
        let white = Rgba([0xff, 0xff, 0xff, 0xff]);
        assert_eq!(black.luminance(), 0.0);
        assert!((white.luminance() - 1.0).abs() < 1e-6);
        assert!((black.contrast(white) - 21.0).abs() < 1e-4);
        assert!((white.contrast(black) - 21.0).abs() < 1e-4);
        let blue = Rgba::parse("#3d7fd9").unwrap();
        assert!((blue.contrast(blue) - 1.0).abs() < 1e-6);

        let half_white = Rgba([0xff, 0xff, 0xff, 0x80]);
        let grey = half_white.over(black);
        assert_eq!(grey, Rgba([0x80, 0x80, 0x80, 0xff]));
        assert_eq!(half_white.contrast(black), grey.contrast(black));
        assert!(half_white.contrast(black) < white.contrast(black));
    }

    #[test]
    fn hsv_goes_both_ways() {
        for rgba in [
            [255, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 128],
            [47, 111, 219, 255],
            [128, 128, 128, 255],
            [0, 0, 0, 255],
            [255, 255, 255, 255],
        ] {
            let colour = Rgba(rgba);
            assert_eq!(Rgba::from_hsv(colour.to_hsv(), rgba[3]), colour);
        }
        assert_eq!(Rgba([47, 111, 219, 255]).to_hsv().h.round(), 218.0);
    }

    #[test]
    fn hsv_holds_every_input_within_its_ranges() {
        let grey = Rgba([128, 128, 128, 255]).to_hsv();
        assert_eq!((grey.h, grey.s), (0.0, 0.0), "a grey has no saturation");
        let hsv = |h, s, v| Hsv { h, s, v };
        let red = Rgba([255, 0, 0, 255]);
        assert_eq!(Rgba::from_hsv(hsv(360.0, 1.0, 1.0), 255), red, "360 is 0");
        assert_eq!(Rgba::from_hsv(hsv(720.0, 2.0, 7.0), 255), red);
        assert_eq!(
            Rgba::from_hsv(hsv(-120.0, 1.0, 1.0), 9),
            Rgba([0, 0, 255, 9])
        );
        assert_eq!(
            Rgba::from_hsv(hsv(0.0, -1.0, -1.0), 255),
            Rgba([0, 0, 0, 255])
        );
        for odd in [
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::MAX,
            -f32::MAX,
        ] {
            for h in [odd, 0.0] {
                let made = Rgba::from_hsv(hsv(h, odd, odd), 255);
                let back = made.to_hsv();
                assert!(
                    back.h.is_finite() && (0.0..360.0).contains(&back.h),
                    "{odd}"
                );
                assert!((0.0..=1.0).contains(&back.s) && (0.0..=1.0).contains(&back.v));
            }
        }
        for byte in 0..=255u8 {
            let back = Rgba([byte, 255 - byte, byte / 2, 255]).to_hsv();
            assert!((0.0..360.0).contains(&back.h), "{byte}: {}", back.h);
        }
    }

    #[test]
    fn an_opaque_colour_is_written_without_its_alpha() {
        assert_eq!(Rgba::parse("#0F8").unwrap().to_hex(), "#00ff88");
        assert_eq!(Rgba::parse("#3d7fd9ff").unwrap().to_hex(), "#3d7fd9");
        assert_eq!(Rgba::parse("#0f8c").unwrap().to_hex(), "#00ff88cc");
    }
}
