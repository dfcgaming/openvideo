use super::*;
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use windows_sys::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};

pub fn directory() -> io::Result<PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?;
    Ok(PathBuf::from(root).join("OpenVideo"))
}

pub fn read(file: &str) -> String {
    directory()
        .and_then(|dir| fs::read_to_string(dir.join(file)))
        .unwrap_or_default()
}

pub fn save(file: &str, value: &str) -> io::Result<()> {
    let dir = directory()?;
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(file), value)
}

const EXTENSIONS: &str =
    "mp4 mkv mov avi webm wmv m4v mpg mpeg flv m2ts mts 3gp 3g2 ogv vob m2v divx mxf f4v \
    rmvb ts 3gp2 3gpp asf m1v m2t mp2v mp4v mpe mpeg4 ogm xvid mk3d";
const CAP: &str = r"Software\dfcgaming\OpenVideo\Capabilities";
const APP: &str = "dfcgaming.OpenVideo";
const PROG: &str = "dfcgaming.OpenVideo.Video";

fn set(key: &str, name: &str, value: &str) -> io::Result<()> {
    let data = w(value);
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            w(key).as_ptr(),
            w(name).as_ptr(),
            REG_SZ,
            data.as_ptr().cast(),
            (data.len() * 2) as u32,
        )
    };
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(status as i32))
    }
}
// Register as a candidate. Only Windows Settings changes the user's choices.
fn register() -> io::Result<()> {
    let path = std::env::current_exe()?;
    let exe = path.display();
    let class = format!(r"Software\Classes\{PROG}");
    set(&class, "", "OpenVideo video")?;
    set(&format!(r"{class}\DefaultIcon"), "", &format!("{exe},0"))?;
    set(
        &format!(r"{class}\shell\open\command"),
        "",
        &format!("\"{exe}\" \"%1\""),
    )?;
    set(CAP, "ApplicationName", "OpenVideo")?;
    set(
        CAP,
        "ApplicationDescription",
        "Play local video files with OpenVideo",
    )?;
    set(CAP, "ApplicationIcon", &format!("{exe},0"))?;
    for ext in EXTENSIONS.split_whitespace() {
        set(
            &format!(r"{CAP}\FileAssociations"),
            &format!(".{ext}"),
            PROG,
        )?;
    }
    set(r"Software\RegisteredApplications", APP, CAP)
}

pub unsafe fn choose(h: HWND) {
    let uri = w("ms-settings:defaultapps?registeredAppUser=dfcgaming.OpenVideo");
    if register().is_err()
        || ShellExecuteW(
            h,
            w("open").as_ptr(),
            uri.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        ) as isize
            <= 32
    {
        MessageBoxW(
            h,
            w("Could not open Default apps. \
            In Windows Settings, go to Apps → Default apps and search for OpenVideo.")
            .as_ptr(),
            w("OpenVideo").as_ptr(),
            MB_ICONERROR,
        );
    }
}
fn claim_prompt(dir: &Path) -> io::Result<bool> {
    fs::create_dir_all(dir)?;
    match fs::File::create_new(dir.join("default-prompt-seen")) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}
pub unsafe fn first_launch(h: HWND) {
    if std::env::var_os("OPENVIDEO_STATS").is_some()
        || std::env::var_os("OPENVIDEO_BENCHMARK").is_some()
    {
        return;
    }
    if !directory()
        .and_then(|dir| claim_prompt(&dir))
        .unwrap_or(false)
    {
        return;
    }
    let text = w("Do you want to use OpenVideo as your default video viewer?\n\n\
        Yes opens Windows Settings to confirm your video file types. Windows may ask you to select each format separately.\n\n\
        Choose No and we won’t ask again. You can always change this in OpenVideo’s Settings.");
    if MessageBoxW(
        h,
        text.as_ptr(),
        w("OpenVideo · Default video viewer").as_ptr(),
        MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
    ) == IDYES
    {
        choose(h);
    }
}
pub unsafe fn menu(h: HWND) {
    popup(
        h,
        vec![
            (0, "Settings".into(), false),
            (70, "Windows playback (MP4)".into(), native::enabled()),
            (68, "Use as default video viewer".into(), false),
            (31, "Playback settings\tG".into(), false),
            (39, "GPU settings\tH".into(), false),
        ],
    )
}
#[test]
fn ask_only_once() {
    let dir = std::env::temp_dir().join(format!("ov-prompt-test-{}", std::process::id()));
    assert!(claim_prompt(&dir).unwrap());
    assert!(!claim_prompt(&dir).unwrap());
    fs::remove_file(dir.join("default-prompt-seen")).unwrap();
    fs::remove_dir(dir).unwrap();
}
