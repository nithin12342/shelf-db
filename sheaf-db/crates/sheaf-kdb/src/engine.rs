// sheaf-kdb - drive a kdb+ engine through its C API for a measured comparison.
// Timestamp: 2026-12-01_21-30-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 6ea90aff935e27a96cd2d465e8ffc7a64694c89c
//
// The engine is loaded from q.dll. `qinit` starts it with one worker thread and
// the license folder that the caller names. No external process is started, so
// the measured time is the engine time and not a process start time.
use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;

type Hmodule = *mut c_void;
type K = *mut c_void;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> Hmodule;
    fn GetProcAddress(module: Hmodule, name: *const c_char) -> *mut c_void;
    fn GetLastError() -> u32;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub struct Engine {
    k: unsafe extern "C" fn(c_int, ...) -> K,
    // Keep the owned C strings alive for the life of the engine.
    _owned: Vec<CString>,
}

impl Engine {
    /// Load q.dll and start q with one worker thread.
    pub fn open(dll: &str, qhome: &str) -> Result<Self, String> {
        unsafe {
            let module = LoadLibraryW(wide(dll).as_ptr());
            if module.is_null() {
                return Err(format!("LoadLibraryW failed with error {}", GetLastError()));
            }
            let qinit_entry = GetProcAddress(module, c"qinit".as_ptr());
            if qinit_entry.is_null() {
                return Err("q.dll does not export qinit".into());
            }
            let qinit: unsafe extern "C" fn(c_int, *mut *mut c_char, *mut c_char, *mut c_char, *mut c_char) -> c_int =
                std::mem::transmute(qinit_entry);
            // -s 1 keeps the engine single threaded, which matches the one
            // central processing unit given to each database container.
            let mut owned: Vec<CString> = ["q", "-s", "1", qhome, qhome]
                .iter().map(|text| CString::new(*text).unwrap()).collect();
            let mut argv: Vec<*mut c_char> = vec![owned[0].as_ptr() as *mut c_char];
            let home = owned[3].as_ptr() as *mut c_char;
            let license = owned[4].as_ptr() as *mut c_char;
            let code = qinit(1, argv.as_mut_ptr(), home, license, ptr::null_mut());
            if code != 0 {
                return Err(format!("qinit returned {code}"));
            }
            let k_entry = GetProcAddress(module, c"k".as_ptr());
            if k_entry.is_null() {
                return Err("q.dll does not export k".into());
            }
            let k: unsafe extern "C" fn(c_int, ...) -> K = std::mem::transmute(k_entry);
            let engine = Self { k, _owned: std::mem::take(&mut owned) };
            Ok(engine)
        }
    }

    /// Evaluate one q expression. The result stays in the engine.
    pub fn eval(&self, expression: &str) {
        let text = CString::new(expression).expect("expression holds no interior null");
        let null: K = ptr::null_mut();
        unsafe { (self.k)(0, text.as_ptr(), null) };
    }
}
