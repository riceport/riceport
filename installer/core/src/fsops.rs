use std::collections::HashSet;
use std::ffi::OsString;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

fn clear_readonly(path: &Path) {
	if let Ok(meta) = std::fs::symlink_metadata(path) {
		let mut perm = meta.permissions();
		if perm.readonly() {
			#[allow(clippy::permissions_set_readonly_false)]
			perm.set_readonly(false);
			let _ = std::fs::set_permissions(path, perm);
		}
	}
}

fn clear_readonly_tree(path: &Path) {
	clear_readonly(path);
	if let Ok(rd) = std::fs::read_dir(path) {
		for e in rd.flatten() {
			let p = e.path();
			if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
				clear_readonly_tree(&p);
			} else {
				clear_readonly(&p);
			}
		}
	}
}

pub fn remove_any(path: &Path) -> io::Result<()> {
	let mut last = None;
	for attempt in 0..6 {
		let meta = match std::fs::symlink_metadata(path) {
			Ok(m) => m,
			Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
			Err(e) => return Err(e),
		};
		let res = if meta.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) };
		match res {
			Ok(()) => return Ok(()),
			Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
			Err(e) => {
				last = Some(e);
				if attempt == 0 {
					clear_readonly_tree(path);
				}
				std::thread::sleep(Duration::from_millis(150 * (attempt + 1)));
			}
		}
	}
	Err(last.unwrap_or_else(|| io::Error::other("remove failed")))
}

/// A global Windows hook can leave mapped DLL images in unrelated processes.
/// Isolate versioned hook copies first, then retry. Other shared assets
/// (notably fonts) may also be open by unrelated processes. In that case the
/// install manifest is removed, and the remaining directories are returned
/// for deferred deletion after the next user sign-in.
pub fn remove_install_with_park_fallback(install: &Path) -> io::Result<Vec<PathBuf>> {
	if remove_any(install).is_ok() { return Ok(Vec::new()); }
	let mut pending_paths = Vec::new();
	let park = install.join("park");
	if park.is_dir() {
		let parent = install.parent().ok_or_else(|| io::Error::other("install folder has no parent"))?;
		let pending = parent.join(format!("park.pending-clean-{}-{}", std::process::id(), crate::log::stamp()));
		if std::fs::rename(&park, &pending).is_ok() {
			pending_paths.push(pending);
		}
	}
	if remove_any(install).is_err() && install.exists() {
		let manifest = install.join("install-manifest.json");
		remove_any(&manifest)?;
		pending_paths.push(install.to_path_buf());
	}
	Ok(pending_paths)
}

pub fn rename_retry(from: &Path, to: &Path) -> io::Result<()> {
	let mut last = None;
	for attempt in 0..5 {
		match std::fs::rename(from, to) {
			Ok(()) => return Ok(()),
			Err(e) => {
				last = Some(e);
				std::thread::sleep(Duration::from_millis(150 * (attempt + 1)));
			}
		}
	}
	Err(last.unwrap())
}

pub fn copy_dir(src: &Path, dst: &Path) -> io::Result<u64> {
	std::fs::create_dir_all(dst)?;
	let mut n = 0;
	for e in std::fs::read_dir(src)? {
		let e = e?;
		let to = dst.join(e.file_name());
		if e.file_type()?.is_dir() {
			n += copy_dir(&e.path(), &to)?;
		} else {
			std::fs::copy(e.path(), &to)?;
			n += 1;
		}
	}
	Ok(n)
}

pub fn mirror_dir(src: &Path, dst: &Path, keep: &[&str]) -> io::Result<()> {
	std::fs::create_dir_all(dst)?;
	let mut present = HashSet::new();
	for e in std::fs::read_dir(src)? {
		let e = e?;
		present.insert(e.file_name().to_string_lossy().to_lowercase());
		let to = dst.join(e.file_name());
		if e.file_type()?.is_dir() {
			if to.is_file() {
				remove_any(&to)?;
			}
			mirror_dir(&e.path(), &to, keep)?;
		} else {
			if to.is_dir() {
				remove_any(&to)?;
			}
			clear_readonly(&to);
			std::fs::copy(e.path(), &to)?;
		}
	}
	for e in std::fs::read_dir(dst)? {
		let e = e?;
		let name = e.file_name().to_string_lossy().to_lowercase();
		if present.contains(&name) || keep.iter().any(|k| k.eq_ignore_ascii_case(&name)) {
			continue;
		}
		remove_any(&e.path())?;
	}
	Ok(())
}

pub fn move_json_files(from: &Path, to: &Path, moved: &mut Vec<OsString>) -> Result<(), (PathBuf, io::Error)> {
	let Ok(rd) = std::fs::read_dir(from) else {
		return Ok(());
	};
	for e in rd.flatten() {
		let p = e.path();
		if !p.is_file() || !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("json")) {
			continue;
		}
		std::fs::create_dir_all(to)
			.and_then(|_| std::fs::copy(&p, to.join(e.file_name())))
			.and_then(|_| std::fs::remove_file(&p))
			.map_err(|err| (p.clone(), err))?;
		moved.push(e.file_name());
	}
	Ok(())
}

pub fn copy_back(from: &Path, to: &Path, names: &[OsString]) -> io::Result<()> {
	let mut first = None;
	for name in names {
		if let Err(e) = std::fs::copy(from.join(name), to.join(name)) {
			first.get_or_insert(e);
		}
	}
	first.map_or(Ok(()), Err)
}

pub fn missing_or_empty(dir: &Path) -> bool {
	match std::fs::read_dir(dir) {
		Ok(mut rd) => rd.next().is_none(),
		Err(e) => e.kind() == io::ErrorKind::NotFound,
	}
}

pub fn dir_size(path: &Path) -> u64 {
	let mut total = 0;
	if let Ok(rd) = std::fs::read_dir(path) {
		for e in rd.flatten() {
			match e.file_type() {
				Ok(t) if t.is_dir() => total += dir_size(&e.path()),
				Ok(_) => total += e.metadata().map(|m| m.len()).unwrap_or(0),
				Err(_) => {}
			}
		}
	}
	total
}

pub struct Swap {
	pub target: PathBuf,
	pub previous: PathBuf,
	moved_out: Vec<std::ffi::OsString>,
	moved_in: Vec<std::ffi::OsString>,
	pub staging: PathBuf,
}

fn contents_match(a: &Path, b: &Path) -> io::Result<bool> {
	let a_meta = std::fs::symlink_metadata(a)?;
	let b_meta = std::fs::symlink_metadata(b)?;
	if a_meta.file_type().is_symlink() || b_meta.file_type().is_symlink() {
		return Ok(false);
	}
	if a_meta.is_dir() && b_meta.is_dir() {
		let entries = std::fs::read_dir(a)?.collect::<io::Result<Vec<_>>>()?;
		if entries.len() != std::fs::read_dir(b)?.count() {
			return Ok(false);
		}
		for entry in entries {
			if !contents_match(&entry.path(), &b.join(entry.file_name()))? {
				return Ok(false);
			}
		}
		return Ok(true);
	}
	if !a_meta.is_file() || !b_meta.is_file() || a_meta.len() != b_meta.len() {
		return Ok(false);
	}
	let mut old = std::fs::File::open(a)?;
	let mut new = std::fs::File::open(b)?;
	let mut old_buf = [0; 65536];
	let mut new_buf = [0; 65536];
	loop {
		let n = old.read(&mut old_buf)?;
		if n == 0 {
			return Ok(true);
		}
		new.read_exact(&mut new_buf[..n])?;
		if old_buf[..n] != new_buf[..n] {
			return Ok(false);
		}
	}
}

impl Swap {
	pub fn run(staging: &Path, target: &Path, previous: &Path, keep: &[&str]) -> io::Result<Swap> {
		remove_any(previous)?;
		std::fs::create_dir_all(previous)?;
		std::fs::create_dir_all(target)?;
		let mut swap = Swap {
			target: target.to_path_buf(),
			previous: previous.to_path_buf(),
			moved_out: Vec::new(),
			moved_in: Vec::new(),
			staging: staging.to_path_buf(),
		};
		let incoming: HashSet<String> =
			std::fs::read_dir(staging)?.flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect();
		let keep_fonts = target.join("fonts").is_dir()
			&& staging.join("fonts").is_dir()
			&& contents_match(&target.join("fonts"), &staging.join("fonts")).unwrap_or(false);
		let result = (|| -> io::Result<()> {
			for e in std::fs::read_dir(target)?.collect::<Vec<_>>() {
				let e = e?;
				let lower = e.file_name().to_string_lossy().to_lowercase();
				if keep_fonts && lower == "fonts" {
					continue;
				}
				if !incoming.contains(&lower) && keep.iter().any(|k| k.eq_ignore_ascii_case(&lower)) {
					continue;
				}
				rename_retry(&e.path(), &previous.join(e.file_name()))
					.map_err(|err| io::Error::new(err.kind(), format!("{} is in use ({err})", e.path().display())))?;
				swap.moved_out.push(e.file_name());
			}
			for e in std::fs::read_dir(staging)?.collect::<Vec<_>>() {
				let e = e?;
				if keep_fonts && e.file_name().to_string_lossy().eq_ignore_ascii_case("fonts") {
					continue;
				}
				rename_retry(&e.path(), &target.join(e.file_name()))?;
				swap.moved_in.push(e.file_name());
			}
			Ok(())
		})();
		match result {
			Ok(()) => Ok(swap),
			Err(e) => {
				let problems = swap.rollback();
				if problems.is_empty() {
					Err(e)
				} else {
					Err(io::Error::new(e.kind(), format!("{e}; undoing it failed: {}", problems.join("; "))))
				}
			}
		}
	}

	pub fn rollback(&mut self) -> Vec<String> {
		let mut problems = Vec::new();
		for name in self.moved_in.drain(..).rev() {
			let p = self.target.join(&name);
			if std::fs::rename(&p, self.staging.join(&name)).is_err() {
				if let Err(e) = remove_any(&p) {
					problems.push(format!("{}: {e}", p.display()));
				}
			}
		}
		for name in self.moved_out.drain(..).rev() {
			if let Err(e) = rename_retry(&self.previous.join(&name), &self.target.join(&name)) {
				problems.push(format!("{}: {e}", self.target.join(&name).display()));
			}
		}
		if problems.is_empty() {
			let _ = remove_any(&self.previous);
		} else {
			problems.push(format!("the old files that didn't go back are in {}", self.previous.display()));
		}
		problems
	}

	pub fn commit(mut self) -> io::Result<()> {
		self.moved_in.clear();
		self.moved_out.clear();
		let _ = remove_any(&self.staging);
		remove_any(&self.previous)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn uninstall_without_park_cleans_app() {
		let base = tmp("uninstall-no-park");
		let install = base.join("app");
		write(&install.join("qsw.exe"), "binary");
		assert!(remove_install_with_park_fallback(&install).unwrap().is_empty());
		assert!(!install.exists());
		remove_any(&base).unwrap();
	}

	#[cfg(windows)]
	#[test]
	fn uninstall_isolates_mapped_park_copy_without_closing_owner() {
		use windows::core::{HSTRING, PCWSTR};
		use windows::Win32::System::LibraryLoader::LoadLibraryW;
		#[link(name = "kernel32")]
		unsafe extern "system" {
			fn FreeLibrary(module: *mut std::ffi::c_void) -> i32;
		}
		let base = tmp("uninstall-locked-park");
		let install = base.join("app");
		let dll = install.join("park").join("qs-window-park-old.dll");
		write(&install.join("qsw.exe"), "binary");
		write(&install.join("install-manifest.json"), "{}");
		let system_dll = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap().join("System32/version.dll");
		std::fs::create_dir_all(dll.parent().unwrap()).unwrap();
		std::fs::copy(&system_dll, &dll).unwrap();
		let wide = HSTRING::from(dll.as_os_str());
		let mapped = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.unwrap();
		let pending = remove_install_with_park_fallback(&install).unwrap().remove(0);
		assert!(!install.exists());
		assert!(pending.join(dll.file_name().unwrap()).exists());
		assert_ne!(unsafe { FreeLibrary(mapped.0) }, 0);
		remove_any(&base).unwrap();
	}

	#[cfg(windows)]
	#[test]
	fn uninstall_defers_unrelated_locked_asset_without_install_manifest() {
		use std::os::windows::fs::OpenOptionsExt;
		let base = tmp("uninstall-locked-font");
		let install = base.join("app");
		write(&install.join("install-manifest.json"), "{}");
		write(&install.join("fonts/font.ttf"), "open font");
		let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(install.join("fonts/font.ttf")).unwrap();
		let pending = remove_install_with_park_fallback(&install).unwrap();
		assert!(pending.contains(&install));
		assert!(!install.join("install-manifest.json").exists());
		drop(held);
		remove_any(&base).unwrap();
	}

	fn tmp(name: &str) -> PathBuf {
		let d = std::env::temp_dir().join(format!("iiw-fs-{}-{name}", std::process::id()));
		let _ = remove_any(&d);
		std::fs::create_dir_all(&d).unwrap();
		d
	}

	fn write(p: &Path, s: &str) {
		std::fs::create_dir_all(p.parent().unwrap()).unwrap();
		std::fs::write(p, s).unwrap();
	}

	#[test]
	fn swap_commit_and_rollback() {
		let d = tmp("swap");
		let target = d.join("ii-windows");
		write(&target.join("qsw.exe"), "old");
		write(&target.join("stale.dll"), "old");
		write(&target.join("install-manifest.json"), "{}");
		write(&target.join("ii-windows-setup.exe"), "old setup");
		let staging = d.join("staging");
		write(&staging.join("qsw.exe"), "new");
		write(&staging.join("config").join("ii").join("shell.qml"), "new");
		write(&staging.join("ii-windows-setup.exe"), "new setup");
		let keep = ["install-manifest.json", "setup.log", "ii-windows-setup.exe"];

		let mut swap = Swap::run(&staging, &target, &d.join("previous"), &keep).unwrap();
		assert_eq!(std::fs::read_to_string(target.join("qsw.exe")).unwrap(), "new");
		assert!(!target.join("stale.dll").exists());
		assert_eq!(std::fs::read_to_string(target.join("install-manifest.json")).unwrap(), "{}");
		assert_eq!(std::fs::read_to_string(target.join("ii-windows-setup.exe")).unwrap(), "new setup");
		let problems = swap.rollback();
		assert!(problems.is_empty(), "{problems:?}");
		assert_eq!(std::fs::read_to_string(target.join("qsw.exe")).unwrap(), "old");
		assert_eq!(std::fs::read_to_string(target.join("stale.dll")).unwrap(), "old");
		assert_eq!(std::fs::read_to_string(target.join("ii-windows-setup.exe")).unwrap(), "old setup");
		assert!(!target.join("config").exists());
		assert!(staging.join("qsw.exe").exists(), "rolled-back entries go back to staging");

		let swap = Swap::run(&staging, &target, &d.join("previous"), &keep).unwrap();
		swap.commit().unwrap();
		assert!(!d.join("previous").exists());
		assert!(!staging.exists());
		assert_eq!(std::fs::read_to_string(target.join("qsw.exe")).unwrap(), "new");
		assert!(target.join("install-manifest.json").exists());
		remove_any(&d).unwrap();
	}

	#[test]
	fn rollback_keeps_previous_when_a_file_cant_go_back() {
		let d = tmp("rollback-kept");
		let target = d.join("ii-windows");
		let previous = d.join("previous");
		write(&target.join("qsw.exe"), "old");
		write(&target.join("stale").join("old.dll"), "old");
		let staging = d.join("staging");
		write(&staging.join("qsw.exe"), "new");

		let mut swap = Swap::run(&staging, &target, &previous, &[]).unwrap();
		write(&target.join("stale").join("in-the-way.txt"), "occupied");
		let problems = swap.rollback();
		assert!(problems.iter().any(|p| p.contains(&previous.display().to_string())), "{problems:?}");
		assert_eq!(std::fs::read_to_string(previous.join("stale").join("old.dll")).unwrap(), "old");
		assert_eq!(std::fs::read_to_string(target.join("qsw.exe")).unwrap(), "old");
		remove_any(&d).unwrap();
	}

	#[cfg(windows)]
	#[test]
		fn unchanged_fonts_do_not_block_update() {
			use std::os::windows::fs::OpenOptionsExt;
			let d = tmp("swap-unchanged-fonts");
			let target = d.join("app");
			let staging = d.join("staging");
			let previous = d.join("previous");
			write(&target.join("fonts").join("shared.ttf"), "same font");
			write(&staging.join("fonts").join("shared.ttf"), "same font");
			write(&target.join("qsw.exe"), "old");
			write(&staging.join("qsw.exe"), "new");
			let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(target.join("fonts").join("shared.ttf")).unwrap();
			let swap = Swap::run(&staging, &target, &previous, &[]).unwrap();
			assert_eq!(std::fs::read_to_string(target.join("qsw.exe")).unwrap(), "new");
			assert_eq!(std::fs::read_to_string(target.join("fonts").join("shared.ttf")).unwrap(), "same font");
			swap.commit().unwrap();
			drop(held);
			remove_any(&d).unwrap();
		}

		#[cfg(windows)]
		#[test]
		fn changed_fonts_still_require_a_safe_swap() {
			use std::os::windows::fs::OpenOptionsExt;
			let d = tmp("swap-changed-fonts");
			let target = d.join("app");
			let staging = d.join("staging");
			let previous = d.join("previous");
			write(&target.join("fonts").join("shared.ttf"), "old font");
			write(&staging.join("fonts").join("shared.ttf"), "new font");
			write(&target.join("qsw.exe"), "old");
			write(&staging.join("qsw.exe"), "new");
			let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(target.join("fonts").join("shared.ttf")).unwrap();
			assert!(Swap::run(&staging, &target, &previous, &[]).is_err());
			assert_eq!(std::fs::read_to_string(target.join("qsw.exe")).unwrap(), "old");
			assert_eq!(std::fs::read_to_string(target.join("fonts").join("shared.ttf")).unwrap(), "old font");
			drop(held);
			remove_any(&d).unwrap();
		}

		#[cfg(windows)]
		#[test]
	fn locked_file_during_swap_keeps_everything() {
		use std::os::windows::fs::OpenOptionsExt;
		let d = tmp("swap-locked");
		let target = d.join("ii-windows");
		let previous = d.join("previous");
		write(&target.join("a.txt"), "old a");
		write(&target.join("qsw.exe"), "old");
		write(&target.join("z").join("locked.dll"), "old z");
		let staging = d.join("staging");
		write(&staging.join("a.txt"), "new a");
		write(&staging.join("qsw.exe"), "new");
		write(&staging.join("z").join("locked.dll"), "new z");

		let lock =
			std::fs::OpenOptions::new().read(true).share_mode(0).open(target.join("z").join("locked.dll")).unwrap();
		assert!(Swap::run(&staging, &target, &previous, &[]).is_err());
		drop(lock);
		assert_eq!(std::fs::read_to_string(target.join("a.txt")).unwrap(), "old a");
		assert_eq!(std::fs::read_to_string(target.join("qsw.exe")).unwrap(), "old");
		assert_eq!(std::fs::read_to_string(target.join("z").join("locked.dll")).unwrap(), "old z");

		let mut swap = Swap::run(&staging, &target, &previous, &[]).unwrap();
		let lock =
			std::fs::OpenOptions::new().read(true).share_mode(0).open(target.join("z").join("locked.dll")).unwrap();
		let problems = swap.rollback();
		drop(lock);
		assert!(problems.iter().any(|p| p.contains(&previous.display().to_string())), "{problems:?}");
		assert_eq!(std::fs::read_to_string(previous.join("z").join("locked.dll")).unwrap(), "old z");
		remove_any(&d).unwrap();
	}

	fn read(p: &Path) -> String {
		std::fs::read_to_string(p).unwrap()
	}

	#[test]
	fn settings_move_out_and_come_back() {
		let d = tmp("settings-back");
		let settings = d.join("illogical-impulse");
		let backup = settings.join("backups").join("repair-1");
		write(&settings.join("config.json"), "config");
		write(&settings.join("todo.json"), "todo");
		write(&settings.join("notes.txt"), "notes");
		let mut moved = Vec::new();
		move_json_files(&settings, &backup, &mut moved).unwrap();
		assert_eq!(moved.len(), 2);
		assert!(!settings.join("config.json").exists());
		assert_eq!(read(&settings.join("notes.txt")), "notes");
		copy_back(&backup, &settings, &moved).unwrap();
		assert_eq!(read(&settings.join("config.json")), "config");
		assert_eq!(read(&settings.join("todo.json")), "todo");
		remove_any(&d).unwrap();
	}

	#[test]
	fn settings_failure_in_the_middle_puts_back_what_moved() {
		let d = tmp("settings-middle");
		let settings = d.join("illogical-impulse");
		let backup = settings.join("backups").join("repair-1");
		for name in ["a.json", "b.json", "c.json"] {
			write(&settings.join(name), name);
		}
		std::fs::create_dir_all(backup.join("b.json")).unwrap();
		let mut moved = Vec::new();
		let (failed, _) = move_json_files(&settings, &backup, &mut moved).unwrap_err();
		assert_eq!(failed, settings.join("b.json"));
		copy_back(&backup, &settings, &moved).unwrap();
		for name in ["a.json", "b.json", "c.json"] {
			assert_eq!(read(&settings.join(name)), name);
		}
		remove_any(&d).unwrap();
	}

	#[test]
	fn settings_copy_back_reports_a_failure() {
		let d = tmp("settings-stuck");
		let settings = d.join("illogical-impulse");
		let backup = settings.join("backups").join("repair-1");
		write(&settings.join("config.json"), "config");
		let mut moved = Vec::new();
		move_json_files(&settings, &backup, &mut moved).unwrap();
		std::fs::create_dir_all(settings.join("config.json")).unwrap();
		assert!(copy_back(&backup, &settings, &moved).is_err());
		assert_eq!(read(&backup.join("config.json")), "config");
		remove_any(&d).unwrap();
	}

	#[test]
	fn missing_or_empty_only_for_folders_without_files() {
		let d = tmp("missing-or-empty");
		assert!(missing_or_empty(&d.join("nothing")));
		std::fs::create_dir_all(d.join("empty")).unwrap();
		assert!(missing_or_empty(&d.join("empty")));
		write(&d.join("used").join("restore").join("wall.jpg"), "x");
		assert!(!missing_or_empty(&d.join("used")));
		remove_any(&d).unwrap();
	}

	#[test]
	fn mirror_keeps_listed_names() {
		let d = tmp("mirror");
		let src = d.join("src");
		let dst = d.join("dst");
		write(&src.join("a.qml"), "a2");
		write(&src.join("sub").join("b.qml"), "b2");
		write(&dst.join("a.qml"), "a1");
		write(&dst.join("old.qml"), "x");
		write(&dst.join("sub").join("gone.qml"), "x");
		write(&dst.join("config.json"), "user");
		mirror_dir(&src, &dst, &["config.json"]).unwrap();
		assert_eq!(std::fs::read_to_string(dst.join("a.qml")).unwrap(), "a2");
		assert_eq!(std::fs::read_to_string(dst.join("sub").join("b.qml")).unwrap(), "b2");
		assert!(!dst.join("old.qml").exists());
		assert!(!dst.join("sub").join("gone.qml").exists());
		assert!(dst.join("config.json").exists());
		assert_eq!(dir_size(&src), 4);
		remove_any(&d).unwrap();
	}
}
