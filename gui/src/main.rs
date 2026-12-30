//! Reinschrift A.F. — interfaz gráfica (Rust + egui).

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod arke;
mod drives;
mod i18n;
mod job;
#[rustfmt::skip]
mod mtp;
mod notify;
mod paths;
mod pending;
mod settings;
mod shell;
mod sysinfo;
mod theme;
mod tray;
mod widget;

use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui;

use reinschrift_ipc as ipc;
use reinschrift_ipc::{Mode, Msg};

const HELP: &str = "\
Reinschrift A.F. (Rust) - interfaz gráfica

USO:
  reinschrift-gui [--minimized]
  reinschrift-gui --stage copy|move <RUTA>     Prepara un elemento para pegar (menú contextual)
  reinschrift-gui --paste <CARPETA>            Pega en la carpeta lo preparado o el portapapeles
  reinschrift-gui --copy|--move <ORIGEN>... --to <DESTINO>
  reinschrift-gui Copy|Move <ORIGEN|*LISTA>... <DESTINO>
                                               Forma posicional del «programa de copia externo» de Arke
                                               (*LISTA: fichero con una ruta por línea)
  reinschrift-gui --arke-command               Muestra la línea que hay que pegar en Arke para que
                                               Reinschrift A.F. sustituya a su copiador
  reinschrift-gui --install-shell | --uninstall-shell   Menú contextual del Explorador
  reinschrift-gui --install-intercept [--install-intercept-all-users] | --uninstall-intercept
                                                 Interceptación automática de copias del Explorador
";

struct Cli {
    minimized: bool,
    msg: Option<Msg>,
}

enum Parsed {
    Run(Cli),
    Exit(i32),
}

/// Deja constancia en los ajustes de que la interceptación está (des)activada.
fn set_intercept_setting(on: bool) {
    let mut s = settings::Settings::load();
    s.intercept = on;
    let _ = s.save();
}

fn parse(args: Vec<String>) -> Parsed {
    // Forma posicional de Arke: «Copy|Move origen... destino»
    if let Some(parsed) = arke::parse(&args) {
        return match parsed {
            Ok(req) => Parsed::Run(Cli {
                minimized: false,
                msg: Some(Msg::Job {
                    mode: req.mode,
                    dest: req.dest,
                    sources: req.sources,
                }),
            }),
            Err(e) => {
                eprintln!("{e}");
                Parsed::Exit(2)
            }
        };
    }
    let mut cli = Cli {
        minimized: false,
        msg: None,
    };
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                return Parsed::Exit(0);
            }
            "--minimized" => cli.minimized = true,
            "--arke-command" => {
                return match std::env::current_exe() {
                    Ok(exe) => {
                        println!("{}", arke::arke_command(&exe));
                        Parsed::Exit(0)
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        Parsed::Exit(1)
                    }
                };
            }
            "--install-shell" => {
                let lang = settings::Settings::load().lang();
                return match shell::install(lang) {
                    Ok(()) => Parsed::Exit(0),
                    Err(e) => {
                        eprintln!("{e}");
                        Parsed::Exit(1)
                    }
                };
            }
            "--uninstall-shell" => {
                return match shell::uninstall() {
                    Ok(()) => Parsed::Exit(0),
                    Err(e) => {
                        eprintln!("{e}");
                        Parsed::Exit(1)
                    }
                };
            }
            "--install-intercept" | "--install-intercept-all-users" => {
                return match shell::install_intercept(a == "--install-intercept-all-users") {
                    Ok(()) => {
                        set_intercept_setting(true);
                        Parsed::Exit(0)
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        Parsed::Exit(1)
                    }
                };
            }
            "--uninstall-intercept" => {
                return match shell::uninstall_intercept() {
                    Ok(()) => {
                        set_intercept_setting(false);
                        Parsed::Exit(0)
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        Parsed::Exit(1)
                    }
                };
            }
            "--stage" => {
                let (Some(m), Some(p)) = (it.next(), it.next()) else {
                    return Parsed::Exit(2);
                };
                let mode = if m == "move" { Mode::Move } else { Mode::Copy };
                cli.msg = Some(Msg::Stage {
                    mode,
                    path: PathBuf::from(p),
                });
            }
            "--paste" => {
                let Some(p) = it.next() else {
                    return Parsed::Exit(2);
                };
                cli.msg = Some(Msg::Paste {
                    dest: PathBuf::from(p),
                });
            }
            "--copy" | "--move" => {
                let mode = if a == "--move" {
                    Mode::Move
                } else {
                    Mode::Copy
                };
                let mut sources = Vec::new();
                let mut dest = None;
                while let Some(x) = it.next() {
                    if x == "--to" {
                        dest = it.next().map(PathBuf::from);
                        break;
                    }
                    sources.push(PathBuf::from(x));
                }
                match dest {
                    Some(dest) if !sources.is_empty() => {
                        cli.msg = Some(Msg::Job {
                            mode,
                            dest,
                            sources,
                        })
                    }
                    _ => return Parsed::Exit(2),
                }
            }
            other => {
                eprintln!("opción desconocida: {other}");
                return Parsed::Exit(2);
            }
        }
    }
    Parsed::Run(cli)
}

/// El ejecutable de release es de subsistema «windows» y no escribe en la consola de `cmd` ni de
/// PowerShell. Si se lanza desde una consola con argumentos (`--arke-command`, `--help`, errores
/// de uso), nos acoplamos a ella para que `println!` y `eprintln!` se vean.
#[cfg(windows)]
fn attach_console() {
    use std::os::windows::io::IntoRawHandle;

    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::System::Console::{
        AttachConsole, GetStdHandle, SetStdHandle, ATTACH_PARENT_PROCESS, STD_ERROR_HANDLE,
        STD_OUTPUT_HANDLE,
    };

    // SAFETY: son llamadas simples a la API de consola de Windows, sin punteros propios.
    unsafe {
        let current = GetStdHandle(STD_OUTPUT_HANDLE);
        if !current.is_null() && current != INVALID_HANDLE_VALUE {
            return; // la salida ya está redirigida (a un fichero o una tubería)
        }
        if AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
            return; // no hay consola padre (p. ej. lo lanza Arke o el Explorador)
        }
    }
    if let Ok(out) = std::fs::OpenOptions::new().write(true).open("CONOUT$") {
        let handle = out.into_raw_handle();
        // SAFETY: el manejador se queda abierto mientras viva el proceso.
        unsafe {
            SetStdHandle(STD_OUTPUT_HANDLE, handle as _);
            SetStdHandle(STD_ERROR_HANDLE, handle as _);
        }
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(windows)]
    if !args.is_empty() {
        attach_console();
    }
    let cli = match parse(args) {
        Parsed::Run(c) => c,
        Parsed::Exit(code) => std::process::exit(code),
    };

    shell::autostart_repair();
    let settings = settings::Settings::load();
    let flags = Arc::new(ipc::Flags::default());
    flags
        .intercept
        .store(settings.intercept, std::sync::atomic::Ordering::Relaxed);

    // ---- instancia única: o enviamos la orden a la principal, o nos convertimos en ella
    let (tx, rx) = mpsc::channel::<app::Event>();
    let ctx_slot: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));
    let port = std::env::var("REINSCHRIFT_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(ipc::DEFAULT_PORT);
    let token = paths::token_file();
    let first_msg = cli.msg.clone().unwrap_or(Msg::Show);

    for _ in 0..50 {
        if ipc::send(port, &token, &first_msg).is_ok() {
            return Ok(()); // otra instancia se ocupa
        }
        let tx2 = tx.clone();
        let slot = ctx_slot.clone();
        match ipc::start_server(port, &token, flags.clone(), move |m| {
            let _ = tx2.send(app::Event::Ipc(m));
            if let Some(c) = slot.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                c.request_repaint();
            }
        }) {
            Ok(_) => break,
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                std::thread::sleep(Duration::from_millis(100))
            }
            Err(_) => break, // sin IPC: se ejecuta igualmente
        }
    }
    // La orden que nos tocó atender a nosotros mismos
    if let Some(m) = cli.msg.clone() {
        let _ = tx.send(app::Event::Ipc(m));
    }

    let lang = settings.lang();
    let ram_on = settings.cfg.ram_boost;
    // Una orden "preparar" del menú contextual no necesita ventana; el arranque con Windows tampoco.
    let icon = egui::IconData {
        rgba: theme::app_icon_rgba(64),
        width: 64,
        height: 64,
    };

    let start_hidden =
        cfg!(windows) && (cli.minimized || matches!(cli.msg, Some(Msg::Stage { .. })));
    // el tema Cosmos usa la proporción de ventana de TeraCopy/SuperCopier (≈580 px de ancho)
    let nebula = theme::pref_is_skin(settings.theme);
    let (start_w, start_h, min_w, min_h) = if nebula {
        (580.0, 280.0, 520.0, 260.0) // Cosmos: compacto 540–580×265–290, mínimo 520×260
    } else {
        (480.0, 330.0, 480.0, 120.0)
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Reinschrift A.F.")
            .with_inner_size([start_w, start_h])
            .with_min_inner_size([min_w, min_h])
            .with_resizable(false)
            .with_decorations(settings.native_frame)
            .with_transparent(!settings.native_frame)
            .with_icon(Arc::new(icon))
            .with_drag_and_drop(true)
            .with_visible(!start_hidden),
        ..Default::default()
    };

    let tx_app = tx.clone();
    eframe::run_native(
        "Reinschrift A.F.",
        options,
        Box::new(move |cc| {
            // icono de la bandeja (solo Windows)
            let tray_tx = tx_app.clone();
            let slot = ctx_slot.clone();
            let tray = tray::create(
                theme::app_icon_rgba(32),
                32,
                "Reinschrift A.F.",
                i18n::K::TrayShow.tr(lang),
                i18n::K::TrayExit.tr(lang),
                i18n::K::FloatingWidget.tr(lang),
                i18n::K::SmartRam.tr(lang),
                ram_on,
                Arc::new(move |ev| {
                    let _ = tray_tx.send(app::Event::Tray(ev));
                    if let Some(c) = slot.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                        c.request_repaint();
                    }
                }),
            );
            // sin bandeja no hay forma de volver a abrir una ventana oculta
            let hidden = start_hidden && tray.is_some();
            if start_hidden && !hidden {
                cc.egui_ctx
                    .send_viewport_cmd(egui::ViewportCommand::Visible(true));
            }
            Ok(Box::new(app::App::new(
                cc, settings, flags, rx, tx_app, ctx_slot, tray, hidden,
            )))
        }),
    )
}
