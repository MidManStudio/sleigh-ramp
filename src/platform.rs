//! The few calls that need the browser. On the web they run a snippet of JavaScript;
//! on desktop they are harmless stand-ins.
#[cfg(target_os = "emscripten")]
mod web {
    use std::ffi::CString;
    use std::os::raw::{c_char, c_int};

    extern "C" {
        fn emscripten_run_script_int(script: *const c_char) -> c_int;
        fn emscripten_run_script(script: *const c_char);
    }

    pub fn js_int(code: &str) -> i32 {
        match CString::new(code) {
            Ok(c) => unsafe { emscripten_run_script_int(c.as_ptr()) },
            Err(_) => 0,
        }
    }
    pub fn js(code: &str) {
        if let Ok(c) = CString::new(code) {
            unsafe { emscripten_run_script(c.as_ptr()) }
        }
    }
}

/// Browser viewport in CSS pixels (None off the web).
pub fn viewport() -> Option<(i32, i32)> {
    #[cfg(target_os = "emscripten")]
    {
        Some((web::js_int("window.innerWidth|0"), web::js_int("window.innerHeight|0")))
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        None
    }
}

/// Device pixels per CSS pixel: 1.0 off the web, usually 2 to 3 on phones.
pub fn pixel_ratio() -> f32 {
    #[cfg(target_os = "emscripten")]
    {
        (web::js_int("Math.round(window.devicePixelRatio * 100) | 0") as f32 / 100.0).max(1.0)
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        1.0
    }
}

/// True when the main pointer is a finger (phones, tablets).
pub fn touch_capable() -> bool {
    #[cfg(target_os = "emscripten")]
    {
        web::js_int("(window.matchMedia && window.matchMedia('(pointer: coarse)').matches) ? 1 : 0") != 0
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        false
    }
}

pub fn random_seed() -> u32 {
    #[cfg(target_os = "emscripten")]
    {
        web::js_int("(Math.random() * 2147483647) | 0") as u32
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(12345)
    }
}

const HI_KEY: &str = "sleigh_ramp_best";

pub fn load_best() -> u32 {
    #[cfg(target_os = "emscripten")]
    {
        let v = web::js_int(&format!("parseInt(localStorage.getItem('{}') || '0') | 0", HI_KEY));
        v.max(0) as u32
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        let _ = HI_KEY;
        0
    }
}

pub fn save_best(v: u32) {
    #[cfg(target_os = "emscripten")]
    {
        web::js(&format!("try {{ localStorage.setItem('{}', '{}'); }} catch (e) {{}}", HI_KEY, v));
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        let _ = v;
    }
}
