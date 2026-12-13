use crate::state::{contrast_fg, contrast_muted, is_daytime, ClockEntry};
use chrono::{DateTime, Local, Offset, Timelike, Utc};
use egui::{Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

pub enum ClockAction {
    None,
    Remove,
    OpenSearch,
    OpenSettings,
    DragStarted,
}

/// Renders a minimalist digital clock card with Day/Night coloring.
/// Hovering reveals '+', '⚙', and '×' buttons on every tile, and dragging reorders tiles.
pub fn draw_clock_card(
    ui: &mut Ui,
    entry: &ClockEntry,
    now_utc: DateTime<Utc>,
    day_color: [u8; 3],
    night_color: [u8; 3],
    use_24h: bool,
    is_being_dragged: bool,
) -> (Rect, ClockAction) {
    let card_size = Vec2::new(164.0, 108.0);
    let (card_rect, card_response) = ui.allocate_exact_size(card_size, Sense::click_and_drag());

    let Some(tz) = entry.parse_tz() else {
        return (card_rect, ClockAction::None);
    };

    let local_dt = now_utc.with_timezone(&tz);
    let sys_local_date = now_utc.with_timezone(&Local).date_naive();
    let city_date = local_dt.date_naive();
    let day_label = if city_date == sys_local_date {
        "Today"
    } else if city_date > sys_local_date {
        "Tomorrow"
    } else {
        "Yesterday"
    };

    let hour = local_dt.hour();
    let is_day = is_daytime(hour);
    let bg_rgb = if is_day { day_color } else { night_color };
    let bg_color = if is_being_dragged {
        Color32::from_rgba_unmultiplied(bg_rgb[0], bg_rgb[1], bg_rgb[2], 170)
    } else {
        Color32::from_rgb(bg_rgb[0], bg_rgb[1], bg_rgb[2])
    };
    let fg_color = contrast_fg(bg_rgb);
    let muted_color = contrast_muted(bg_rgb);

    let painter = ui.painter_at(card_rect);

    // Minimalist rounded card
    painter.rect_filled(card_rect, Rounding::same(14.0), bg_color);
    painter.rect_stroke(
        card_rect,
        Rounding::same(14.0),
        Stroke::new(
            if is_being_dragged { 2.0_f32 } else { 1.0_f32 },
            if is_being_dragged {
                Color32::from_rgb(52, 120, 246)
            } else {
                fg_color.linear_multiply(0.14)
            },
        ),
    );

    // City name (top-left)
    painter.text(
        Pos2::new(card_rect.left() + 14.0, card_rect.top() + 14.0),
        Align2::LEFT_TOP,
        &entry.city,
        FontId::proportional(14.0),
        fg_color,
    );

    // Large minimalist digital time (center)
    let time_str = if use_24h {
        local_dt.format("%H:%M").to_string()
    } else {
        local_dt.format("%I:%M %p").to_string()
    };
    let time_size = if use_24h { 32.0 } else { 24.0 };
    painter.text(
        Pos2::new(card_rect.center().x, card_rect.center().y + 4.0),
        Align2::CENTER_CENTER,
        time_str,
        FontId::monospace(time_size),
        fg_color,
    );

    // Offset & Day label (bottom)
    let offset_secs = local_dt.offset().fix().local_minus_utc();
    let offset_sign = if offset_secs >= 0 { "+" } else { "-" };
    let abs_secs = offset_secs.abs();
    let off_h = abs_secs / 3600;
    let off_m = (abs_secs % 3600) / 60;
    let offset_str = if off_m == 0 {
        format!("UTC{}{}", offset_sign, off_h)
    } else {
        format!("UTC{}{}:{:02}", offset_sign, off_h, off_m)
    };
    let sub_label = format!("{} · {}", day_label, offset_str);
    painter.text(
        Pos2::new(card_rect.center().x, card_rect.bottom() - 12.0),
        Align2::CENTER_BOTTOM,
        sub_label,
        FontId::proportional(10.5),
        muted_color,
    );

    let mut action = if card_response.drag_started() {
        ClockAction::DragStarted
    } else {
        ClockAction::None
    };

    // Hover controls on every tile: '+', '⚙', '×'
    let is_hovered = card_response.hovered() || ui.rect_contains_pointer(card_rect);
    if is_hovered && !is_being_dragged {
        let btn_y = card_rect.top() + 15.0;
        let close_center = Pos2::new(card_rect.right() - 14.0, btn_y);
        let gear_center = Pos2::new(card_rect.right() - 36.0, btn_y);
        let plus_center = Pos2::new(card_rect.right() - 58.0, btn_y);

        // '+' button
        let plus_resp = ui.interact(
            Rect::from_center_size(plus_center, Vec2::splat(18.0)),
            ui.id().with(("plus_clock", &entry.city, &entry.tz_name)),
            Sense::click(),
        );
        painter.circle_filled(
            plus_center,
            8.5,
            if plus_resp.hovered() {
                Color32::from_rgb(52, 120, 246)
            } else {
                fg_color.linear_multiply(0.18)
            },
        );
        painter.text(
            plus_center,
            Align2::CENTER_CENTER,
            "+",
            FontId::proportional(13.0),
            if plus_resp.hovered() { Color32::WHITE } else { fg_color },
        );
        if plus_resp.clicked() {
            action = ClockAction::OpenSearch;
        }

        // '⚙' button
        let gear_resp = ui.interact(
            Rect::from_center_size(gear_center, Vec2::splat(18.0)),
            ui.id().with(("gear_clock", &entry.city, &entry.tz_name)),
            Sense::click(),
        );
        painter.circle_filled(
            gear_center,
            8.5,
            if gear_resp.hovered() {
                Color32::from_rgb(52, 120, 246)
            } else {
                fg_color.linear_multiply(0.18)
            },
        );
        painter.text(
            gear_center,
            Align2::CENTER_CENTER,
            "⚙",
            FontId::proportional(11.5),
            if gear_resp.hovered() { Color32::WHITE } else { fg_color },
        );
        if gear_resp.clicked() {
            action = ClockAction::OpenSettings;
        }

        // '×' button
        let close_resp = ui.interact(
            Rect::from_center_size(close_center, Vec2::splat(18.0)),
            ui.id().with(("close_clock", &entry.city, &entry.tz_name)),
            Sense::click(),
        );
        let btn_bg = if close_resp.hovered() {
            Color32::from_rgb(220, 53, 69)
        } else {
            fg_color.linear_multiply(0.18)
        };
        let btn_fg = if close_resp.hovered() {
            Color32::WHITE
        } else {
            fg_color
        };
        painter.circle_filled(close_center, 8.5, btn_bg);
        let cross = 3.4;
        painter.line_segment(
            [
                Pos2::new(close_center.x - cross, close_center.y - cross),
                Pos2::new(close_center.x + cross, close_center.y + cross),
            ],
            Stroke::new(1.6_f32, btn_fg),
        );
        painter.line_segment(
            [
                Pos2::new(close_center.x + cross, close_center.y - cross),
                Pos2::new(close_center.x - cross, close_center.y + cross),
            ],
            Stroke::new(1.6_f32, btn_fg),
        );
        if close_resp.clicked() {
            action = ClockAction::Remove;
        }
    }

    (card_rect, action)
}
