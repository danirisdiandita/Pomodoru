//! macOS menu bar item through tray-icon.

use futures::channel::mpsc::UnboundedSender;
use gpui::App;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use super::{tomato_alpha, Action, View};

const MENU: [(&str, Action); 5] = [
    ("toggle", Action::Toggle),
    ("stop", Action::Stop),
    ("open", Action::Open),
    ("mini", Action::Mini),
    ("quit", Action::Quit),
];

pub struct Item {
    icon: TrayIcon,
    toggle: MenuItem,
    stop: MenuItem,
}

pub async fn create(actions: UnboundedSender<Action>) -> Result<Item, String> {
    let toggle = MenuItem::with_id("toggle", "Start focus", true, None);
    let stop = MenuItem::with_id("stop", "Stop", false, None);
    let menu = Menu::new();
    menu.append_items(&[
        &toggle,
        &stop,
        &PredefinedMenuItem::separator(),
        &MenuItem::with_id("open", "Open Pomodoru", true, None),
        &MenuItem::with_id("mini", "Mini timer", true, None),
        &PredefinedMenuItem::separator(),
        &MenuItem::with_id("quit", "Quit Pomodoru", true, None),
    ])
    .map_err(|e| e.to_string())?;
    let icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon(tomato())
        .with_icon_as_template(true)
        .with_tooltip("Pomodoru")
        .build()
        .map_err(|e| e.to_string())?;
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if let Some((_, action)) = MENU.iter().find(|(id, _)| event.id.as_ref() == *id) {
            let _ = actions.unbounded_send(*action);
        }
    }));
    Ok(Item { icon, toggle, stop })
}

impl Item {
    pub fn show(&mut self, view: &View, _cx: &mut App) {
        self.toggle.set_text(&view.toggle);
        self.stop.set_enabled(view.stop_enabled);
        self.icon.set_title((!view.label.is_empty()).then_some(&view.label));
    }
}

/// A 36 px template image: macOS tints it for light and dark menu bars.
fn tomato() -> Icon {
    let rgba = tomato_alpha::<36>().into_iter().flat_map(|a| [0, 0, 0, a]).collect();
    Icon::from_rgba(rgba, 36, 36).expect("buffer is 36 x 36")
}
