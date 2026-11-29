use std::path::{Path, PathBuf};

#[derive(Debug, Clone, serde::Serialize)]
pub struct Paths {
	pub local: PathBuf,
	pub roaming: PathBuf,
	pub temp: PathBuf,
	pub start_menu: PathBuf,
	pub root: PathBuf,
	pub install_dir: PathBuf,
	pub shell: PathBuf,
	pub rices: PathBuf,
	pub colors: PathBuf,
	pub user_fonts: PathBuf,
	pub wt_fragment: PathBuf,
	pub legacy_install: PathBuf,
	pub legacy_quickshell: PathBuf,
	pub legacy_settings: PathBuf,
}

impl Paths {
	pub fn from_roots(local: &Path, roaming: &Path, temp: &Path, start_menu: &Path) -> Paths {
		let root = local.join("Riceport");
		Paths {
			local: local.into(),
			roaming: roaming.into(),
			temp: temp.into(),
			start_menu: start_menu.into(),
			install_dir: root.join("app"),
			shell: root.join("shell"),
			rices: root.join("rices"),
			colors: root.join("state").join("user").join("generated").join("colors.json"),
			user_fonts: local.join("Microsoft").join("Windows").join("Fonts"),
			wt_fragment: local.join("Microsoft").join("Windows Terminal").join("Fragments").join("illogical-impulse"),
			legacy_install: local.join("ii-windows"),
			legacy_quickshell: local.join("quickshell"),
			legacy_settings: local.join("illogical-impulse"),
			root,
		}
	}

	pub fn manifest(&self) -> PathBuf {
		self.install_dir.join(crate::MANIFEST)
	}
	pub fn log(&self) -> PathBuf {
		self.install_dir.join(crate::LOG)
	}
	pub fn setup_exe(&self) -> PathBuf {
		self.install_dir.join(crate::SETUP_EXE)
	}
	pub fn restore_dir(&self) -> PathBuf {
		self.install_dir.join("restore")
	}
	pub fn backup_dir(&self) -> PathBuf {
		self.install_dir.join("backup")
	}
	pub fn staging(&self) -> PathBuf {
		self.root.join("app.staging")
	}
	pub fn previous(&self) -> PathBuf {
		self.root.join("app.previous")
	}
	pub fn shell_new(&self) -> PathBuf {
		self.root.join("shell.new")
	}
	pub fn shell_old(&self) -> PathBuf {
		self.root.join("shell.old")
	}
	pub fn qs_exe(&self) -> PathBuf {
		self.install_dir.join("qs.exe")
	}
	pub fn qsw_exe(&self) -> PathBuf {
		self.install_dir.join("qsw.exe")
	}
	pub fn settings_qml(&self) -> PathBuf {
		self.shell.join("settings.qml")
	}
	pub fn default_colors(&self) -> PathBuf {
		self.shell.join("defaults").join("windows").join("colors.json")
	}
	pub fn global_config(&self) -> PathBuf {
		self.root.join(crate::style::GLOBAL_FILE)
	}
	pub fn user_dir(&self) -> PathBuf {
		self.root.join("user")
	}
	pub fn state_dir(&self) -> PathBuf {
		self.root.join("state")
	}
	pub fn logs_dir(&self) -> PathBuf {
		self.root.join("logs")
	}
	pub fn qmlcache(&self) -> PathBuf {
		self.generic_cache().join("qmlcache")
	}
	pub fn program_dirs(&self) -> Vec<PathBuf> {
		vec![
			self.shell.clone(),
			self.generic_cache(),
			self.logs_dir(),
			self.shell_new(),
			self.shell_old(),
			self.root.join("symbols"),
		]
	}
	pub fn user_data(&self) -> Vec<PathBuf> {
		vec![self.rices.clone(), self.global_config(), self.user_dir(), self.state_dir()]
	}
	pub fn defender_folders(&self) -> Vec<PathBuf> {
		vec![self.root.clone()]
	}
	pub fn user_state(&self) -> PathBuf {
		self.state_dir().join("user")
	}
	pub fn generic_cache(&self) -> PathBuf {
		self.root.join("cache")
	}
	pub fn ii_temp(&self) -> PathBuf {
		self.generic_cache().join("temp")
	}
}
