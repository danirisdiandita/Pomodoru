//! Linux tray item: a StatusNotifierItem over D-Bus, with the countdown as its Ayatana label.

use futures::channel::mpsc::UnboundedSender;
use gpui::App;
use ksni::menu::{MenuItem, StandardItem};
use ksni::TrayMethods;

use super::{tomato_alpha, Action, View};

pub struct Item(ksni::Handle<Sni>);

pub async fn create(actions: UnboundedSender<Action>) -> Result<Item, String> {
    let sni = Sni { view: View::default(), actions };
    sni.spawn().await.map(Item).map_err(|e| e.to_string())
}

impl Item {
    pub fn show(&mut self, view: &View, cx: &mut App) {
        let (handle, view) = (self.0.clone(), view.clone());
        cx.spawn(async move |_| {
            handle.update(|sni| sni.view = view).await;
        })
        .detach();
    }
}

struct Sni {
    view: View,
    actions: UnboundedSender<Action>,
}

impl Sni {
    fn item(&self, label: &str, enabled: bool, action: Action) -> MenuItem<Self> {
        StandardItem {
            label: label.into(),
            enabled,
            activate: Box::new(move |sni: &mut Self| {
                let _ = sni.actions.unbounded_send(action);
            }),
            ..Default::default()
        }
        .into()
    }
}

impl ksni::Tray for Sni {
    // A click opens the menu, as on macOS.
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "pomodoru".into()
    }

    fn title(&self) -> String {
        "Pomodoru".into()
    }

    /// White, for the dark top bar of GNOME and Ubuntu.
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        const SIZE: usize = 64;
        let data = tomato_alpha::<SIZE>().into_iter().flat_map(|a| [a, 255, 255, 255]).collect();
        vec![ksni::Icon { width: SIZE as i32, height: SIZE as i32, data }]
    }

    fn x_ayatana_label(&self) -> String {
        self.view.label.clone()
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            self.item(&self.view.toggle, true, Action::Toggle),
            self.item("Stop", self.view.stop_enabled, Action::Stop),
            MenuItem::Separator,
            self.item("Open Pomodoru", true, Action::Open),
            self.item("Mini timer", true, Action::Mini),
            MenuItem::Separator,
            self.item("Quit Pomodoru", true, Action::Quit),
        ]
    }
}
