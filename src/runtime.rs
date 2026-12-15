use super::*;
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    os::windows::{ffi::OsStrExt, process::CommandExt},
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

const URL:&str="https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/20261210/mpv-dev-x86_64-20261210-git-afd386480c.7z";
const SHA: &str = "9f7cb0c52e4e1297aa5ab2e33fe59273b81646a8d93b9361042d8d4c875d3af5";
const DLL: &str = "libmpv-2.dll";

fn download(dir: &Path) -> io::Result<()> {
    let system = PathBuf::from(std::env::var_os("SystemRoot").ok_or(io::ErrorKind::NotFound)?)
        .join("System32");
    let archive = dir.join("mpv.7z");
    let status = Command::new(system.join("curl.exe"))
        .args([
            "-q",
            "--proto",
            "=https",
            "-fsSL",
            "--retry",
            "1",
            "--max-time",
            "120",
            URL,
            "-o",
        ])
        .arg(&archive)
        .creation_flags(0x08000000)
        .status()?;
    if !status.success() {
        return Err(io::Error::other(
            "Could not download libmpv. Check your internet connection and retry.",
        ));
    }
    let mut sha = Sha256::new();
    io::copy(&mut fs::File::open(&archive)?, &mut sha)?;
    if format!("{:x}", sha.finalize()) != SHA {
        return Err(io::Error::other(
            "The runtime download failed its SHA-256 check.",
        ));
    }
    let status = Command::new(system.join("tar.exe"))
        .current_dir(dir)
        .args(["-xf", "mpv.7z", DLL])
        .creation_flags(0x08000000)
        .status()?;
    if !status.success() || !dir.join(DLL).is_file() {
        return Err(io::Error::other("Windows tar could not unpack libmpv. Check that your Windows installation supports 7z."));
    }
    fs::remove_file(archive)
}

fn install(root: PathBuf) -> io::Result<PathBuf> {
    let dest = root.join("mpv-afd386480c");
    fs::create_dir_all(&root)?;
    let dir = root.join(format!(
        "staging-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    fs::create_dir(&dir)?;
    let result = download(&dir).and_then(|_| fs::rename(&dir, &dest));
    if result.is_err() {
        let _ = fs::remove_dir_all(&dir);
        if !dest.join(DLL).is_file() {
            result?;
        }
    }
    Ok(dest.join(DLL))
}

fn locate() -> io::Result<PathBuf> {
    let local = std::env::current_exe()?.with_file_name(DLL);
    if local.is_file() {
        return Ok(local);
    }
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?)
        .join("OpenVideo");
    let cached = root.join("mpv-afd386480c").join(DLL);
    if cached.is_file() {
        return Ok(cached);
    }
    let worker = std::thread::spawn(move || install(root));
    unsafe {
        let h = CreateWindowExW(
            WS_EX_APPWINDOW,
            w("STATIC").as_ptr(),
            w("OpenVideo is downloading the playback engine (31 MB)…").as_ptr(),
            WS_CAPTION | WS_VISIBLE | 1 | 0x200,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            520,
            120,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        let mut msg = std::mem::zeroed();
        while !worker.is_finished() {
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            std::thread::sleep(std::time::Duration::from_millis(32));
        }
        if !h.is_null() {
            DestroyWindow(h);
        }
    }
    worker
        .join()
        .map_err(|_| io::Error::other("Runtime setup interrupted"))?
}

// Resolve the pinned libmpv ABI once. The module stays loaded for process lifetime.
macro_rules! api {
    ($(fn $name:ident($($arg:ident:$ty:ty),*) $(-> $ret:ty)?;)*)=>{
        struct Api{$($name:unsafe extern "C" fn($($ty),*) $(->$ret)?,)*}
        static API:OnceLock<Api>=OnceLock::new();
        pub fn init()->io::Result<()>{
            if API.get().is_some(){return Ok(())}
            let path=locate()?;
            let wide:Vec<_>=path.as_os_str().encode_wide().chain([0]).collect();
            unsafe{
                let module=LoadLibraryExW(wide.as_ptr(),null_mut(),LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR|LOAD_LIBRARY_SEARCH_SYSTEM32);
                if module.is_null(){return Err(io::Error::last_os_error())}
                let api=Api{$($name:std::mem::transmute::<unsafe extern "system" fn()->isize,unsafe extern "C" fn($($ty),*) $(->$ret)?>(GetProcAddress(module,concat!(stringify!($name),"\0").as_ptr()).ok_or_else(||io::Error::other(stringify!($name)))?),)*};
                let _=API.set(api);
            }
            Ok(())
        }
        $(pub unsafe fn $name($($arg:$ty),*) $(->$ret)?{
            (API.get().expect("libmpv initialized").$name)($($arg),*)
        })*
    }
}
api! {

    fn mpv_set_wakeup_callback(m: Mp, cb: unsafe extern "C" fn(Mp), ctx: Mp);
    fn mpv_observe_property(m: Mp, id: u64, key: *const i8, format: i32) -> i32;
    fn mpv_get_property_async(m: Mp, id: u64, key: *const i8, format: i32) -> i32;
    fn mpv_create() -> Mp;
    fn mpv_initialize(m: Mp) -> i32;
    fn mpv_set_option_string(m: Mp, n: *const i8, v: *const i8) -> i32;
    fn mpv_get_property_string(m: Mp, n: *const i8) -> *mut i8;
    fn mpv_free(p: Mp);
    fn mpv_command_async(m: Mp, id: u64, a: *const *const i8) -> i32;
    fn mpv_terminate_destroy(m: Mp);
    fn mpv_wait_event(m: Mp, t: f64) -> *const Event;
}
