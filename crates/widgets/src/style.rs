//! What the shared picker frame does not style, in the colors of the ARGVUS
//! theme.

use argvus_files_core::folder_colors::Rgb;
use argvus_theme::Theme;
use gtk::prelude::*;
use ratatui::style::Color;

pub fn install(window: &impl IsA<gtk::Widget>) {
  let theme = Theme::load();
  let accent = css_color(theme.accent);
  let on_accent = css_color(theme.selected_foreground);
  let error = css_color(theme.error);
  let muted = css_color(theme.muted);
  let surface = css_color(theme.surface);
  let text = css_color(theme.foreground);
  let radius = if theme.rounded_corners { "8px" } else { "0" };
  let css = format!(
    "
    .argvus-picker.files-window .panel {{ padding: 12px 16px; }}
    .argvus-picker button.files-button {{ background: alpha(currentColor, .06); background-image: none; box-shadow: none; color: inherit; border: 1px solid alpha(currentColor, .22); border-radius: {radius}; padding: 6px 14px; }}
    .argvus-picker button.files-icon {{ background: transparent; border-color: transparent; padding: 6px; min-width: 24px; min-height: 24px; }}
    .argvus-picker button.files-step {{ background: transparent; border-color: transparent; padding: 4px 8px; }}
    .argvus-picker .files-current {{ color: {accent}; font-weight: bold; }}
    .argvus-picker button.files-button:hover {{ background: alpha(currentColor, .15); }}
    .argvus-picker button.files-button:disabled {{ opacity: .45; }}
    .argvus-picker button.files-button.files-active {{ background: alpha({accent}, .25); }}
    .argvus-picker button.files-button.files-accept {{ background: {accent}; color: {on_accent}; border-color: {accent}; font-weight: bold; }}
    .argvus-picker button.files-button.files-danger {{ color: {error}; border-color: {error}; }}
    .argvus-picker button.files-button:focus-visible {{ outline: 2px solid {accent}; outline-offset: 1px; }}
    .argvus-picker entry.files-entry {{ background: alpha(currentColor, .06); color: inherit; border: 1px solid alpha(currentColor, .35); border-radius: {radius}; padding: 6px 10px; box-shadow: none; }}
    .argvus-picker entry.files-entry:focus-within {{ outline: 2px solid {accent}; outline-offset: 1px; }}
    .argvus-picker entry > text > selection {{ background: {accent}; color: {on_accent}; }}
    .argvus-picker .files-places row {{ padding: 6px 10px; border-color: transparent; }}
    .argvus-picker .files-content {{ border-left: 1px solid alpha(currentColor, .22); padding-left: 12px; }}
    .argvus-picker .files-content:dir(rtl) {{ border-left: 0; padding-left: 0; border-right: 1px solid alpha(currentColor, .22); padding-right: 12px; }}
    .argvus-picker columnview, .argvus-picker columnview listview, .argvus-picker gridview {{ background: transparent; color: inherit; }}
    .argvus-picker columnview header button {{ background: transparent; background-image: none; box-shadow: none; color: inherit; border: 0; border-bottom: 1px solid alpha(currentColor, .3); border-radius: 0; font-weight: bold; }}
    .argvus-picker columnview header button:hover {{ background: alpha(currentColor, .1); }}
    .argvus-picker columnview listview row {{ border: 1px solid transparent; border-radius: {radius}; padding: 0; }}
    .argvus-picker columnview listview row cell {{ padding: 6px 8px; }}
    .argvus-picker gridview child {{ border: 1px solid transparent; border-radius: {radius}; padding: 8px 4px; margin: 2px; }}
    .argvus-picker columnview listview row:hover, .argvus-picker gridview child:hover {{ background: alpha(currentColor, .08); }}
    .argvus-picker columnview listview row:selected, .argvus-picker gridview child:selected {{ background: alpha({accent}, .23); border-color: {accent}; color: inherit; }}
    .argvus-picker columnview listview row:focus-visible, .argvus-picker gridview child:focus-visible {{ outline: 2px solid {accent}; outline-offset: -2px; }}
    .argvus-picker rubberband {{ background: alpha({accent}, .2); border: 1px solid {accent}; }}
    .argvus-picker dropdown > button {{ background: alpha(currentColor, .06); background-image: none; box-shadow: none; color: inherit; border: 1px solid alpha(currentColor, .22); border-radius: {radius}; }}
    .argvus-picker dropdown > button:focus-visible, .argvus-picker checkbutton:focus-visible {{ outline: 2px solid {accent}; outline-offset: 1px; }}
    .argvus-picker checkbutton check:checked {{ background: {accent}; background-image: none; color: {on_accent}; border-color: {accent}; }}
    .argvus-picker .files-section {{ opacity: .65; font-size: .85em; font-weight: bold; padding: 10px 10px 2px; }}
    .argvus-picker button.files-eject {{ padding: 0 4px; min-height: 18px; min-width: 18px; }}
    .argvus-picker .files-cut {{ opacity: .45; }}
    .argvus-picker .files-link {{ font-style: italic; }}
    .argvus-picker .files-broken {{ color: {error}; }}
    .argvus-picker *:drop(active) {{ border-color: transparent; box-shadow: none; outline: none; }}
    .argvus-picker stack:drop(active) {{ box-shadow: inset 0 0 0 1px {accent}; }}
    .argvus-picker .files-drop {{ background: alpha({accent}, .3); outline: 2px solid {accent}; outline-offset: -2px; border-radius: {radius}; }}
    .argvus-picker button.files-button.toggle:checked, .argvus-picker button.files-button:checked {{ background: alpha({accent}, .3); border-color: {accent}; }}
    .argvus-picker .files-pane-name {{ padding: 4px 8px; border-bottom: 2px solid alpha(currentColor, .2); }}
    .argvus-picker .files-pane-name.files-current {{ border-bottom-color: {accent}; }}
    .argvus-picker menubutton.files-menu > button {{ background: transparent; background-image: none; box-shadow: none; color: inherit; border: 1px solid transparent; border-radius: {radius}; padding: 6px; }}
    .argvus-picker menubutton.files-menu > button:hover {{ background: alpha(currentColor, .15); }}
    .argvus-picker menubutton.files-menu > button:focus-visible {{ outline: 2px solid {accent}; outline-offset: 1px; }}
    .argvus-picker notebook.files-tabs, .argvus-picker notebook.files-tabs > stack {{ background: transparent; }}
    .argvus-picker notebook.files-tabs > header {{ background: transparent; border: 0; box-shadow: none; padding: 0 0 6px; }}
    .argvus-picker notebook.files-tabs > header tab {{ color: inherit; opacity: .75; background: alpha(currentColor, .06); border: 1px solid transparent; box-shadow: none; border-radius: {radius}; padding: 2px 4px 2px 12px; margin: 0 2px; min-height: 0; outline: none; }}
    .argvus-picker notebook.files-tabs > header tab:checked {{ opacity: 1; background: alpha({accent}, .25); border-color: {accent}; }}
    .argvus-picker notebook.files-tabs > header tab:focus-visible {{ outline: 2px solid {accent}; }}
    .argvus-picker notebook.files-tabs > header tab button.files-icon {{ padding: 2px; min-width: 18px; min-height: 18px; }}
    .argvus-picker progressbar.files-progress trough {{ background: alpha(currentColor, .15); border: 0; min-height: 6px; }}
    .argvus-picker progressbar.files-progress progress {{ background: {accent}; border: 0; min-height: 6px; }}
    .argvus-picker checkbutton check {{ background: transparent; background-image: none; box-shadow: none; color: transparent; border: 1px solid alpha(currentColor, .6); }}
    .argvus-picker checkbutton:not(:checked) check {{ border-color: {muted}; }}
    .argvus-picker popover.menu > contents {{ background: {surface}; color: {text}; border: 1px solid {accent}; border-radius: {radius}; box-shadow: none; padding: 4px; font: inherit; }}
    .argvus-picker popover.menu modelbutton {{ border-radius: {radius}; padding: 4px 10px; min-height: 22px; }}
    .argvus-picker popover.menu modelbutton:hover, .argvus-picker popover.menu modelbutton:selected, .argvus-picker popover.menu modelbutton:focus {{ background: alpha({accent}, .3); color: {text}; }}
    .argvus-picker popover.menu modelbutton accelerator {{ color: {muted}; }}
    .argvus-picker popover.menu separator {{ background: alpha(currentColor, .2); margin: 4px 2px; }}
    .argvus-picker flowbox.files-colors > flowboxchild {{ border: 1px solid transparent; border-radius: {radius}; padding: 10px 6px; }}
    .argvus-picker flowbox.files-colors > flowboxchild:hover {{ background: alpha(currentColor, .08); }}
    .argvus-picker flowbox.files-colors > flowboxchild:selected {{ background: alpha({accent}, .23); border-color: {accent}; color: inherit; }}
    .argvus-picker flowbox.files-colors > flowboxchild:focus-visible {{ outline: 2px solid {accent}; outline-offset: -2px; }}
    .argvus-picker .files-notice {{ color: {error}; font-weight: bold; }}
    "
  );
  let provider = gtk::CssProvider::new();
  provider.load_from_string(&css);
  gtk::style_context_add_provider_for_display(
    &window.display(),
    &provider,
    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
  );
}

/// A theme color for CSS. Themes give RGB; anything else follows the text.
fn css_color(color: Color) -> String {
  rgb(color).map_or_else(
    || "currentColor".to_owned(),
    |[red, green, blue]| format!("#{red:02x}{green:02x}{blue:02x}"),
  )
}

pub fn rgb(color: Color) -> Option<Rgb> {
  match color {
    Color::Rgb(red, green, blue) => Some([red, green, blue]),
    _ => None,
  }
}
