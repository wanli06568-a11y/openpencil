//! Stage-only controls share the inspector geometry and palette.
use super::*;
pub(super) fn button(
    cx: &mut PaintCx<'_>,
    t: &Theme,
    m: &Model3d,
    r: Rect,
    c: C,
    zh: bool,
    disabled: bool,
) {
    let part = &m.parts[m.active];
    let fg = if disabled {
        t.muted_foreground
    } else {
        t.foreground
    };
    let word = |en, cn| dual(zh, en, cn);
    match c {
        C::Previous | C::Next | C::Visibility | C::Lock => {
            let (glyph, marked) = match c {
                C::Previous => (Icon::ChevronLeft, false),
                C::Next => (Icon::ChevronRight, false),
                C::Visibility if part.hidden => (Icon::EyeOff, true),
                C::Visibility => (Icon::Eye, false),
                _ if part.locked => (Icon::Lock, true),
                _ => (Icon::LockOpen, false),
            };
            if marked {
                cx.backend.fill_round_rect(r, 6., t.row_selected_primary);
            }
            icon(cx, r, glyph, 16., if marked { t.primary } else { fg });
        }
        C::Add | C::Duplicate | C::Remove => {
            let (i, s) = match c {
                C::Add => (Icon::Plus, word("Add", "添加")),
                C::Duplicate => (Icon::Copy, word("Copy", "复制")),
                _ => (Icon::Trash, word("Delete", "删除")),
            };
            cx.backend.stroke_round_rect(r, 7., t.border, 1.);
            glyph_label(cx, r, i, s, fg);
        }
        C::Reset => glyph_label(
            cx,
            r,
            Icon::RotateCw,
            word("Reset", "复位"),
            t.muted_foreground,
        ),
        C::Spin | C::Shadows | C::Softbox => {
            let (s, on) = if c == C::Softbox {
                (word("Softbox lighting", "柔光棚灯"), m.softbox)
            } else if c == C::Spin {
                (word("Spin", "自转"), m.spin)
            } else {
                (word("Shadows", "阴影"), m.shadows)
            };
            text(cx, slot(r, 2., r.size.x - 37.), s, fg, 12., 0., false);
            let track = Rect::xywh(r.origin.x + r.size.x - 33., center(r).y - 8., 30., 16.);
            cx.backend
                .fill_round_rect(track, 8., if on { t.primary } else { t.input });
            cx.backend.fill_round_rect(
                Rect::xywh(
                    track.origin.x + if on { 16. } else { 2. },
                    track.origin.y + 2.,
                    12.,
                    12.,
                ),
                6.,
                Color::rgb_u8(255, 255, 255),
            );
        }
        C::Color(i) => {
            let d = (r.size.x - 6.).clamp(8., 19.);
            let swatch = |s| Rect {
                origin: center(r) - Point2D::splat(s * 0.5),
                size: Point2D::splat(s),
            };
            let col =
                crate::widgets::property_panel_snapshot::color_from_hex(SWATCHES[i]).unwrap_or(fg);
            cx.backend.fill_round_rect(swatch(d), d / 2., col);
            if part.color.eq_ignore_ascii_case(SWATCHES[i]) {
                cx.backend.stroke_round_rect(swatch(d + 3.), d, fg, 1.4);
            }
        }
        C::FinishType(f) => {
            let selected = part.finish == f;
            cx.backend.fill_round_rect(
                r,
                6.,
                if selected {
                    t.row_selected_primary
                } else {
                    t.muted
                },
            );
            text(
                cx,
                r,
                f.label(zh),
                if selected { t.primary } else { fg },
                11.,
                0.5,
                selected,
            );
        }
        C::Sculpt(relief) => {
            cx.backend.fill_round_rect(r, 6., t.muted);
            let (glyph, label) = if relief {
                (Icon::Layers, word("Relief", "浮雕"))
            } else {
                (Icon::PenTool, word("Sweep", "曲线扫掠"))
            };
            glyph_label(cx, r, glyph, label, fg);
        }
        C::Kind(kind) => {
            let current = part.surface.is_none() && part.kind == kind;
            let ink = if current { t.primary } else { fg };
            cx.backend.fill_round_rect(
                r,
                6.,
                if current {
                    t.row_selected_primary
                } else {
                    t.muted
                },
            );
            let (en, cn, path) = KINDS[kind as usize];
            let label = word(en, cn);
            let label_w = text_metrics::measure_chrome(cx.backend, label, 11.);
            let dx = ((r.size.x - label_w - 20.) * 0.5).max(4.);
            cx.backend
                .stroke_svg_path(path, r.origin + Point2D::new(dx, 7.), 15., ink, 1.35);
            text(
                cx,
                slot(r, dx + 20., r.size.x - dx - 22.),
                label,
                ink,
                11.,
                0.,
                false,
            );
        }
        _ => {}
    }
}
