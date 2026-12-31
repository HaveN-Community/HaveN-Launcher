//! Pictures out of the realm's own dots: its letters, plain rectangles and its arrows. The debug display is drawn with it, a few thousand
//! dots once a second, instead of in a web page of its own (that held about 50 MB, beside a game that needs them).
//! One dot is one pixel of the realm: two points on the screen at the normal size.

/// a colour, 0xRRGGBB
pub type Ink = u32;
/// space to ~, nine bytes each: the width, then eight rows of dots (docs/make/letters.py)
const LETTERS: &[u8] = include_bytes!("letters.bin");
pub const HIGH: i32 = 8;

pub struct Canvas {
    pub wide: i32,
    pub high: i32,
    pub dots: Vec<Ink>,
}

fn letter(c: char) -> &'static [u8] {
    let k = (c as usize).checked_sub(32).filter(|k| *k < 95).unwrap_or('?' as usize - 32);
    &LETTERS[k * 9..k * 9 + 9]
}
/// how wide a text is, without the gap after its last letter
pub fn wide(text: &str) -> i32 {
    (text.chars().map(|c| letter(c)[0] as i32).sum::<i32>() - 1).max(0)
}
/// a text in lines no wider than this
pub fn lines(text: &str, room: i32) -> Vec<String> {
    let mut all: Vec<String> = vec![];
    for word in text.split_whitespace() {
        match all.last_mut() {
            Some(l) if wide(&format!("{l} {word}")) <= room => {
                l.push(' ');
                l.push_str(word);
            }
            _ => all.push(word.into()),
        }
    }
    all
}
/// the colour at a place between 0 and 1 of a gradient
pub fn mix(inks: &[Ink], at: f64) -> Ink {
    if inks.len() < 2 {
        return inks.first().copied().unwrap_or(0xffffff);
    }
    let at = at.clamp(0.0, 1.0) * (inks.len() - 1) as f64;
    let n = (at as usize).min(inks.len() - 2);
    let part = |by: u32| {
        let (a, b) = ((inks[n] >> by & 255) as f64, (inks[n + 1] >> by & 255) as f64);
        ((a + (b - a) * (at - n as f64)).round() as u32) << by
    };
    part(16) | part(8) | part(0)
}

impl Canvas {
    pub fn new(wide: i32, high: i32, ink: Ink) -> Canvas {
        Canvas { wide, high, dots: vec![ink; (wide * high) as usize] }
    }
    pub fn rect(&mut self, x: i32, y: i32, wide: i32, high: i32, ink: Ink) {
        for row in y.max(0)..(y + high).min(self.high) {
            let from = (row * self.wide + x.clamp(0, self.wide)) as usize;
            let to = (row * self.wide + (x + wide).clamp(0, self.wide)) as usize;
            if from < to {
                self.dots[from..to].fill(ink);
            }
        }
    }
    /// a line around everything, in a gradient from left to right
    pub fn edge(&mut self, inks: &[Ink]) {
        let (w, h) = (self.wide, self.high);
        for x in 0..w {
            let ink = mix(inks, x as f64 / (w - 1).max(1) as f64);
            let sides = if x == 0 || x == w - 1 { h } else { 1 };
            self.rect(x, 0, 1, sides, ink);
            self.rect(x, h - 1, 1, 1, ink);
        }
    }
    /// letters with their dark foot, `size` dots for each of theirs. More than one colour: a gradient over the whole text
    pub fn text(&mut self, x: i32, y: i32, text: &str, size: i32, inks: &[Ink]) {
        let all = (wide(text) * size).max(1) as f64;
        for foot in [true, false] {
            let mut at = 0;
            for c in text.chars() {
                let dots = letter(c);
                for (row, bits) in dots[1..].iter().enumerate() {
                    for col in (0..8).filter(|col| bits & 128 >> col != 0) {
                        let left = at + col * size;
                        let by = if foot { (size + 1) / 2 } else { 0 };
                        let ink = if foot { 0x26272b } else { mix(inks, left as f64 / all) };
                        self.rect(x + left + by, y + row as i32 * size + by, size, size, ink);
                    }
                }
                at += dots[0] as i32 * size;
            }
        }
    }
    /// the same, ending at `right`
    pub fn text_to(&mut self, right: i32, y: i32, text: &str, inks: &[Ink]) {
        self.text(right - wide(text), y, text, 1, inks);
    }
    /// a small sign of rows like "..##.."
    pub fn sign(&mut self, x: i32, y: i32, rows: &[&str], ink: Ink) {
        for (dy, ink) in [(1, 0x26272b), (0, ink)] {
            for (r, row) in rows.iter().enumerate() {
                for (c, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                    self.rect(x + c as i32, y + r as i32 + dy, 1, 1, ink);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_have_their_width() {
        assert_eq!(LETTERS.len(), 95 * 9);
        assert_eq!((wide("H"), wide("1"), wide(" "), wide("HaveN"), wide("")), (5, 3, 3, 29, 0));
        assert_eq!(wide("\u{1f600}"), wide("?"), "a letter the realm does not have");
    }

    #[test]
    fn long_texts_break_between_words() {
        assert_eq!(lines("the memory is full", 66), ["the memory", "is full"]);
        assert_eq!(lines("onelongword", 10), ["onelongword"]);
        assert!(lines("", 50).is_empty());
    }

    #[test]
    fn nothing_is_drawn_beside_the_picture() {
        let mut c = Canvas::new(10, 6, 0);
        c.rect(-5, -5, 100, 7, 1);
        c.text(-3, 2, "Haven", 3, &[0xffffff]);
        c.sign(8, 4, &["####", "####"], 2);
        c.edge(&[1, 2, 3]);
        assert_eq!(c.dots.len(), 60);
    }

    #[test]
    fn a_gradient_begins_and_ends_with_its_colours() {
        assert_eq!((mix(&[0x000000, 0xff8000], 0.0), mix(&[0x000000, 0xff8000], 1.0), mix(&[0x000000, 0xff8000], 0.5)), (0, 0xff8000, 0x804000));
        assert_eq!((mix(&[7], 0.3), mix(&[], 0.3)), (7, 0xffffff));
    }
}
