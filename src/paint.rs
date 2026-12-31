// Paints shapes with the Mac's own drawing (Core Graphics and Core Text).
use charts::Colour;
use charts::shapes::{Align, Fill, Rect, Shape, Step, Stroke};
use objc2_core_foundation::*;
use objc2_core_graphics::*;
use objc2_core_text::*;
use std::cell::RefCell;
use std::ptr;

/// Where the letters' own line begins below the top of a text, by the size of the font.
const BASE: f64 = 0.98;

/// A font by ten times its size, and whether it is bold.
type Known = ((u32, bool), CFRetained<CTFont>);

#[derive(Default)]
pub struct Fonts(RefCell<Vec<Known>>);

impl Fonts {
    fn get(&self, size: f64, bold: bool) -> CFRetained<CTFont> {
        let key = ((size * 10.0) as u32, bold);
        if let Some(f) = self.0.borrow().iter().find(|f| f.0 == key) {
            return f.1.clone();
        }
        // SAFETY: plain calls with valid arguments; a null matrix is none.
        let f = unsafe {
            let plain = CTFont::new_ui_font_for_language(CTFontUIFontType::System, size, None).unwrap_or_else(|| CTFont::with_name(&CFString::from_static_str("Helvetica Neue"), size, ptr::null()));
            let b = CTFontSymbolicTraits::TraitBold;
            if bold { plain.copy_with_symbolic_traits(0.0, ptr::null(), b, b).unwrap_or(plain) } else { plain }
        };
        self.0.borrow_mut().push((key, f.clone()));
        f
    }

    fn line(&self, text: &str, size: f64, bold: bool, ink: Colour) -> Option<CFRetained<CTLine>> {
        let s = CFMutableAttributedString::new(None, 0)?;
        let ink = colour(ink);
        // SAFETY: the range is the whole string, and each attribute has the type its name asks for.
        unsafe {
            CFMutableAttributedString::replace_string(Some(&s), CFRange { location: 0, length: 0 }, Some(&CFString::from_str(text)));
            let all = CFRange { location: 0, length: text.encode_utf16().count() as isize };
            CFMutableAttributedString::set_attribute(Some(&s), all, Some(kCTFontAttributeName), Some(&self.get(size, bold)));
            CFMutableAttributedString::set_attribute(Some(&s), all, Some(kCTForegroundColorAttributeName), Some(&ink));
            Some(CTLine::with_attributed_string(&s))
        }
    }

    pub fn wide(&self, text: &str, size: f64, bold: bool) -> f64 {
        if text.is_empty() {
            return 0.0;
        }
        // SAFETY: null asks for none of the three heights.
        self.line(text, size, bold, [0; 4]).map_or(0.0, |l| unsafe { l.typographic_bounds(ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) })
    }
}

fn part(c: Colour) -> [f64; 4] {
    c.map(|v| v as f64 / 255.0)
}

fn colour(c: Colour) -> CFRetained<CGColor> {
    let [r, g, b, a] = part(c);
    CGColor::new_generic_rgb(r, g, b, a)
}

/// Paints on `px`, four bytes a pixel, each colour multiplied with its alpha. All 0 is clear.
pub fn paint(shapes: &[Shape], fonts: &Fonts, mut px: Vec<u8>, width: usize, height: usize, scale: f64) -> Option<Vec<u8>> {
    if px.len() != width * height * 4 {
        return None;
    }
    let space = CGColorSpace::new_device_rgb()?;
    // SAFETY: the context writes into `px`, which is that large and lives longer.
    let ctx = unsafe { CGBitmapContextCreate(px.as_mut_ptr().cast(), width, height, 8, width * 4, Some(&space), CGImageAlphaInfo::PremultipliedLast.0) }?;
    let c = Some(&*ctx);
    // Core Graphics counts from the bottom, we from the top.
    CGContext::translate_ctm(c, 0.0, height as f64);
    CGContext::scale_ctm(c, scale, -scale);
    for s in shapes {
        match s {
            Shape::Box { at, round, foot, fill, edge } => {
                CGContext::begin_path(c);
                corners(c, at, *round, *foot);
                filled(c, &space, fill, at);
                if let Some(e) = edge {
                    CGContext::begin_path(c);
                    corners(c, at, *round, *foot);
                    stroked(c, e);
                }
            }
            Shape::Path { steps, fill, edge, glow } => {
                let all = || {
                    CGContext::begin_path(c);
                    for s in steps {
                        match *s {
                            Step::Move(x, y) => CGContext::move_to_point(c, x, y),
                            Step::Line(x, y) => CGContext::add_line_to_point(c, x, y),
                            Step::Curve([a, b, e, f, x, y]) => CGContext::add_curve_to_point(c, a, b, e, f, x, y),
                        }
                    }
                };
                if *fill != Fill::None {
                    all();
                    filled(c, &space, fill, &bounds(steps));
                }
                if let Some(e) = edge {
                    CGContext::save_g_state(c);
                    if *glow > 0.0 {
                        CGContext::set_shadow_with_color(c, CGSize { width: 0.0, height: 0.0 }, glow * scale, Some(&colour(charts::fade(e.colour, 0.6))));
                    }
                    all();
                    stroked(c, e);
                    CGContext::restore_g_state(c);
                }
            }
            Shape::Dot { x, y, r, colour } => {
                let [cr, g, b, a] = part(*colour);
                CGContext::set_rgb_fill_color(c, cr, g, b, a);
                CGContext::fill_ellipse_in_rect(c, CGRect { origin: CGPoint { x: x - r, y: y - r }, size: CGSize { width: r * 2.0, height: r * 2.0 } });
            }
            Shape::Text { text, x, y, size, bold, colour, align } => {
                let Some(l) = fonts.line(text, *size, *bold, *colour) else { continue };
                let wide = fonts.wide(text, *size, *bold);
                let x = match align {
                    Align::Left => *x,
                    Align::Centre => x - wide / 2.0,
                    Align::Right => x - wide,
                };
                CGContext::save_g_state(c);
                // Letters stand on their feet, though we count from the top.
                CGContext::translate_ctm(c, x, y + size * BASE);
                CGContext::scale_ctm(c, 1.0, -1.0);
                CGContext::set_text_position(c, 0.0, 0.0);
                // SAFETY: a line and a context, both alive.
                unsafe { l.draw(&ctx) };
                CGContext::restore_g_state(c);
            }
        }
    }
    drop(ctx);
    Some(px)
}

/// A box, with all corners round or only those at its top.
fn corners(c: Option<&CGContext>, r: &Rect, round: f64, foot: bool) {
    let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.w, r.y + r.h);
    let low = if foot { 0.0 } else { round };
    CGContext::move_to_point(c, x0, y1 - low);
    CGContext::add_arc_to_point(c, x0, y0, x0 + round, y0, round);
    CGContext::add_arc_to_point(c, x1, y0, x1, y0 + round, round);
    CGContext::add_arc_to_point(c, x1, y1, x1 - low, y1, low);
    CGContext::add_arc_to_point(c, x0, y1, x0, y1 - low, low);
    CGContext::close_path(c);
}

fn stroked(c: Option<&CGContext>, e: &Stroke) {
    let [r, g, b, a] = part(e.colour);
    CGContext::set_rgb_stroke_color(c, r, g, b, a);
    CGContext::set_line_width(c, e.width);
    CGContext::set_line_join(c, CGLineJoin::Round);
    let dash = [e.dash.0, e.dash.1];
    // SAFETY: two lengths, or none and a null.
    unsafe { if e.dash.0 > 0.0 { CGContext::set_line_dash(c, 0.0, dash.as_ptr(), 2) } else { CGContext::set_line_dash(c, 0.0, ptr::null(), 0) } };
    CGContext::stroke_path(c);
}

/// Fills the path that was just laid. `at` is where its colours go from and to.
fn filled(c: Option<&CGContext>, space: &CGColorSpace, fill: &Fill, at: &Rect) {
    let (one, two, end) = match *fill {
        Fill::None => return,
        Fill::One(k) => {
            let [r, g, b, a] = part(k);
            CGContext::set_rgb_fill_color(c, r, g, b, a);
            return CGContext::fill_path(c);
        }
        Fill::Down(a, b) => (a, b, CGPoint { x: at.x, y: at.y + at.h }),
        Fill::Across(a, b) => (a, b, CGPoint { x: at.x + at.w, y: at.y }),
    };
    let parts: Vec<f64> = [part(one), part(two)].concat();
    CGContext::save_g_state(c);
    CGContext::clip(c);
    // SAFETY: two colours of four numbers, and two places.
    let g = unsafe { CGGradient::with_color_components(Some(space), parts.as_ptr(), [0.0, 1.0].as_ptr(), 2) };
    CGContext::draw_linear_gradient(c, g.as_deref(), CGPoint { x: at.x, y: at.y }, end, CGGradientDrawingOptions::empty());
    CGContext::restore_g_state(c);
}

fn bounds(steps: &[Step]) -> Rect {
    let all: Vec<(f64, f64)> = steps
        .iter()
        .map(|s| match *s {
            Step::Move(x, y) | Step::Line(x, y) | Step::Curve([_, _, _, _, x, y]) => (x, y),
        })
        .collect();
    let least = |f: fn(&(f64, f64)) -> f64| all.iter().map(f).fold(f64::MAX, f64::min);
    let most = |f: fn(&(f64, f64)) -> f64| all.iter().map(f).fold(f64::MIN, f64::max);
    let (x, y) = (least(|p| p.0), least(|p| p.1));
    Rect { x, y, w: most(|p| p.0) - x, h: most(|p| p.1) - y }
}

pub fn png(mut px: Vec<u8>, width: usize, height: usize) -> Option<Vec<u8>> {
    let space = CGColorSpace::new_device_rgb()?;
    let data = CFMutableData::new(None, 0)?;
    // SAFETY: the context reads `px`, which is that large and lives longer, and the rest are plain calls.
    unsafe {
        let ctx = CGBitmapContextCreate(px.as_mut_ptr().cast(), width, height, 8, width * 4, Some(&space), CGImageAlphaInfo::PremultipliedLast.0)?;
        let image = CGBitmapContextCreateImage(Some(&ctx))?;
        let to = objc2_image_io::CGImageDestination::with_data(&data, &CFString::from_static_str("public.png"), 1, None)?;
        to.add_image(&image, None);
        to.finalize().then(|| data.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_shape_is_painted_in_its_place_and_colour() {
        let (red, blue) = ([200, 40, 20, 255], [20, 40, 200, 255]);
        let (one, down) = (Rect { x: 10.0, y: 10.0, w: 20.0, h: 20.0 }, Rect { x: 40.0, y: 10.0, w: 20.0, h: 80.0 });
        let square = |at, fill| Shape::Box { at, round: 0.0, foot: false, fill, edge: None };
        let shapes = [
            square(one, Fill::One(red)),
            square(down, Fill::Down(red, blue)),
            Shape::Dot { x: 80.0, y: 20.0, r: 10.0, colour: blue },
            Shape::Text { text: "H".into(), x: 80.0, y: 60.0, size: 20.0, bold: true, colour: red, align: Align::Left },
        ];
        let px = paint(&shapes, &Fonts::default(), vec![0; 100 * 100 * 4], 100, 100, 1.0).unwrap();
        let at = |x: usize, y: usize| -> Colour { px[(y * 100 + x) * 4..][..4].try_into().unwrap() };
        let near = |a: Colour, b: Colour| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 6);
        assert!(near(at(20, 20), red), "{:?}", at(20, 20));
        assert!(near(at(50, 11), red) && near(at(50, 88), blue) && near(at(50, 50), [110, 40, 110, 255]), "{:?} {:?} {:?}", at(50, 11), at(50, 50), at(50, 88));
        assert!([(80, 12), (80, 27), (72, 20), (87, 20)].iter().all(|(x, y)| near(at(*x, *y), blue)), "the dot is round");
        // The letter stands within its own height, below the place that it is given.
        let inked: Vec<usize> = (32..100).filter(|y| (70..100).any(|x| at(x, *y)[3] > 0)).collect();
        assert!(inked.len() > 10 && inked[0] >= 60 && inked[inked.len() - 1] < 82, "{inked:?}");
    }
}
