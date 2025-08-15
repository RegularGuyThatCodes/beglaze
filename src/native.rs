use winapi::um::winuser::*;
use winapi::um::processthreadsapi::*;
use winapi::shared::windef::*;
use winapi::shared::minwindef::*;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::ptr;

pub fn get_window_title(hwnd: HWND) -> String {
    unsafe {
        let length = GetWindowTextLengthW(hwnd);
        if length == 0 {
            return String::new();
        }

        let mut buffer: Vec<u16> = vec![0; (length + 1) as usize];
        let result = GetWindowTextW(hwnd, buffer.as_mut_ptr(), length + 1);
        
        if result > 0 {
            buffer.truncate(result as usize);
            OsString::from_wide(&buffer).to_string_lossy().into_owned()
        } else {
            String::new()
        }
    }
}

pub fn get_window_class_name(hwnd: HWND) -> String {
    unsafe {
        let mut buffer: [u16; 256] = [0; 256];
        let result = GetClassNameW(hwnd, buffer.as_mut_ptr(), 256);
        
        if result > 0 {
            let os_string = OsString::from_wide(&buffer[..result as usize]);
            os_string.to_string_lossy().into_owned()
        } else {
            String::new()
        }
    }
}

pub fn get_window_rect(hwnd: HWND) -> RECT {
    unsafe {
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(hwnd, &mut rect);
        rect
    }
}

pub fn get_window_process_id(hwnd: HWND) -> u32 {
    unsafe {
        let mut process_id: DWORD = 0;
        GetWindowThreadProcessId(hwnd, &mut process_id);
        process_id
    }
}

pub fn is_window_visible(hwnd: HWND) -> bool {
    unsafe { IsWindowVisible(hwnd) != 0 }
}

pub fn is_window_minimized(hwnd: HWND) -> bool {
    unsafe { IsIconic(hwnd) != 0 }
}

pub fn is_window_maximized(hwnd: HWND) -> bool {
    unsafe { IsZoomed(hwnd) != 0 }
}

pub fn move_window(hwnd: HWND, x: i32, y: i32, width: i32, height: i32) -> bool {
    unsafe {
        MoveWindow(hwnd, x, y, width, height, TRUE) != 0
    }
}

pub fn set_window_pos(hwnd: HWND, x: i32, y: i32, width: i32, height: i32, flags: UINT) -> bool {
    unsafe {
        SetWindowPos(hwnd, ptr::null_mut(), x, y, width, height, flags) != 0
    }
}

pub fn show_window(hwnd: HWND, cmd_show: i32) -> bool {
    unsafe {
        ShowWindow(hwnd, cmd_show) != 0
    }
}

pub fn get_screen_rect() -> RECT {
    unsafe {
        RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
        }
    }
}

pub fn get_work_area() -> RECT {
    unsafe {
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rect as *mut _ as *mut _, 0);
        rect
    }
}

pub fn set_window_transparency(hwnd: HWND, alpha: u8) -> bool {
    unsafe {
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        SetWindowLongW(hwnd, GWL_EXSTYLE, ex_style | WS_EX_LAYERED as i32);
        SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA) != 0
    }
}

pub fn bring_window_to_top(hwnd: HWND) -> bool {
    unsafe {
        BringWindowToTop(hwnd) != 0
    }
}

pub fn set_foreground_window(hwnd: HWND) -> bool {
    unsafe {
        SetForegroundWindow(hwnd) != 0
    }
}
