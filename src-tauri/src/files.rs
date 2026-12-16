use std::fs::{self, DirBuilder, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::Path;

pub fn private_directory(path: &Path) -> io::Result<()> {
    DirBuilder::new().recursive(true).mode(0o700).create(path)?;
    if !path.symlink_metadata()?.is_dir() {
        return Err(io::Error::other("Expected a private profile directory"));
    }
    fs::set_permissions(path, Permissions::from_mode(0o700))
}

pub fn safe_name(suggested: &str) -> &str {
    Path::new(suggested)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.starts_with('.') && !name.contains(char::is_control))
        .unwrap_or("download")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filename_suggestions_cannot_choose_a_directory() {
        assert_eq!(safe_name("../../image.png"), "image.png");
        assert_eq!(safe_name(".profile"), "download");
        assert_eq!(safe_name("/"), "download");
        assert_eq!(safe_name("a\nb"), "download");
    }

    #[test]
    fn profile_reopen_preserves_data_and_restricts_access() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("arena-profile-{}", std::process::id()));
        fs::create_dir(&root)?;
        let profile = root.join("site");
        private_directory(&profile)?;
        let data = profile.join("preference");
        fs::write(&data, "dark")?;
        fs::set_permissions(&profile, Permissions::from_mode(0o755))?;
        private_directory(&profile)?;
        assert_eq!(profile.metadata()?.permissions().mode() & 0o777, 0o700);
        assert_eq!(fs::read_to_string(&data)?, "dark");
        assert!(private_directory(&data).is_err());
        fs::remove_file(data)?;
        fs::remove_dir(profile)?;
        fs::remove_dir(root)
    }
}
