//! Prueba opcional para móviles (MTP): **solo observa**.
//!
//! Si está activada, engancha `IFileOperation` dentro de `explorer.exe` y anota en
//! `%TEMP%\reinschrift-mtp.log` el destino de cada copia. Después llama a la función original sin
//! cambiar nada. Sirve para saber si el arrastre a un teléfono se puede capturar.

use std::ffi::c_void;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Once;

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const CLSID_FILE_OPERATION: Guid = Guid(
    0x3ad0_5575,
    0x8857,
    0x4850,
    [0x92, 0x77, 0x11, 0xb8, 0x5b, 0xdb, 0x8e, 0x09],
);
const IID_IFILE_OPERATION: Guid = Guid(
    0x947a_ab5f,
    0x0a5c,
    0x4c13,
    [0xb4, 0xd6, 0x4b, 0xf7, 0x83, 0x6f, 0xc9, 0xf8],
);

#[link(name = "advapi32")]
extern "system" {
    fn RegGetValueW(
        key: isize,
        sub: *const u16,
        value: *const u16,
        flags: u32,
        kind: *mut u32,
        data: *mut c_void,
        size: *mut u32,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleExW(flags: u32, address: *const c_void, module: *mut isize) -> i32;
    fn VirtualProtect(address: *mut c_void, size: usize, protect: u32, old: *mut u32) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoCreateInstance(
        clsid: *const Guid,
        outer: *mut c_void,
        context: u32,
        iid: *const Guid,
        object: *mut *mut c_void,
    ) -> i32;
    fn CoTaskMemFree(memory: *mut c_void);
}

// posiciones en la tabla de IFileOperation
const RELEASE: usize = 2;
const MOVE_ITEM: usize = 14;
const MOVE_ITEMS: usize = 15;
const COPY_ITEM: usize = 16;
const COPY_ITEMS: usize = 17;
const PERFORM: usize = 21;

type TransferFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;
type ItemFn = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *const u16,
    *mut c_void,
) -> i32;
type PerformFn = unsafe extern "system" fn(*mut c_void) -> i32;

static ORIGINAL_MOVE_ONE: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_COPY_ONE: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_PERFORM: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_MOVE: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_COPY: AtomicUsize = AtomicUsize::new(0);
static ONCE: Once = Once::new();

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn enabled() -> bool {
    let sub = wide("Software\\Reinschrift");
    let name = wide("MtpProbe");
    let mut data = 0u32;
    let mut size = 4u32;
    // HKEY_CURRENT_USER, RRF_RT_REG_DWORD
    let hkcu = 0x8000_0001u32 as i32 as isize;
    let result = unsafe {
        RegGetValueW(
            hkcu,
            sub.as_ptr(),
            name.as_ptr(),
            0x10,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    result == 0 && data == 1
}

fn in_explorer() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| {
            p.file_name()
                .map(|n| n.eq_ignore_ascii_case("explorer.exe"))
        })
        .unwrap_or(false)
}

fn log(line: &str) {
    let path = std::env::temp_dir().join("reinschrift-mtp.log");
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path);
    if let Ok(mut f) = file {
        let _ = writeln!(f, "{line}");
    }
}

/// Nombre interno de la carpeta de destino (`IShellItem::GetDisplayName`).
unsafe fn item_name(item: *mut c_void) -> Option<String> {
    type NameFn = unsafe extern "system" fn(*mut c_void, i32, *mut *mut u16) -> i32;
    if item.is_null() {
        return None;
    }
    let table = *(item as *const *const usize);
    let get_name: NameFn = std::mem::transmute::<usize, NameFn>(*table.add(5));
    let mut text: *mut u16 = std::ptr::null_mut();
    // SIGDN_DESKTOPABSOLUTEPARSING
    if get_name(item, 0x8002_8000u32 as i32, &mut text) < 0 || text.is_null() {
        return None;
    }
    let mut len = 0;
    while *text.add(len) != 0 {
        len += 1;
    }
    let name = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
    CoTaskMemFree(text.cast());
    Some(name)
}

unsafe fn note(kind: &str, destination: *mut c_void) {
    let _ = std::panic::catch_unwind(|| {
        let name = item_name(destination).unwrap_or_else(|| "(sin nombre)".into());
        log(&format!("{kind} -> {name}"));
    });
}

unsafe extern "system" fn move_items(
    this: *mut c_void,
    items: *mut c_void,
    destination: *mut c_void,
) -> i32 {
    note("mover", destination);
    let original = ORIGINAL_MOVE.load(Ordering::SeqCst);
    let original: TransferFn = std::mem::transmute::<usize, TransferFn>(original);
    original(this, items, destination)
}

unsafe extern "system" fn copy_items(
    this: *mut c_void,
    items: *mut c_void,
    destination: *mut c_void,
) -> i32 {
    note("copiar", destination);
    let original = ORIGINAL_COPY.load(Ordering::SeqCst);
    let original: TransferFn = std::mem::transmute::<usize, TransferFn>(original);
    original(this, items, destination)
}

unsafe extern "system" fn move_item(
    this: *mut c_void,
    item: *mut c_void,
    destination: *mut c_void,
    new_name: *const u16,
    sink: *mut c_void,
) -> i32 {
    note("mover uno", destination);
    let original = ORIGINAL_MOVE_ONE.load(Ordering::SeqCst);
    let original: ItemFn = std::mem::transmute::<usize, ItemFn>(original);
    original(this, item, destination, new_name, sink)
}

unsafe extern "system" fn copy_item(
    this: *mut c_void,
    item: *mut c_void,
    destination: *mut c_void,
    new_name: *const u16,
    sink: *mut c_void,
) -> i32 {
    note("copiar uno", destination);
    let original = ORIGINAL_COPY_ONE.load(Ordering::SeqCst);
    let original: ItemFn = std::mem::transmute::<usize, ItemFn>(original);
    original(this, item, destination, new_name, sink)
}

unsafe extern "system" fn perform(this: *mut c_void) -> i32 {
    log("ejecutar");
    let original = ORIGINAL_PERFORM.load(Ordering::SeqCst);
    let original: PerformFn = std::mem::transmute::<usize, PerformFn>(original);
    original(this)
}

unsafe fn replace(table: *mut usize, index: usize, hook: usize, original: &AtomicUsize) {
    let slot = table.add(index);
    let size = std::mem::size_of::<usize>();
    let mut old = 0u32;
    // PAGE_READWRITE
    if VirtualProtect(slot.cast(), size, 0x04, &mut old) == 0 {
        log("no se pudo enganchar");
        return;
    }
    original.store(*slot, Ordering::SeqCst);
    *slot = hook;
    let mut ignored = 0u32;
    VirtualProtect(slot.cast(), size, old, &mut ignored);
}

unsafe fn hook() {
    // la DLL debe quedarse cargada mientras exista el enganche (PIN | FROM_ADDRESS)
    let mut module = 0isize;
    if GetModuleHandleExW(0x5, copy_items as *const c_void, &mut module) == 0 {
        return;
    }
    let mut object: *mut c_void = std::ptr::null_mut();
    let result = CoCreateInstance(
        &CLSID_FILE_OPERATION,
        std::ptr::null_mut(),
        23,
        &IID_IFILE_OPERATION,
        &mut object,
    );
    if result < 0 || object.is_null() {
        log("no se pudo crear IFileOperation");
        return;
    }
    let table = *(object as *const *mut usize);
    replace(
        table,
        MOVE_ITEM,
        move_item as ItemFn as usize,
        &ORIGINAL_MOVE_ONE,
    );
    replace(
        table,
        MOVE_ITEMS,
        move_items as TransferFn as usize,
        &ORIGINAL_MOVE,
    );
    replace(
        table,
        COPY_ITEM,
        copy_item as ItemFn as usize,
        &ORIGINAL_COPY_ONE,
    );
    replace(
        table,
        COPY_ITEMS,
        copy_items as TransferFn as usize,
        &ORIGINAL_COPY,
    );
    replace(
        table,
        PERFORM,
        perform as PerformFn as usize,
        &ORIGINAL_PERFORM,
    );
    type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
    let release: ReleaseFn = std::mem::transmute::<usize, ReleaseFn>(*table.add(RELEASE));
    release(object);
    log("prueba MTP 2 activada");
}

/// Instala el enganche una sola vez, solo en el Explorador y solo si el usuario lo activó.
pub fn install_if_enabled() {
    if in_explorer() && enabled() {
        ONCE.call_once(|| unsafe { hook() });
    }
}
