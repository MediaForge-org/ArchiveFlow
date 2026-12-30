use eframe::egui::{Align, Layout, RichText, Ui};
use egui_extras::TableBuilder;

use crate::theme::{color, ROW_HEIGHT};

const MIN_FILL_WIDTH: f32 = 120.0;

#[derive(Debug, Clone, Copy)]
pub struct Column {
    title: &'static str,
    /// `None` shares the remaining width.
    width: Option<f32>,
}

impl Column {
    pub fn fill(title: &'static str) -> Self {
        Self { title, width: None }
    }

    pub fn fixed(title: &'static str, width: f32) -> Self {
        Self {
            title,
            width: Some(width),
        }
    }
}

/// A virtualized table: `cell(ui, row, column)` runs only for visible rows.
pub fn table(
    ui: &mut Ui,
    id: &str,
    columns: &[Column],
    row_count: usize,
    mut cell: impl FnMut(&mut Ui, usize, usize),
) {
    let mut builder = TableBuilder::new(ui)
        .id_salt(id)
        .striped(true)
        .cell_layout(Layout::left_to_right(Align::Center));
    for column in columns {
        builder = builder.column(match column.width {
            Some(width) => egui_extras::Column::exact(width),
            None => egui_extras::Column::remainder()
                .at_least(MIN_FILL_WIDTH)
                .clip(true),
        });
    }
    builder
        .header(ROW_HEIGHT, |mut header| {
            for column in columns {
                header.col(|ui| {
                    ui.label(RichText::new(column.title).color(color::TEXT_MUTED));
                });
            }
        })
        .body(|body| {
            body.rows(ROW_HEIGHT, row_count, |mut row| {
                let row_index = row.index();
                for column_index in 0..columns.len() {
                    row.col(|ui| cell(ui, row_index, column_index));
                }
            });
        });
}
