use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub title: String,
    pub process: String,
}

const VSCODE_SUFFIX: &str = "visual studio code";
const VSCODE_PROCESSES: [&str; 3] = ["code", "code - insiders", "electron"];
const TERMINAL_PROCESSES: [&str; 3] = ["windowsterminal", "terminal", "iterm2"];
const TITLE_SEPARATORS: [&str; 2] = [" - ", " — "];

fn process_base(process: &str) -> String {
    let name = process.to_lowercase();
    name.strip_suffix(".exe").map(str::to_string).unwrap_or(name)
}

fn title_segments(title: &str) -> Vec<String> {
    let mut parts = vec![title.to_lowercase()];
    for sep in TITLE_SEPARATORS {
        parts = parts.iter().flat_map(|p| p.split(sep).map(str::to_string).collect::<Vec<_>>()).collect();
    }
    parts
}

pub fn pick_window(windows: &[WindowInfo], project: &str) -> Option<usize> {
    let project = project.trim().to_lowercase();
    if project.is_empty() {
        return None;
    }
    let is_vscode_of_project = |w: &WindowInfo| {
        let is_vscode = w.title.to_lowercase().ends_with(VSCODE_SUFFIX)
            || VSCODE_PROCESSES.contains(&process_base(&w.process).as_str());
        is_vscode && title_segments(&w.title).iter().any(|part| part.trim_start_matches('●').trim() == project)
    };
    let is_terminal_of_project = |w: &WindowInfo| {
        TERMINAL_PROCESSES.contains(&process_base(&w.process).as_str()) && w.title.to_lowercase().contains(&project)
    };
    windows
        .iter()
        .position(is_vscode_of_project)
        .or_else(|| windows.iter().position(is_terminal_of_project))
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn parse_lsof_pids(output: &str, own_pid: u32) -> Option<u32> {
    output
        .lines()
        .filter_map(|line| line.strip_prefix('p'))
        .filter_map(|pid| pid.trim().parse::<u32>().ok())
        .find(|&pid| pid != own_pid)
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn parse_ps(output: &str) -> HashMap<u32, u32> {
    output
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let pid = fields.next()?.parse().ok()?;
            let ppid = fields.next()?.parse().ok()?;
            Some((pid, ppid))
        })
        .collect()
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn parse_window_list(output: &str) -> Vec<(u32, WindowInfo, usize)> {
    output
        .lines()
        .filter_map(|line| {
            let mut fields = line.splitn(4, '\t');
            let pid = fields.next()?.trim().parse().ok()?;
            let process = fields.next()?.to_string();
            let index = fields.next()?.trim().parse().ok()?;
            let title = fields.next()?.trim().to_string();
            (!title.is_empty()).then_some((pid, WindowInfo { title, process }, index))
        })
        .collect()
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

#[cfg(not(any(windows, target_os = "macos")))]
pub fn focus_session(_pid: Option<u32>, _project: &str) -> bool {
    false
}

#[cfg(windows)]
pub fn pid_of_peer(peer: std::net::SocketAddr) -> Option<u32> {
    win::pid_of_local_port(peer.port())
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn pid_of_peer(_peer: std::net::SocketAddr) -> Option<u32> {
    None
}

#[cfg(target_os = "macos")]
pub fn focus_session(pid: Option<u32>, project: &str) -> bool {
    if !mac::accessibility_trusted(true) {
        return false;
    }
    let windows = mac::list_windows();
    let owned: Vec<(u32, WindowInfo)> = windows.iter().map(|(pid, info, _)| (*pid, info.clone())).collect();
    let by_process = pid.and_then(|pid| pick_session_window(&owned, &ancestry(pid, &mac::parent_map()), project));
    let infos: Vec<WindowInfo> = owned.into_iter().map(|(_, info)| info).collect();
    match by_process.or_else(|| pick_window(&infos, project)) {
        Some(i) => mac::raise(windows[i].0, windows[i].2),
        None => false,
    }
}

#[cfg(target_os = "macos")]
pub fn pid_of_peer(peer: std::net::SocketAddr) -> Option<u32> {
    mac::pid_of_local_port(peer.port())
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn is_automation_denied(stderr: &str) -> bool {
    stderr.contains("-1743")
}

/// Why going to a session can't work right now, as a notice (title, detail).
#[cfg(target_os = "macos")]
pub fn focus_blocker() -> Option<(&'static str, &'static str)> {
    if !mac::accessibility_trusted(false) {
        return Some((
            "Acessibilidade",
            "Permita a NEX Island em Privacidade e Segurança → Acessibilidade para ir até a sessão",
        ));
    }
    mac::automation_denied().then_some((
        "Automação",
        "Permita a NEX Island controlar o System Events em Privacidade e Segurança → Automação",
    ))
}

#[cfg(not(target_os = "macos"))]
pub fn focus_blocker() -> Option<(&'static str, &'static str)> {
    None
}

#[cfg(target_os = "macos")]
mod mac {
    use super::{is_automation_denied, parse_lsof_pids, parse_ps, parse_window_list, WindowInfo};
    use objc2_foundation::{NSDictionary, NSNumber, NSString};
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::process::Command;
    use std::sync::atomic::{AtomicBool, Ordering};

    static AUTOMATION_DENIED: AtomicBool = AtomicBool::new(false);

    const LIST_WINDOWS: &str = r#"
set out to ""
tell application "System Events"
    repeat with p in (every process whose visible is true)
        set pid to unix id of p
        set pname to name of p
        set i to 0
        repeat with w in (windows of p)
            set i to i + 1
            try
                set out to out & pid & tab & pname & tab & i & tab & (name of w) & linefeed
            end try
        end repeat
    end repeat
end tell
return out
"#;

    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
    }

    fn output(program: &str, args: &[&str]) -> Option<String> {
        let out = Command::new(program).args(args).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn osascript(script: &str) -> Option<String> {
        let out = Command::new("osascript").args(["-e", script]).output().ok()?;
        AUTOMATION_DENIED.store(is_automation_denied(&String::from_utf8_lossy(&out.stderr)), Ordering::SeqCst);
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    pub fn automation_denied() -> bool {
        AUTOMATION_DENIED.load(Ordering::SeqCst)
    }

    /// With `prompt`, macOS adds the app to the Accessibility list and shows its own dialog.
    pub fn accessibility_trusted(prompt: bool) -> bool {
        let key = NSString::from_str("AXTrustedCheckOptionPrompt");
        let value = NSNumber::new_bool(prompt);
        let options = NSDictionary::from_slices(&[&*key], &[&*value]);
        unsafe { AXIsProcessTrustedWithOptions(objc2::rc::Retained::as_ptr(&options).cast()) }
    }

    pub fn pid_of_local_port(port: u16) -> Option<u32> {
        let filter = format!("-iTCP@127.0.0.1:{port}");
        let out = output("lsof", &["-nP", &filter, "-sTCP:ESTABLISHED", "-Fp"])?;
        parse_lsof_pids(&out, std::process::id())
    }

    pub fn parent_map() -> HashMap<u32, u32> {
        output("ps", &["-axo", "pid=,ppid="]).map(|out| parse_ps(&out)).unwrap_or_default()
    }

    pub fn list_windows() -> Vec<(u32, WindowInfo, usize)> {
        osascript(LIST_WINDOWS).map(|out| parse_window_list(&out)).unwrap_or_default()
    }

    pub fn raise(pid: u32, index: usize) -> bool {
        let script = format!(
            "tell application \"System Events\"
             set p to first process whose unix id is {pid}
             set frontmost of p to true
             perform action \"AXRaise\" of window {index} of p
             end tell"
        );
        osascript(&script).is_some()
    }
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
        let ws = [w("x.rs - nex-island - Visual Studio Code", "Code.exe")];
        assert_eq!(pick_window(&ws, "nex-island"), Some(0));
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
            (5, w("main.rs - nex-island - Visual Studio Code", "Code.exe")),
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
    fn mac_vscode_title_with_em_dash() {
        let ws = [w("main.ts — nex-island", "Code")];
        assert_eq!(pick_window(&ws, "nex-island"), Some(0));
    }

    #[test]
    fn mac_dirty_marker_and_prefix_project() {
        let ws = [w("a.ts — api-mate", "Code"), w("● b.ts — api", "Code")];
        assert_eq!(pick_window(&ws, "api"), Some(1));
    }

    #[test]
    fn mac_terminal_fallback() {
        let ws = [w("nex-island — -zsh — 80×24", "Terminal")];
        assert_eq!(pick_window(&ws, "nex-island"), Some(0));
    }

    #[test]
    fn lsof_skips_own_pid() {
        assert_eq!(parse_lsof_pids("p100\nf5\np200\nf7\n", 100), Some(200));
    }

    #[test]
    fn lsof_only_own_pid_is_none() {
        assert_eq!(parse_lsof_pids("p100\nf5\n", 100), None);
    }

    #[test]
    fn lsof_empty_is_none() {
        assert_eq!(parse_lsof_pids("", 100), None);
    }

    #[test]
    fn ps_parses_pairs_and_skips_garbage() {
        assert_eq!(parse_ps("  1     0\n 50  1\nbad\n"), HashMap::from([(1, 0), (50, 1)]));
    }

    #[test]
    fn detects_automation_denied() {
        assert!(is_automation_denied(
            "execution error: Not authorized to send Apple events to System Events. (-1743)"
        ));
        assert!(!is_automation_denied("execution error: Can't get window 3. (-1719)"));
        assert!(!is_automation_denied(""));
    }

    #[test]
    fn parses_window_list_lines() {
        let out = "512\tCode\t1\tmain.ts — nex-island\n512\tCode\t2\t\nbad\n77\tTerminal\t1\tzsh\n";
        let parsed: Vec<(u32, String, String, usize)> = parse_window_list(out)
            .into_iter()
            .map(|(pid, info, index)| (pid, info.title, info.process, index))
            .collect();
        assert_eq!(
            parsed,
            vec![
                (512, "main.ts — nex-island".to_string(), "Code".to_string(), 1),
                (77, "zsh".to_string(), "Terminal".to_string(), 1),
            ]
        );
    }

    #[test]
    fn empty_project_returns_none() {
        let ws = [w("Visual Studio Code", "Code.exe")];
        assert_eq!(pick_window(&ws, ""), None);
    }
}
