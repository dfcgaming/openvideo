use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Decode {
    Auto,
    Direct,
    Cpu,
}
impl Decode {
    pub fn from_env() -> Self {
        match std::env::var("OPENVIDEO_DECODE").as_deref() {
            Ok("direct") => Self::Direct,
            Ok("cpu") => Self::Cpu,
            _ => Self::Auto,
        }
    }
    pub fn options(self) -> [(&'static str, &'static str); 2] {
        let (direct, hwdec) = match self {
            Self::Auto => ("no", "auto-safe"),
            Self::Direct => ("yes", "d3d11va,auto-safe"),
            Self::Cpu => ("no", "no"),
        };
        // Apply the texture sharing option before mpv reopens the decoder.
        [("d3d11va-zero-copy", direct), ("hwdec", hwdec)]
    }
    pub fn select(self) {
        for (key, value) in self.options() {
            cmd(&["set", key, value]);
        }
    }
}
pub fn active() -> String {
    match prop("hwdec-current").as_str() {
        "" => "Idle".into(),
        "no" => "CPU".into(),
        "d3d11va" => "D3D11".into(),
        other => other.to_uppercase(),
    }
}
pub unsafe fn choose(h: HWND) {
    let mode = prop("hwdec");
    let saved = Renderer::saved();
    popup(
        h,
        vec![
            (0, format!("Active decoder   ·   {}", active()), false),
            (
                61,
                "Automatic GPU".into(),
                mode == "auto-safe" || mode == "auto",
            ),
            (62, "D3D11 zero-copy".into(), mode.starts_with("d3d11va")),
            (63, "CPU decoding".into(), mode == "no"),
            (0, "Renderer · next launch".into(), false),
            (64, "Automatic".into(), saved == Renderer::Auto),
            (65, "Prefer Direct3D 11".into(), saved == Renderer::D3d),
            (66, "Prefer Vulkan".into(), saved == Renderer::Vulkan),
            (
                69,
                "Classic GPU · Direct3D 11".into(),
                saved == Renderer::Classic,
            ),
        ],
    )
}

// The benchmark requests only decoder metrics, never paths or media titles.
pub fn write_stats() {
    if let Some(path) = std::env::var_os("OPENVIDEO_STATS") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::File::create_new(path) {
            for key in [
                "gpu-api",
                "hwdec",
                "d3d11va-zero-copy",
                "hwdec-current",
                "hwdec-interop",
                "current-vo",
                "video-params/pixelformat",
                "frame-drop-count",
                "decoder-frame-drop-count",
                "time-pos",
            ] {
                let _ = writeln!(f, "{key}={}", prop(key));
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Renderer {
    Auto,
    D3d,
    Vulkan,
    Classic,
}
impl Renderer {
    fn parse(value: &str) -> Self {
        match value.trim() {
            "vulkan" => Self::Vulkan,
            "classic" => Self::Classic,
            "d3d11" => Self::D3d,
            _ => Self::Auto,
        }
    }
    fn file() -> std::io::Result<std::path::PathBuf> {
        let dir = std::env::var_os("LOCALAPPDATA").ok_or(std::io::ErrorKind::NotFound)?;
        Ok(std::path::PathBuf::from(dir)
            .join("OpenVideo")
            .join("renderer.txt"))
    }
    fn saved() -> Self {
        Self::parse(
            &Self::file()
                .and_then(std::fs::read_to_string)
                .unwrap_or_default(),
        )
    }
    pub fn startup() -> Self {
        std::env::var("OPENVIDEO_RENDERER")
            .map(|v| Self::parse(&v))
            .unwrap_or_else(|_| Self::saved())
    }
    pub fn output(self) -> &'static str {
        match self {
            Self::Classic => "gpu,gpu-next",
            _ => "gpu-next,gpu",
        }
    }
    pub fn api(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::D3d | Self::Classic => "d3d11,vulkan",
            Self::Vulkan => "vulkan,d3d11",
        }
    }
    pub fn save(self) -> std::io::Result<()> {
        let path = Self::file()?;
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(
            path,
            match self {
                Self::Auto => "auto",
                Self::D3d => "d3d11",
                Self::Vulkan => "vulkan",
                Self::Classic => "classic",
            },
        )
    }
}
pub unsafe fn save_renderer(h: HWND, id: u32) {
    let renderer = match id {
        64 => Renderer::Auto,
        65 => Renderer::D3d,
        69 => Renderer::Classic,
        _ => Renderer::Vulkan,
    };
    let msg = if renderer.save().is_ok() {
        "Renderer preference saved. Reopen OpenVideo to apply it."
    } else {
        "Could not save your renderer preference."
    };
    MessageBoxW(h, w(msg).as_ptr(), w("OpenVideo").as_ptr(), MB_OK);
}

#[test]
fn renderer_fallback() {
    assert_eq!(Renderer::parse("classic").output(), "gpu,gpu-next");
    assert_eq!(Renderer::parse("vulkan\n").api(), "vulkan,d3d11");
    assert_eq!(Renderer::parse("unknown"), Renderer::Auto);
    assert_eq!(Renderer::parse("d3d11").api(), "d3d11,vulkan");
}

#[test]
fn decoder_selection_reaches_mpv() {
    runtime::init().unwrap();
    unsafe {
        let m = mpv_create();
        assert!(!m.is_null());
        assert_eq!(mpv_initialize(m), 0);
        STATE.set(Player {
            m,
            ..std::mem::zeroed()
        });
        for mode in [Decode::Direct, Decode::Cpu, Decode::Auto] {
            mode.select();
            let start = std::time::Instant::now();
            let mut replies = 0;
            while replies < 2 && start.elapsed().as_secs() < 3 {
                let event = &*mpv_wait_event(m, 0.1);
                if event.id == 5 {
                    assert_eq!(event.error, 0, "{mode:?} command failed");
                    replies += 1;
                }
            }
            assert_eq!(replies, 2);
            for (key, value) in mode.options() {
                assert_eq!(prop(key), value);
            }
        }
        mpv_terminate_destroy(m);
    }
}
