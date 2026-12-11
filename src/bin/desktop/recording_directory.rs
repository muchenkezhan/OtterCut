use std::fs;
use std::path::PathBuf;

use anyhow::{Context as _, Result};
#[cfg(any(windows, target_os = "macos"))]
use eframe::egui::{self, Align, Layout, RichText};
use takeseam::i18n::{Locale, key};

fn preference_path() -> Option<PathBuf> {
    Some(takeseam::config_directory()?.join("recording-directory.json"))
}

pub(super) fn saved() -> Option<PathBuf> {
    let path = preference_path()?;
    let directory: PathBuf = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    directory.is_absolute().then_some(directory)
}

pub(super) fn choose(directory: &mut PathBuf, locale: Locale) -> Result<bool> {
    let Some(selected) = rfd::FileDialog::new()
        .set_title(locale.text(key::SOURCE_RECORDING_PATH))
        .set_directory(&*directory)
        .pick_folder()
    else {
        return Ok(false);
    };
    if let Some(path) = preference_path() {
        let parent = path.parent().context("无法确定设置目录")?;
        fs::create_dir_all(parent).context("无法创建设置目录")?;
        let mut staged = tempfile::NamedTempFile::new_in(parent).context("无法保存录像目录设置")?;
        serde_json::to_writer(&mut staged, &selected).context("无法保存录像目录设置")?;
        staged.persist(path).context("无法保存录像目录设置")?;
    }
    *directory = selected;
    Ok(true)
}

#[cfg(any(windows, target_os = "macos"))]
pub(super) fn settings(ui: &mut egui::Ui, directory: &mut PathBuf, can_change: bool) -> Result<()> {
    let locale = Locale::from_context(ui.ctx());
    let colors = crate::ui_theme::palette(ui.ctx());
    let result = ui
        .horizontal(|ui| {
            ui.label(
                RichText::new(locale.text(key::SOURCE_RECORDING_PATH))
                    .size(12.0)
                    .strong(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(locale.text(key::SOURCE_OPEN_FOLDER_SHORT)).clicked() {
                    crate::open(directory)?;
                }
                if ui
                    .add_enabled(
                        can_change,
                        egui::Button::new(locale.text(key::SOURCE_CHANGE_FOLDER)),
                    )
                    .clicked()
                {
                    choose(directory, locale)?;
                }
                Ok(())
            })
            .inner
        })
        .inner;
    let path = directory.to_string_lossy();
    let label = RichText::new(path.as_ref()).size(12.0).color(colors.muted);
    ui.add(egui::Label::new(label).truncate())
        .on_hover_text(path.as_ref());
    result
}
