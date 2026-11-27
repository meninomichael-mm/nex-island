use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub title: String,
    pub process: String,
}

const VSCODE_SUFFIX: &str = "visual studio code";
const TERMINAL_PROCESS: &str = "windowsterminal.exe";

pub fn pick_window(windows: &[WindowInfo], project: &str) -> Option<usize> {
    let project = project.trim().to_lowercase();
    if project.is_empty() {
        return None;
    }
    let is_vscode_of_project = |w: &WindowInfo| {
        let title = w.title.to_lowercase();
        title.ends_with(VSCODE_SUFFIX)
            && title.split(" - ").any(|part| part.trim_start_matches('●').trim() == project)
    };
    let is_terminal_of_project = |w: &WindowInfo| {
        w.process.to_lowercase().ends_with(TERMINAL_PROCESS) && w.title.to_lowercase().contains(&project)
    };
    windows
        .iter()
        .position(is_vscode_of_project)
        .or_else(|| windows.iter().position(is_terminal_of_project))
}

pub fn ancestry(pid: u32, parents: &HashMap<u32, u32>) -> Vec<u32> {
    let mut chain = vec![pid];
    let mut seen = HashSet::from([pid]);
    let mut current = pid;
    while let Some(&parent) = parents.get(&current) {
        if parent == 0 || !seen.insert(parent) {
            break;
        }
        chain.push(parent);
        current = parent;
    }
    chain
}

pub fn pick_session_window(windows: &[(u32, WindowInfo)], chain: &[u32], project: &str) -> Option<usize> {
    chain.iter().find_map(|pid| {
        let owned: Vec<usize> = (0..windows.len()).filter(|&i| windows[i].0 == *pid).collect();
        let first = *owned.first()?;
        let infos: Vec<WindowInfo> = owned.iter().map(|&i| windows[i].1.clone()).collect();
        Some(pick_window(&infos, project).map(|k| owned[k]).unwrap_or(first))
    })
}

#[cfg(windows)]
pub fn focus_session(pid: Option<u32>, project: &str) -> bool {
    let windows = win::list_windows();
    let owned: Vec<(u32, WindowInfo)> = windows.iter().map(|(_, pid, info)| (*pid, info.clone())).collect();
    let by_process = pid.and_then(|pid| pick_session_window(&owned, &ancestry(pid, &win::parent_map()), project));
    let infos: Vec<WindowInfo> = owned.into_iter().map(|(_, info)| info).collect();
    match by_process.or_else(|| pick_window(&infos, project)) {
        Some(i) => win::bring_to_front(windows[i].0),
        None => false,
    }
}

#[cfg(not(windows))]
pub fn focus_session(_pid: Option<u32>, _project: &str) -> bool {
    false
}

#[cfg(windows)]
pub fn pid_of_peer(peer: std::net::SocketAddr) -> Option<u32> {
    win::pid_of_local_port(peer.port())
}

#[cfg(not(windows))]
pub fn pid_of_peer(_peer: std::net::SocketAddr) -> Option<u32> {
    None
}

#[cfg(windows)]
pub(crate) mod win {
    use super::WindowInfo;
    use std::collections::HashMap;
    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, MIB_TCPTABLE_OWNER_PID, TCP_TABLE_OWNER_PID_ALL,
    };
    use windows::Win32::Networking::WinSock::AF_INET;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Threading::{
        AttachThreadInput, GetCurrentThreadId, OpenProcess, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
        IsWindowVisible, SW_RESTORE, SetForegroundWindow, ShowWindow,
    };
    use windows::core::{BOOL, PWSTR};

    unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let out = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
        if unsafe { IsWindowVisible(hwnd) }.as_bool() {
            out.push(hwnd);
        }
        BOOL(1)
    }

    fn title_of(hwnd: HWND) -> String {
        let mut buf = [0u16; 512];
        let n = unsafe { GetWindowTextW(hwnd, &mut buf) };
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }

    fn pid_of(hwnd: HWND) -> u32 {
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        pid
    }

    fn process_name(pid: u32) -> String {
        let Ok(handle) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
            return String::new();
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = unsafe {
            QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
        };
        let _ = unsafe { CloseHandle(handle) };
        if ok.is_err() {
            return String::new();
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit('\\').next().unwrap_or("").to_string()
    }

    pub fn list_windows() -> Vec<(HWND, u32, WindowInfo)> {
        let mut handles: Vec<HWND> = Vec::new();
        let _ = unsafe { EnumWindows(Some(collect), LPARAM(&mut handles as *mut _ as isize)) };
        handles
            .into_iter()
            .map(|h| {
                let pid = pid_of(h);
                (h, pid, WindowInfo { title: title_of(h), process: process_name(pid) })
            })
            .filter(|(_, _, w)| !w.title.is_empty())
            .collect()
    }

    pub fn parent_map() -> HashMap<u32, u32> {
        let mut parents = HashMap::new();
        let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
            return parents;
        };
        let mut entry =
            PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok();
        while ok {
            parents.insert(entry.th32ProcessID, entry.th32ParentProcessID);
            ok = unsafe { Process32NextW(snapshot, &mut entry) }.is_ok();
        }
        let _ = unsafe { CloseHandle(snapshot) };
        parents
    }

    pub fn pid_of_local_port(port: u16) -> Option<u32> {
        let family = AF_INET.0 as u32;
        let mut size = 0u32;
        unsafe { GetExtendedTcpTable(None, &mut size, false, family, TCP_TABLE_OWNER_PID_ALL, 0) };
        let mut buf = vec![0u8; size as usize + 4096];
        let mut size = buf.len() as u32;
        let status = unsafe {
            GetExtendedTcpTable(Some(buf.as_mut_ptr().cast()), &mut size, false, family, TCP_TABLE_OWNER_PID_ALL, 0)
        };
        if status != 0 {
            return None;
        }
        let table = buf.as_ptr().cast::<MIB_TCPTABLE_OWNER_PID>();
        let count = unsafe { std::ptr::read_unaligned(std::ptr::addr_of!((*table).dwNumEntries)) } as usize;
        let rows = unsafe { std::ptr::addr_of!((*table).table).cast::<MIB_TCPROW_OWNER_PID>() };
        (0..count)
            .map(|i| unsafe { std::ptr::read_unaligned(rows.add(i)) })
            .find(|row| u16::from_be(row.dwLocalPort as u16) == port)
            .map(|row| row.dwOwningPid)
    }

    pub fn bring_to_front(hwnd: HWND) -> bool {
        unsafe {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            if SetForegroundWindow(hwnd).as_bool() {
                return true;
            }
            let foreground = GetForegroundWindow();
            let fg_thread = GetWindowThreadProcessId(foreground, None);
            let me = GetCurrentThreadId();
            let _ = AttachThreadInput(me, fg_thread, true);
            let done = SetForegroundWindow(hwnd).as_bool();
            let _ = AttachThreadInput(me, fg_thread, false);
            done
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn w(title: &str, process: &str) -> WindowInfo {
        WindowInfo { title: title.into(), process: process.into() }
    }

    #[test]
    fn prefers_vscode_window_of_the_project() {
        let ws = [
            w("api-mate", "WindowsTerminal.exe"),
            w("main.ts - api-mate - Visual Studio Code", "Code.exe"),
        ];
        assert_eq!(pick_window(&ws, "api-mate"), Some(1));
    }

    #[test]
    fn matches_whole_folder_segment_only() {
        let ws = [
            w("app.ts - api-mate-prevention - Visual Studio Code", "Code.exe"),
            w("● api-mate - Visual Studio Code", "Code.exe"),
        ];
        assert_eq!(pick_window(&ws, "api-mate"), Some(1));
    }

    #[test]
    fn matching_is_case_insensitive() {
        let ws = [w("x.rs - Claude-Island - Visual Studio Code", "Code.exe")];
        assert_eq!(pick_window(&ws, "claude-island"), Some(0));
    }

    #[test]
    fn falls_back_to_windows_terminal() {
        let ws = [
            w("api-mate - Notepad", "notepad.exe"),
            w("PowerShell - api-mate", "WindowsTerminal.exe"),
        ];
        assert_eq!(pick_window(&ws, "api-mate"), Some(1));
    }

    #[test]
    fn ignores_other_apps_and_returns_none() {
        let ws = [w("api-mate - Notepad", "notepad.exe")];
        assert_eq!(pick_window(&ws, "api-mate"), None);
    }

    #[cfg(windows)]
    #[test]
    fn resolves_the_pid_behind_a_local_connection() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let client = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (_server, peer) = listener.accept().unwrap();
        assert_eq!(peer, client.local_addr().unwrap());
        assert_eq!(pid_of_peer(peer), Some(std::process::id()));
    }

    #[test]
    fn ancestry_walks_up_to_the_root() {
        let parents = HashMap::from([(10, 5), (5, 1)]);
        assert_eq!(ancestry(10, &parents), vec![10, 5, 1]);
    }

    #[test]
    fn ancestry_stops_on_cycles() {
        let parents = HashMap::from([(10, 5), (5, 10)]);
        assert_eq!(ancestry(10, &parents), vec![10, 5]);
    }

    #[test]
    fn prefers_the_window_of_the_closest_ancestor() {
        let ws = [
            (1, w("Explorer", "explorer.exe")),
            (5, w("Untitled (Workspace) - Visual Studio Code", "Code.exe")),
        ];
        assert_eq!(pick_session_window(&ws, &[10, 7, 5, 1], "api-mate"), Some(1));
    }

    #[test]
    fn picks_the_project_window_among_several_of_the_same_process() {
        let ws = [
            (5, w("main.rs - claude-island - Visual Studio Code", "Code.exe")),
            (5, w("app.ts - api-mate - Visual Studio Code", "Code.exe")),
        ];
        assert_eq!(pick_session_window(&ws, &[10, 5], "api-mate"), Some(1));
    }

    #[test]
    fn falls_back_to_the_first_window_of_the_owner() {
        let ws = [
            (5, w("Chat - Untitled (Workspace) - Visual Studio Code", "Code.exe")),
            (5, w("other - Visual Studio Code", "Code.exe")),
        ];
        assert_eq!(pick_session_window(&ws, &[10, 5], "api-mate"), Some(0));
    }

    #[test]
    fn returns_none_when_no_ancestor_owns_a_window() {
        let ws = [(3, w("api-mate - Visual Studio Code", "Code.exe"))];
        assert_eq!(pick_session_window(&ws, &[10, 5], "api-mate"), None);
    }

    #[test]
    fn empty_project_returns_none() {
        let ws = [w("Visual Studio Code", "Code.exe")];
        assert_eq!(pick_window(&ws, ""), None);
    }
}
