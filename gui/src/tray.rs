//! Icono de la bandeja del sistema (solo Windows).

#[cfg(windows)]
pub use win::*;

#[cfg(not(windows))]
pub use other::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum TrayEvent {
    Show,
    Exit,
    Widget,
    Ram,
}

#[cfg(not(windows))]
mod other {
    use std::sync::Arc;

    use super::TrayEvent;

    pub struct Tray;

    impl Tray {
        pub fn set_tooltip(&self, _text: &str) {}
        pub fn set_ram(&self, _on: bool) {}
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create(
        _rgba: Vec<u8>,
        _size: u32,
        _tooltip: &str,
        _show: &str,
        _exit: &str,
        _widget: &str,
        _ram: &str,
        _ram_on: bool,
        _on_event: Arc<dyn Fn(TrayEvent) + Send + Sync>,
    ) -> Option<Tray> {
        None
    }
}

#[cfg(windows)]
mod win {
    use std::sync::Arc;

    use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };

    use super::TrayEvent;

    pub struct Tray {
        icon: TrayIcon,
        ram_item: CheckMenuItem,
    }

    impl Tray {
        pub fn set_tooltip(&self, text: &str) {
            let _ = self.icon.set_tooltip(Some(text));
        }

        pub fn set_ram(&self, on: bool) {
            self.ram_item.set_checked(on);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create(
        rgba: Vec<u8>,
        size: u32,
        tooltip: &str,
        show: &str,
        exit: &str,
        widget: &str,
        ram: &str,
        ram_on: bool,
        on_event: Arc<dyn Fn(TrayEvent) + Send + Sync>,
    ) -> Option<Tray> {
        let icon = Icon::from_rgba(rgba, size, size).ok()?;
        let menu = Menu::new();
        let show_item = MenuItem::new(show, true, None);
        let exit_item = MenuItem::new(exit, true, None);
        menu.append(&show_item).ok()?;
        let widget_item = MenuItem::new(widget, true, None);
        menu.append(&widget_item).ok()?;
        let ram_item = CheckMenuItem::new(ram, true, ram_on, None);
        menu.append(&ram_item).ok()?;
        menu.append(&PredefinedMenuItem::separator()).ok()?;
        menu.append(&exit_item).ok()?;
        let (show_id, exit_id) = (show_item.id().clone(), exit_item.id().clone());

        let widget_id = widget_item.id().clone();
        let ram_id = ram_item.id().clone();

        let cb = on_event.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |ev: MenuEvent| {
            if ev.id == show_id {
                cb(TrayEvent::Show);
            } else if ev.id == exit_id {
                cb(TrayEvent::Exit);
            } else if ev.id == widget_id {
                cb(TrayEvent::Widget);
            } else if ev.id == ram_id {
                cb(TrayEvent::Ram);
            }
        })));
        let cb = on_event;
        TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| match ev {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
            | TrayIconEvent::DoubleClick { .. } => cb(TrayEvent::Show),
            _ => {}
        }));

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip(tooltip)
            .with_icon(icon)
            .build()
            .ok()?;
        Some(Tray { icon, ram_item })
    }
}
