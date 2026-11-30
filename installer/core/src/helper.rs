use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::startup::{xml_escape, TASK_PREFIX};

pub const EXE: &str = "qs-window-helper.exe";
pub const DLL: &str = "VirtualDesktopAccessor.dll";
pub const DWM_HOST: &str = "qs-dwm-clip-host.exe";
pub const DWM_DLL: &str = "qs-dwm-clip.dll";
// The helper and the native DWM clip host run from Program Files, not from
// app/. Windows does not search app/ for their MSVC runtime dependencies.
pub const VC_RUNTIME_DLLS: [&str; 6] = [
	"msvcp140.dll",
	"msvcp140_1.dll",
	"msvcp140_2.dll",
	"msvcp140_atomic_wait.dll",
	"vcruntime140.dll",
	"vcruntime140_1.dll",
];
pub const INSTALL_ARG: &str = "--helper-install";
pub const REMOVE_ARG: &str = "--helper-remove";
pub const TASK_DESCRIPTION: &str = "Lets Riceport move and tile windows of apps that run as administrator.";

pub fn task_name(sid: &str) -> String {
	format!("{TASK_PREFIX}-helper-{}", sid.trim())
}

pub fn valid_sid(sid: &str) -> bool {
	sid.starts_with("S-1-") && sid.len() < 200 && sid.chars().all(|c| c.is_ascii_digit() || c == '-' || c == 'S')
}

pub fn program_dir() -> Option<PathBuf> {
	use windows::Win32::UI::Shell::FOLDERID_ProgramFiles;
	crate::win::known_folder(&FOLDERID_ProgramFiles).map(|p| p.join("Riceport"))
}

pub fn task_xml(user: &str, exe: &str) -> String {
	let user = xml_escape(user);
	let mut x = String::new();
	x.push_str("<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">");
	x.push_str("<RegistrationInfo><Description>");
	x.push_str(&xml_escape(TASK_DESCRIPTION));
	x.push_str("</Description></RegistrationInfo>");
	x.push_str("<Triggers><LogonTrigger><Enabled>true</Enabled><UserId>");
	x.push_str(&user);
	x.push_str("</UserId></LogonTrigger></Triggers>");
	x.push_str("<Principals><Principal id=\"Author\"><UserId>");
	x.push_str(&user);
	x.push_str("</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>");
	x.push_str("<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>");
	x.push_str("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>");
	x.push_str("<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>");
	x.push_str("<StartWhenAvailable>true</StartWhenAvailable>");
	x.push_str("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>4</Priority><Enabled>true</Enabled></Settings>");
	x.push_str("<Actions Context=\"Author\"><Exec><Command>");
	x.push_str(&xml_escape(&crate::startup::task_command(exe)));
	x.push_str("</Command></Exec></Actions></Task>");
	x
}

/// Whether the account can run the helper elevated at all: an administrator whose
/// token Windows splits (or already runs elevated).
pub fn account_can_elevate() -> bool {
	use windows::Win32::Foundation::{CloseHandle, HANDLE};
	use windows::Win32::Security::{
		GetTokenInformation, TokenElevationType, TokenElevationTypeDefault, TOKEN_ELEVATION_TYPE, TOKEN_QUERY,
	};
	use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

	let mut token = HANDLE::default();
	if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.is_err() {
		return false;
	}
	let mut kind = TOKEN_ELEVATION_TYPE::default();
	let mut len = 0u32;
	let ok = unsafe {
		GetTokenInformation(
			token,
			TokenElevationType,
			Some((&mut kind as *mut TOKEN_ELEVATION_TYPE).cast()),
			std::mem::size_of::<TOKEN_ELEVATION_TYPE>() as u32,
			&mut len,
		)
	}
	.is_ok();
	let _ = unsafe { CloseHandle(token) };
	ok && kind != TokenElevationTypeDefault
}

fn same_file(a: &Path, b: &Path) -> bool {
	match (std::fs::read(a), std::fs::read(b)) {
		(Ok(x), Ok(y)) => x == y,
		_ => false,
	}
}

fn same_optional_file(src: &Path, installed: &Path) -> bool {
	if src.exists() {
		same_file(src, installed)
	} else {
		!installed.exists()
	}
}

/// Whether Program Files already holds this helper and its task is registered.
pub fn is_current(src_dir: &Path, sid: &str) -> bool {
	let Some(dir) = program_dir() else { return false };
	same_file(&src_dir.join(EXE), &dir.join(EXE))
		&& same_file(&src_dir.join(DLL), &dir.join(DLL))
		&& same_optional_file(&src_dir.join(DWM_HOST), &dir.join(DWM_HOST))
		&& same_optional_file(&src_dir.join(DWM_DLL), &dir.join(DWM_DLL))
		&& VC_RUNTIME_DLLS.iter().all(|file| same_optional_file(&src_dir.join(file), &dir.join(file)))
		&& matches!(crate::win::task_enabled(&task_name(sid)), Ok(Some(true)))
}

pub fn is_installed(sid: &str) -> bool {
	program_dir().is_some_and(|d| d.join(EXE).exists())
		|| matches!(crate::win::task_enabled(&task_name(sid)), Ok(Some(_)))
}

fn stop_running(dir: &Path) {
	for p in crate::win::find_processes(&[EXE]) {
		if p.path.as_os_str().is_empty() || crate::win::path_in(&p.path, dir) {
			crate::win::terminate(p.pid);
		}
	}
}

fn copy_retrying(from: &Path, to: &Path) -> Result<(), String> {
	let mut last = String::new();
	for _ in 0..20 {
		match std::fs::copy(from, to) {
			Ok(_) => return Ok(()),
			Err(e) => last = format!("{}: {e}", to.display()),
		}
		std::thread::sleep(Duration::from_millis(250));
	}
	Err(last)
}

fn copy_optional(from: &Path, to: &Path) -> Result<(), String> {
	if from.exists() {
		copy_retrying(from, to)
	} else if to.exists() {
		std::fs::remove_file(to).map_err(|e| format!("{}: {e}", to.display()))
	} else {
		Ok(())
	}
}

fn copy_vc_runtime(src_dir: &Path, dest_dir: &Path) -> Result<(), String> {
	if !src_dir.join("vcruntime140.dll").is_file() {
		return Err(format!("{} is missing the bundled Visual C++ runtime", src_dir.display()));
	}
	for dll in VC_RUNTIME_DLLS {
		copy_optional(&src_dir.join(dll), &dest_dir.join(dll))?;
	}
	Ok(())
}

fn host_runtime_available(dir: &Path) -> bool {
	VC_RUNTIME_DLLS.iter().all(|dll| dir.join(dll).is_file())
}

fn schtasks(args: &[&str]) {
	let Some(system) = std::env::var_os("SystemRoot") else { return };
	let exe = PathBuf::from(system).join("System32").join("schtasks.exe");
	let _ = crate::win::run(&exe, args, Duration::from_secs(15));
}

/// Runs in the elevated copy of the setup.
pub fn install(src_dir: &Path, user: &str, sid: &str) -> Result<(), String> {
	if !valid_sid(sid) || user.trim().is_empty() {
		return Err("invalid account".into());
	}
	let dir = program_dir().ok_or("Program Files was not found")?;
	let name = task_name(sid);
	schtasks(&["/End", "/TN", &name]);
	stop_running(&dir);
	std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
	copy_retrying(&src_dir.join(EXE), &dir.join(EXE))?;
	copy_retrying(&src_dir.join(DLL), &dir.join(DLL))?;
	copy_optional(&src_dir.join(DWM_HOST), &dir.join(DWM_HOST))?;
	copy_optional(&src_dir.join(DWM_DLL), &dir.join(DWM_DLL))?;
	copy_vc_runtime(src_dir, &dir)?;
	let exe = dir.join(EXE);
	crate::win::register_task(&name, &task_xml(user, &exe.display().to_string()))?;
	schtasks(&["/Run", "/TN", &name]);
	Ok(())
}

/// Runs in the elevated copy of the setup.
pub fn remove(sid: &str) -> Result<(), String> {
	if !valid_sid(sid) {
		return Err("invalid account".into());
	}
	let name = task_name(sid);
	schtasks(&["/End", "/TN", &name]);
	if let Some(dir) = program_dir() {
		let host = dir.join(DWM_HOST);
		if host.exists() {
			// Repair installs made before the runtime was copied to Program Files.
			// Never launch a host missing its local DLLs: Windows would show a modal
			// loader error that can hold the uninstall open indefinitely.
			let source = crate::win::detect_paths().install_dir;
			for dll in VC_RUNTIME_DLLS {
				if !dir.join(dll).exists() && source.join(dll).is_file() {
					let _ = copy_retrying(&source.join(dll), &dir.join(dll));
				}
			}
			if host_runtime_available(&dir) {
				let _ = crate::win::run(&host, &["--stop"], Duration::from_secs(15));
			}
		}
	}
	crate::win::delete_task(&name)?;
	if let Some(dir) = program_dir() {
		stop_running(&dir);
		for file in [EXE, DLL, DWM_HOST, DWM_DLL].into_iter().chain(VC_RUNTIME_DLLS) {
			let path = dir.join(file);
			if path.exists() {
				std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
			}
		}
		let _ = std::fs::remove_dir(&dir);
	}
	Ok(())
}

fn quote(arg: &str) -> String {
	let mut out = String::from("\"");
	let mut slashes = 0;
	for c in arg.chars() {
		match c {
			'\\' => slashes += 1,
			'"' => {
				out.push_str(&"\\".repeat(slashes * 2 + 1));
				out.push('"');
				slashes = 0;
				continue;
			}
			_ => {
				out.push_str(&"\\".repeat(slashes));
				slashes = 0;
				out.push(c);
				continue;
			}
		}
	}
	out.push_str(&"\\".repeat(slashes * 2));
	out.push('"');
	out
}

pub enum Elevated {
	Done(u32),
	Cancelled,
	Failed(String),
}

/// Starts this setup again as administrator with `args` and waits for it. Windows
/// asks the user for permission; declining comes back as `Cancelled`.
pub fn run_elevated(args: &[&str]) -> Elevated {
	use windows::core::{w, HSTRING, PCWSTR};
	use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
	use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
	use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
	use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

	let exe = match std::env::current_exe() {
		Ok(p) => p,
		Err(e) => return Elevated::Failed(e.to_string()),
	};
	let file = HSTRING::from(exe.as_os_str());
	let params = HSTRING::from(args.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" "));
	let mut info = SHELLEXECUTEINFOW {
		cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
		fMask: SEE_MASK_NOCLOSEPROCESS,
		lpVerb: w!("runas"),
		lpFile: PCWSTR(file.as_ptr()),
		lpParameters: PCWSTR(params.as_ptr()),
		nShow: SW_HIDE.0,
		..Default::default()
	};
	if let Err(e) = unsafe { ShellExecuteExW(&mut info) } {
		return if e.code() == ERROR_CANCELLED.to_hresult() {
			Elevated::Cancelled
		} else {
			Elevated::Failed(e.message())
		};
	}
	if info.hProcess.is_invalid() {
		return Elevated::Failed("no process".into());
	}
	unsafe { WaitForSingleObject(info.hProcess, INFINITE) };
	let mut code = 1u32;
	let _ = unsafe { GetExitCodeProcess(info.hProcess, &mut code) };
	let _ = unsafe { CloseHandle(info.hProcess) };
	Elevated::Done(code)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn helper_copies_runtime_beside_native_executables() {
		let base = std::env::temp_dir().join(format!("riceport-helper-vc-runtime-{}", std::process::id()));
		let src = base.join("app");
		let dst = base.join("program-files");
		let _ = std::fs::remove_dir_all(&base);
		std::fs::create_dir_all(&src).unwrap();
		std::fs::create_dir_all(&dst).unwrap();
		assert!(copy_vc_runtime(&src, &dst).is_err());
		for dll in VC_RUNTIME_DLLS {
			std::fs::write(src.join(dll), format!("runtime {dll}")).unwrap();
		}
		copy_vc_runtime(&src, &dst).unwrap();
		assert!(host_runtime_available(&dst));
		assert!(VC_RUNTIME_DLLS.iter().all(|dll| same_file(&src.join(dll), &dst.join(dll))));
		std::fs::remove_dir_all(&base).unwrap();
	}

	#[test]
	fn arm64_without_dwm_binaries_does_not_require_x64_helpers() {
		let base = std::env::temp_dir().join(format!("riceport-optional-dwm-{}", std::process::id()));
		let src = base.join("src");
		let dst = base.join("dst");
		let _ = std::fs::remove_dir_all(&base);
		std::fs::create_dir_all(&src).unwrap();
		std::fs::create_dir_all(&dst).unwrap();
		let source = src.join(DWM_DLL);
		let target = dst.join(DWM_DLL);
		assert!(same_optional_file(&source, &target));
		std::fs::write(&target, b"stale x64").unwrap();
		assert!(!same_optional_file(&source, &target));
		copy_optional(&source, &target).unwrap();
		assert!(!target.exists());
		std::fs::write(&source, b"fresh x64").unwrap();
		copy_optional(&source, &target).unwrap();
		assert!(same_optional_file(&source, &target));
		std::fs::remove_dir_all(&base).unwrap();
	}

	#[test]
	fn quoting_keeps_paths_and_spaces() {
		assert_eq!(quote(r"C:\Users\Tom Jerry\app"), r#""C:\Users\Tom Jerry\app""#);
		assert_eq!(quote(r"C:\dir\"), r#""C:\dir\\""#);
		assert_eq!(quote(r#"a"b"#), r#""a\"b""#);
	}

	#[test]
	fn sids_are_checked() {
		assert!(valid_sid("S-1-5-21-1822754706-2574492166-1691883299-1001"));
		assert!(!valid_sid("S-1-5; rm"));
		assert!(!valid_sid("Administrators"));
	}

	#[test]
	fn task_runs_highest_for_the_user() {
		let xml = task_xml("PC\\Tom & Jerry", r"C:\Program Files\Riceport\qs-window-helper.exe");
		assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
		assert!(xml.contains("<UserId>PC\\Tom &amp; Jerry</UserId>"));
		assert!(xml.contains("<Command>&quot;C:\\Program Files\\Riceport\\qs-window-helper.exe&quot;</Command>"));
	}
}
