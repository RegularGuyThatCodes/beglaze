#include <windows.h>
#include <dwmapi.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    HWND* windows;
    int count;
    int capacity;
} WindowList;

__declspec(dllexport) HWND get_foreground_window_handle() {
    return GetForegroundWindow();
}

__declspec(dllexport) int get_window_text_length(HWND hwnd) {
    return GetWindowTextLengthW(hwnd);
}

__declspec(dllexport) int get_window_text_w(HWND hwnd, wchar_t* buffer, int max_count) {
    return GetWindowTextW(hwnd, buffer, max_count);
}

__declspec(dllexport) int get_class_name_w(HWND hwnd, wchar_t* buffer, int max_count) {
    return GetClassNameW(hwnd, buffer, max_count);
}

__declspec(dllexport) int get_window_rect_info(HWND hwnd, int* left, int* top, int* right, int* bottom) {
    RECT rect;
    if (GetWindowRect(hwnd, &rect)) {
        *left = rect.left;
        *top = rect.top;
        *right = rect.right;
        *bottom = rect.bottom;
        return 1;
    }
    return 0;
}

__declspec(dllexport) DWORD get_window_thread_process_id(HWND hwnd, DWORD* process_id) {
    return GetWindowThreadProcessId(hwnd, process_id);
}

__declspec(dllexport) int is_window_visible_check(HWND hwnd) {
    return IsWindowVisible(hwnd) ? 1 : 0;
}

__declspec(dllexport) int is_window_iconic_check(HWND hwnd) {
    return IsIconic(hwnd) ? 1 : 0;
}

__declspec(dllexport) int is_window_zoomed_check(HWND hwnd) {
    return IsZoomed(hwnd) ? 1 : 0;
}

__declspec(dllexport) int move_window_pos(HWND hwnd, int x, int y, int width, int height, int repaint) {
    return MoveWindow(hwnd, x, y, width, height, repaint ? TRUE : FALSE) ? 1 : 0;
}

__declspec(dllexport) int set_window_position(HWND hwnd, HWND hwnd_insert_after, int x, int y, int cx, int cy, UINT flags) {
    return SetWindowPos(hwnd, hwnd_insert_after, x, y, cx, cy, flags) ? 1 : 0;
}

__declspec(dllexport) int show_window_state(HWND hwnd, int cmd_show) {
    return ShowWindow(hwnd, cmd_show) ? 1 : 0;
}

__declspec(dllexport) int get_system_metrics_info(int index) {
    return GetSystemMetrics(index);
}

__declspec(dllexport) int get_work_area_rect(int* left, int* top, int* right, int* bottom) {
    RECT rect;
    if (SystemParametersInfoW(SPI_GETWORKAREA, 0, &rect, 0)) {
        *left = rect.left;
        *top = rect.top;
        *right = rect.right;
        *bottom = rect.bottom;
        return 1;
    }
    return 0;
}

__declspec(dllexport) int set_layered_window_attributes(HWND hwnd, COLORREF color, BYTE alpha, DWORD flags) {
    return SetLayeredWindowAttributes(hwnd, color, alpha, flags) ? 1 : 0;
}

__declspec(dllexport) int bring_window_to_top_pos(HWND hwnd) {
    return BringWindowToTop(hwnd) ? 1 : 0;
}

__declspec(dllexport) int set_foreground_window_focus(HWND hwnd) {
    return SetForegroundWindow(hwnd) ? 1 : 0;
}

__declspec(dllexport) int register_hotkey_global(HWND hwnd, int id, UINT modifiers, UINT vk) {
    return RegisterHotKey(hwnd, id, modifiers, vk) ? 1 : 0;
}

__declspec(dllexport) int unregister_hotkey_global(HWND hwnd, int id) {
    return UnregisterHotKey(hwnd, id) ? 1 : 0;
}

BOOL CALLBACK enum_windows_callback(HWND hwnd, LPARAM lparam) {
    WindowList* list = (WindowList*)lparam;
    
    if (list->count >= list->capacity) {
        list->capacity *= 2;
        list->windows = realloc(list->windows, list->capacity * sizeof(HWND));
    }
    
    list->windows[list->count++] = hwnd;
    return TRUE;
}

__declspec(dllexport) int enum_all_windows(HWND** windows, int* count) {
    WindowList list;
    list.windows = malloc(100 * sizeof(HWND));
    list.count = 0;
    list.capacity = 100;
    
    if (!EnumWindows(enum_windows_callback, (LPARAM)&list)) {
        free(list.windows);
        return 0;
    }
    
    *windows = list.windows;
    *count = list.count;
    return 1;
}

__declspec(dllexport) void free_window_list(HWND* windows) {
    free(windows);
}

__declspec(dllexport) int get_monitor_info_primary(int* left, int* top, int* right, int* bottom) {
    MONITORINFO mi;
    mi.cbSize = sizeof(MONITORINFO);
    
    HMONITOR monitor = MonitorFromPoint((POINT){0, 0}, MONITOR_DEFAULTTOPRIMARY);
    if (GetMonitorInfo(monitor, &mi)) {
        *left = mi.rcMonitor.left;
        *top = mi.rcMonitor.top;
        *right = mi.rcMonitor.right;
        *bottom = mi.rcMonitor.bottom;
        return 1;
    }
    return 0;
}

__declspec(dllexport) int enable_dwm_composition(int enable) {
    return DwmEnableComposition(enable ? DWM_EC_ENABLECOMPOSITION : DWM_EC_DISABLECOMPOSITION) == S_OK ? 1 : 0;
}

__declspec(dllexport) int extend_frame_into_client_area(HWND hwnd, int left, int right, int top, int bottom) {
    MARGINS margins = {left, right, top, bottom};
    return DwmExtendFrameIntoClientArea(hwnd, &margins) == S_OK ? 1 : 0;
}
