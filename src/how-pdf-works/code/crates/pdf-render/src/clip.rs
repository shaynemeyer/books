//! Chapter 6: copy-on-write clipping stack with analytic anti-aliased
//! intersection (ISO 32000-2 §8.5.4).

use crate::rasterize::CoverageMask;
use std::rc::Rc;

/// Active clipping state for the current graphics state level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipMask {
    /// Whole viewport is visible; no mask memory allocated.
    Unclipped,
    /// Intersection became empty; every drawing call is skipped cheaply.
    Empty,
    /// Tight-bounded anti-aliased coverage mask (`0..=255`).
    Mask(CoverageMask),
}

impl ClipMask {
    /// Optional tight clip bounding box `(x0, y0, x1, y1)` in device pixels.
    pub fn bounds(&self, view_w: u32, view_h: u32) -> Option<(u32, u32, u32, u32)> {
        match self {
            ClipMask::Unclipped => Some((0, 0, view_w, view_h)),
            ClipMask::Empty => Some((0, 0, 0, 0)),
            ClipMask::Mask(m) => Some((m.x0, m.y0, m.x0 + m.width, m.y0 + m.height)),
        }
    }

    /// Return `None` when unclipped (fast path), or `Some(alpha)` when clipped.
    #[inline]
    pub fn coverage_at(&self, x: u32, y: u32) -> Option<u8> {
        match self {
            ClipMask::Unclipped => None,
            ClipMask::Empty => Some(0),
            ClipMask::Mask(m) => Some(m.at(x, y)),
        }
    }

    /// Shift and crop this clip mask into a sub-window `[x0..x0+w, y0..y0+h]`
    /// (used when entering an offscreen transparency group layer).
    pub fn shifted_to(&self, x0: u32, y0: u32, w: u32, h: u32) -> ClipMask {
        if w == 0 || h == 0 {
            return ClipMask::Empty;
        }
        match self {
            ClipMask::Unclipped => ClipMask::Unclipped,
            ClipMask::Empty => ClipMask::Empty,
            ClipMask::Mask(m) => {
                let ix0 = m.x0.max(x0);
                let iy0 = m.y0.max(y0);
                let ix1 = (m.x0 + m.width).min(x0.saturating_add(w));
                let iy1 = (m.y0 + m.height).min(y0.saturating_add(h));
                if ix0 >= ix1 || iy0 >= iy1 {
                    return ClipMask::Empty;
                }
                let nw = ix1 - ix0;
                let nh = iy1 - iy0;
                let mut alpha = vec![0u8; (nw as usize) * (nh as usize)];
                let mut any = false;
                for ly in 0..nh {
                    let y = iy0 + ly;
                    let dst_row = (ly as usize) * (nw as usize);
                    for lx in 0..nw {
                        let v = m.at(ix0 + lx, y);
                        if v > 0 {
                            any = true;
                        }
                        alpha[dst_row + (lx as usize)] = v;
                    }
                }
                if !any {
                    ClipMask::Empty
                } else {
                    ClipMask::Mask(CoverageMask {
                        x0: ix0 - x0,
                        y0: iy0 - y0,
                        width: nw,
                        height: nh,
                        alpha,
                    })
                }
            }
        }
    }

    /// Intersect this clip with a new rasterized path coverage mask.
    pub fn intersect(&self, incoming: CoverageMask) -> ClipMask {
        if incoming.is_empty() {
            return ClipMask::Empty;
        }
        match self {
            ClipMask::Empty => ClipMask::Empty,
            ClipMask::Unclipped => ClipMask::Mask(incoming),
            ClipMask::Mask(cur) => {
                let ix0 = cur.x0.max(incoming.x0);
                let iy0 = cur.y0.max(incoming.y0);
                let ix1 = (cur.x0 + cur.width).min(incoming.x0 + incoming.width);
                let iy1 = (cur.y0 + cur.height).min(incoming.y0 + incoming.height);
                if ix0 >= ix1 || iy0 >= iy1 {
                    return ClipMask::Empty;
                }
                let w = ix1 - ix0;
                let h = iy1 - iy0;
                let mut alpha = vec![0u8; (w as usize) * (h as usize)];
                let mut any_nonzero = false;
                for ly in 0..h {
                    let y = iy0 + ly;
                    let dst_off = (ly as usize) * (w as usize);
                    for lx in 0..w {
                        let x = ix0 + lx;
                        let a = cur.at(x, y);
                        let b = incoming.at(x, y);
                        let v = if a == 255 {
                            b
                        } else if b == 255 {
                            a
                        } else {
                            ((a as u16 * b as u16 + 127) / 255) as u8
                        };
                        if v > 0 {
                            any_nonzero = true;
                        }
                        alpha[dst_off + (lx as usize)] = v;
                    }
                }
                if !any_nonzero {
                    ClipMask::Empty
                } else {
                    ClipMask::Mask(CoverageMask { x0: ix0, y0: iy0, width: w, height: h, alpha })
                }
            }
        }
    }
}

/// Copy-on-write clip stack matching `q` (`save`) and `Q` (`restore`).
///
/// Cloning an `Rc<ClipMask>` on `save` is O(1) — graphics states that never
/// add a clip pay zero mask allocation cost.
#[derive(Debug, Clone)]
pub struct ClipStack {
    current: Rc<ClipMask>,
    stack: Vec<Rc<ClipMask>>,
}

impl Default for ClipStack {
    fn default() -> Self {
        Self::new()
    }
}

impl ClipStack {
    pub fn new() -> ClipStack {
        ClipStack { current: Rc::new(ClipMask::Unclipped), stack: Vec::new() }
    }

    pub fn current(&self) -> &ClipMask {
        &self.current
    }

    pub fn save(&mut self) {
        self.stack.push(Rc::clone(&self.current));
    }

    pub fn restore(&mut self) {
        if let Some(prev) = self.stack.pop() {
            self.current = prev;
        }
    }

    pub fn intersect(&mut self, incoming: CoverageMask) {
        let next = self.current.intersect(incoming);
        self.current = Rc::new(next);
    }

    /// Replace the active clip mask without pushing onto the stack (used when
    /// entering/leaving a shifted transparency group layer).
    pub(crate) fn replace_current(&mut self, mask: ClipMask) -> Rc<ClipMask> {
        std::mem::replace(&mut self.current, Rc::new(mask))
    }

    pub(crate) fn restore_current(&mut self, prev: Rc<ClipMask>) {
        self.current = prev;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::{Point, Subpath};
    use crate::rasterize::rasterize_mask;
    use pdf_core::interp::FillRule;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> CoverageMask {
        let sp = Subpath {
            points: vec![Point::new(x0, y0), Point::new(x1, y0), Point::new(x1, y1), Point::new(x0, y1)],
            closed: true,
        };
        rasterize_mask(&[sp], FillRule::NonZero, 30, 30, None)
    }

    #[test]
    fn save_intersect_restore_preserves_outer_clip() {
        let mut cs = ClipStack::new();
        cs.intersect(rect(0.0, 0.0, 20.0, 20.0));
        cs.save();
        cs.intersect(rect(10.0, 10.0, 30.0, 30.0));
        assert_eq!(cs.current().coverage_at(5, 5), Some(0));
        assert_eq!(cs.current().coverage_at(15, 15), Some(255));
        assert_eq!(cs.current().coverage_at(25, 25), Some(0));
        cs.restore();
        assert_eq!(cs.current().coverage_at(5, 5), Some(255));
        assert_eq!(cs.current().coverage_at(25, 25), Some(0));
    }

    #[test]
    fn disjoint_intersection_becomes_empty() {
        let mut cs = ClipStack::new();
        cs.intersect(rect(0.0, 0.0, 5.0, 5.0));
        cs.intersect(rect(10.0, 10.0, 15.0, 15.0));
        assert_eq!(*cs.current(), ClipMask::Empty);
    }
}
