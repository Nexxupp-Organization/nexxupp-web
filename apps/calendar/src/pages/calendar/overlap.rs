use chrono::NaiveDate;

use crate::api::EventResponse;

use super::time::{SLOT_MINUTES, event_visible_segment, parse_naive};

#[derive(Clone, PartialEq)]
pub struct PositionedEvent {
    pub event: EventResponse,
    pub day_index: i32,
    pub top_px: f64,
    pub height_px: f64,
    pub color: String,
    pub col: usize,
    pub col_count: usize,
}

const SLOT_HEIGHT: f64 = 48.0;

pub fn slot_height_scaled(zoom: f64) -> f64 {
    SLOT_HEIGHT * zoom.clamp(0.35, 3.0)
}

pub fn layout_day_events(
    day_index: i32,
    day_date: NaiveDate,
    events: &[EventResponse],
    color_for: impl Fn(&EventResponse) -> String,
) -> Vec<PositionedEvent> {
    let mut items: Vec<_> = events
        .iter()
        .filter_map(|event| {
            let start_dt = parse_naive(&event.start_at)?;
            let end_dt = parse_naive(&event.end_at)?;
            let (within_day, height_min) = event_visible_segment(day_date, start_dt, end_dt)?;
            Some((
                event.clone(),
                within_day,
                within_day + height_min,
                (within_day as f64 / SLOT_MINUTES as f64) * SLOT_HEIGHT,
                ((height_min.max(SLOT_MINUTES) as f64) / SLOT_MINUTES as f64) * SLOT_HEIGHT,
                color_for(event),
            ))
        })
        .collect();

    items.sort_by_key(|(_, start, _, _, _, _)| *start);

    let mut columns: Vec<Vec<usize>> = Vec::new();
    let mut placed: Vec<(usize, usize)> = Vec::with_capacity(items.len());

    for (idx, (_, start, end, _, _, _)) in items.iter().enumerate() {
        let mut col = 0usize;
        loop {
            if col >= columns.len() {
                columns.push(vec![idx]);
                placed.push((idx, col));
                break;
            }
            let overlaps = columns[col].iter().any(|&other| {
                let (_, o_start, o_end, _, _, _) = &items[other];
                *start < *o_end && *end > *o_start
            });
            if !overlaps {
                columns[col].push(idx);
                placed.push((idx, col));
                break;
            }
            col += 1;
        }
    }

    let mut col_counts = vec![1usize; items.len()];
    for (idx, col) in &placed {
        let (_, start, end, _, _, _) = &items[*idx];
        let mut max_col = *col;
        for (other, other_col) in &placed {
            if other == idx {
                continue;
            }
            let (_, o_start, o_end, _, _, _) = &items[*other];
            if *start < *o_end && *end > *o_start {
                max_col = max_col.max(*other_col);
            }
        }
        let group_cols = max_col + 1;
        for (other, _other_col) in &placed {
            let (_, o_start, o_end, _, _, _) = &items[*other];
            if *start < *o_end && *end > *o_start {
                col_counts[*other] = col_counts[*other].max(group_cols);
            }
        }
        col_counts[*idx] = col_counts[*idx].max(group_cols);
    }

    placed
        .into_iter()
        .map(|(idx, col)| {
            let (event, _, _, top, height, color) = items[idx].clone();
            PositionedEvent {
                event,
                day_index,
                top_px: top,
                height_px: height,
                color,
                col,
                col_count: col_counts[idx].max(1),
            }
        })
        .collect()
}
