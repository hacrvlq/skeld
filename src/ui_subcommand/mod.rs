pub mod tui;

use std::{collections::HashSet, process::ExitCode};

use self::tui::{ProjectButton, ProjectsSection, TuiData, UiError};
use crate::{
    GenericResult,
    parsing::{ParseContext, RawProjectData},
};

#[derive(Clone, Debug)]
pub struct UiConfig {
    pub banner: String,
    pub project_button_width: u32,
    pub display_project_time: bool,
    pub colorscheme: tui::Colorscheme,
    pub keybinds: Vec<tui::Keybind>,
}

pub fn run(
    ui_config: UiConfig,
    global_project_data: RawProjectData,
    parse_ctx: &mut ParseContext,
) -> GenericResult<ExitCode> {
    let bookmarks = parse_ctx.get_bookmarks()?;
    let projects = parse_ctx.get_projects()?;

    let mut numeric_keybinds = Iterator::chain(bookmarks.iter(), projects.iter())
        .filter_map(|data| data.keybind.clone())
        .filter_map(parse_str_as_num)
        .collect::<HashSet<_>>();

    let projects_sections = [("Bookmarks", bookmarks), ("Projects", projects)]
        .into_iter()
        .map(|(heading, projects)| {
            let buttons = projects.into_iter().map(|project| ProjectButton {
                keybind: project.keybind.clone().unwrap_or_else(|| {
                    let first_unused_num = (1..).find(|i| !numeric_keybinds.contains(i)).unwrap();
                    numeric_keybinds.insert(first_unused_num);
                    first_unused_num.to_string()
                }),
                project_name: project.name.clone(),
                project_time: ui_config
                    .display_project_time
                    .then(|| crate::time_tracking::get_time_of_project(&project.name))
                    .flatten(),
                project,
            });

            let (mut buttons_numerical, mut buttons_rest): (Vec<_>, Vec<_>) =
                buttons.partition(|button| parse_str_as_num(&button.keybind).is_some());
            buttons_numerical.sort_by_key(|button| parse_str_as_num(&button.keybind).unwrap());
            buttons_rest
                .sort_by(|a, b| (a.keybind.len(), &a.keybind).cmp(&(b.keybind.len(), &b.keybind)));
            let buttons = [buttons_rest, buttons_numerical].concat();

            ProjectsSection {
                heading: heading.to_string(),
                buttons,
            }
        })
        .filter(|section| !section.buttons.is_empty());

    let tui_data = TuiData {
        keybinds: ui_config.keybinds,
        colorscheme: ui_config.colorscheme,
        banner: ui_config.banner.clone(),
        sections: projects_sections.collect(),
        project_button_width: ui_config.project_button_width,
    };

    tui::run(&tui_data, global_project_data, parse_ctx).map_err(|err| match err {
        UiError::NoTty => "The skeld ui can only be used in a tty.".into(),
        UiError::IoError(err) => {
            format!("An IO error occurred while rendering the tui: {err}").into()
        }
        UiError::Other(err) => err,
    })
}
// Parse str as a positive number, disallowing a leading '+'.
fn parse_str_as_num(str: impl AsRef<str>) -> Option<u64> {
    let str = str.as_ref();
    if str.starts_with('+') {
        None
    } else {
        str.parse::<u64>().ok()
    }
}
