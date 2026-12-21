use gpui::{div, prelude::*, px, Context, Entity, FontWeight, SharedString, Window};
use pomodoru::dates::format_minutes;
use pomodoru::model::{Project, ProjectInput};

use crate::theme::*;
use crate::ui::main_view::MainView;
use crate::ui::text_input::TextInput;
use crate::ui::widgets::*;

const WEEKDAYS: [&str; 7] = ["S", "M", "T", "W", "T", "F", "S"];
const WEEKDAY_NAMES: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

pub struct ProjectForm {
    id: Option<String>,
    name: Entity<TextInput>,
    description: Entity<TextInput>,
    target_minutes: u32,
    weekdays: Vec<u8>,
    error: Option<String>,
    saving: bool,
}

impl ProjectForm {
    fn new(project: Option<&Project>, cx: &mut Context<MainView>) -> Self {
        let name = cx.new(|cx| {
            let mut input = TextInput::new("Project name", cx);
            if let Some(p) = project {
                input.set_text(p.name.clone(), cx);
            }
            input
        });
        let description = cx.new(|cx| {
            let mut input = TextInput::new("Description (optional)", cx);
            if let Some(p) = project {
                input.set_text(p.description.clone(), cx);
            }
            input
        });
        Self {
            id: project.map(|p| p.id.clone()),
            name,
            description,
            target_minutes: project.map(|p| p.target_minutes).unwrap_or(120),
            weekdays: project.map(|p| p.weekdays.clone()).unwrap_or(vec![1, 2, 3, 4, 5]),
            error: None,
            saving: false,
        }
    }

    fn input(&self, cx: &Context<MainView>) -> Result<ProjectInput, String> {
        let name = self.name.read(cx).text().trim().to_string();
        if name.is_empty() || name.chars().count() > 80 {
            return Err("Name must be 1 to 80 characters.".into());
        }
        if self.weekdays.is_empty() {
            return Err("Pick at least one weekday.".into());
        }
        let mut weekdays = self.weekdays.clone();
        weekdays.sort();
        Ok(ProjectInput {
            name,
            description: self.description.read(cx).text().trim().to_string(),
            target_minutes: self.target_minutes,
            weekdays,
        })
    }
}

impl MainView {
    pub fn render_projects(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.read(cx);
        let signed_in = app.signed_in();
        let mut projects = app.cache.projects.clone();
        projects.sort_by_key(|p| (p.archived_at.is_some(), p.name.to_lowercase()));
        let editing = self.form.as_ref().map(|f| f.id.clone());
        let has_projects = !projects.is_empty();

        let list = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(340.))
            .flex_none()
            .children(projects.into_iter().map(|project| {
                let archived = project.archived_at.is_some();
                let selected = editing.as_ref().is_some_and(|id| id.as_deref() == Some(&project.id));
                let days = project
                    .weekdays
                    .iter()
                    .map(|d| WEEKDAY_NAMES[*d as usize % 7])
                    .collect::<Vec<_>>()
                    .join(" ");
                let id = project.id.clone();
                div()
                    .id(SharedString::from(format!("project-row-{}", project.id)))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .p(px(20.))
                    .rounded(RADIUS_CARD)
                    .bg(paper())
                    .border_1()
                    .border_color(if selected { flame() } else { paper() })
                    .shadow(if archived { vec![] } else { shadow_card() })
                    .cursor_pointer()
                    .hover(|s| s.border_color(flame()))
                    .when(archived, |d| d.opacity(0.6))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(TEXT_SUBHEADING)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(project.name.clone()),
                            )
                            .when(archived, |d| d.child(label("Archived"))),
                    )
                    .when(!project.description.is_empty(), |d| {
                        d.child(muted(project.description.clone()))
                    })
                    .child(
                        div()
                            .text_size(TEXT_CAPTION)
                            .text_color(driftwood())
                            .child(format!("{} a day · {days}", format_minutes(project.target_minutes))),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let project = this.app.read(cx).project(&id).cloned();
                        this.form = Some(ProjectForm::new(project.as_ref(), cx));
                        cx.notify();
                    }))
            }));

        let editor = match &self.form {
            Some(form) => self.render_form(form, signed_in, window, cx).into_any_element(),
            None => card()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(div().text_size(TEXT_HEADING).child("Projects set your daily targets"))
                .child(muted(
                    "Each project has a target in minutes for the weekdays you pick. The heatmap fills in as you focus.",
                ))
                .into_any_element(),
        };

        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(eyebrow("Projects"))
                            .child(page_title("What you focus on")),
                    )
                    .child(primary_button("new-project", "New project").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.form = Some(ProjectForm::new(None, cx));
                            cx.notify();
                        },
                    ))),
            )
            .children(self.sync_banner(cx))
            .when(!signed_in, |d| {
                d.child(muted("Projects are edited online. Sign in on the Settings screen."))
            })
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(24.))
                    .when(has_projects, |d| d.child(list))
                    .child(div().flex_1().min_w_0().max_w(px(640.)).child(editor)),
            )
    }

    fn render_form(
        &self,
        form: &ProjectForm,
        signed_in: bool,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let is_new = form.id.is_none();
        let archived = form
            .id
            .as_deref()
            .and_then(|id| self.app.read(cx).project(id))
            .is_some_and(|p| p.archived_at.is_some());
        let target = form.target_minutes;
        card()
            .flex()
            .flex_col()
            .gap(px(20.))
            .child(div().text_size(TEXT_HEADING).child(if is_new {
                "New project"
            } else {
                "Edit project"
            }))
            .child(div().flex().flex_col().gap(px(8.)).child(label("Name")).child(form.name.clone()))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(label("Description"))
                    .child(form.description.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(label("Daily target"))
                    .child(stepper(
                        "target",
                        format_minutes(target),
                        cx.listener(|this, _, _, cx| {
                            if let Some(f) = this.form.as_mut() {
                                f.target_minutes = f.target_minutes.saturating_sub(15);
                            }
                            cx.notify();
                        }),
                        cx.listener(|this, _, _, cx| {
                            if let Some(f) = this.form.as_mut() {
                                f.target_minutes = (f.target_minutes + 15).min(1440);
                            }
                            cx.notify();
                        }),
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(label("Weekdays"))
                    .child(div().flex().gap(px(8.)).children((0..7u8).map(|day| {
                        let on = form.weekdays.contains(&day);
                        div()
                            .id(SharedString::from(format!("weekday-{day}")))
                            .size(px(38.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(RADIUS_PILL)
                            .text_size(TEXT_CAPTION)
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .map(|d| {
                                if on {
                                    d.bg(flame()).text_color(paper())
                                } else {
                                    d.bg(paper()).border_1().border_color(bone()).text_color(stone())
                                }
                            })
                            .child(WEEKDAYS[day as usize])
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(f) = this.form.as_mut() {
                                    match f.weekdays.iter().position(|d| *d == day) {
                                        Some(i) => {
                                            f.weekdays.remove(i);
                                        }
                                        None => f.weekdays.push(day),
                                    }
                                }
                                cx.notify();
                            }))
                    }))),
            )
            .when_some(form.error.clone(), |d, e| {
                d.child(div().text_size(TEXT_CAPTION).text_color(flame()).child(e))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        primary_button("save-project", if form.saving { "Saving…" } else { "Save" })
                            .when(!signed_in, |d| d.opacity(0.5))
                            .on_click(cx.listener(|this, _, _, cx| this.save_form(cx))),
                    )
                    .child(secondary_button("cancel-project", "Cancel").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.form = None;
                            cx.notify();
                        },
                    )))
                    .when(!is_new && !archived, |d| {
                        d.child(div().flex_1()).child(
                            text_link("archive-project", "Archive").on_click(cx.listener(
                                |this, _, _, cx| this.archive_form(cx),
                            )),
                        )
                    }),
            )
    }

    fn save_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.form.as_mut() else { return };
        let input = match form.input(cx) {
            Ok(input) => input,
            Err(e) => {
                if let Some(form) = self.form.as_mut() {
                    form.error = Some(e);
                }
                cx.notify();
                return;
            }
        };
        let id = self.form.as_ref().and_then(|f| f.id.clone());
        let task = self.app.update(cx, |app, cx| app.save_project(id, input, cx));
        self.finish_form_task(task, cx);
    }

    fn archive_form(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.form.as_ref().and_then(|f| f.id.clone()) else { return };
        let task = self.app.update(cx, |app, cx| app.archive_project(id, cx));
        self.finish_form_task(task, cx);
    }

    fn finish_form_task(&mut self, task: gpui::Task<Result<(), String>>, cx: &mut Context<Self>) {
        if let Some(form) = self.form.as_mut() {
            form.saving = true;
            form.error = None;
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(()) => this.form = None,
                    Err(e) => {
                        if let Some(form) = this.form.as_mut() {
                            form.saving = false;
                            form.error = Some(e);
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
