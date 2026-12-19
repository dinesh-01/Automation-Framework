use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use rust_slim::fixture;
use suppaftp::FtpStream;
use suppaftp::types::FileType;

/// Slim fixture `utils.FileUtil`: file, zip and FTP helpers.
#[derive(Default)]
pub struct FileUtil;

#[fixture("utils.FileUtil")]
impl FileUtil {
    /// Paths of the files in `dir_name` whose name ends with `.<extension>`.
    pub fn find_files_with_extension(
        &self,
        dir_name: String,
        extension: String,
    ) -> Result<Vec<String>, String> {
        find_files_with_extension(Path::new(&dir_name), &extension)
    }

    pub fn download_file_from_ftp(
        &self,
        server: String,
        port_number: String,
        user_name: String,
        password: String,
        remote_file: String,
        save_as: String,
    ) -> Result<(), String> {
        tracing::info!(
            "Downloading {remote_file} from FTP {server}:{port_number} as {user_name} to {save_as}"
        );
        let mut ftp = ftp_login(&server, &port_number, &user_name, &password)?;
        let mut out = File::create(&save_as).map_err(|e| e.to_string())?;
        let result = ftp
            .retr(&remote_file, |reader| {
                io::copy(reader, &mut out).map_err(suppaftp::FtpError::ConnectionError)
            })
            .map_err(|e| e.to_string());
        let _ = ftp.quit();
        result.map(|_| tracing::info!("File downloaded successfully."))
    }

    pub fn upload_file_to_ftp(
        &self,
        server: String,
        port_number: String,
        user_name: String,
        password: String,
        file_to_upload: String,
        upload_as: String,
    ) -> Result<(), String> {
        tracing::info!("Uploading {file_to_upload} to FTP {server}:{port_number} as {user_name}");
        let mut ftp = ftp_login(&server, &port_number, &user_name, &password)?;
        let mut file = File::open(&file_to_upload).map_err(|e| e.to_string())?;
        let result = ftp
            .put_file(&upload_as, &mut file)
            .map_err(|e| e.to_string());
        let _ = ftp.quit();
        result.map(|_| tracing::info!("File uploaded successfully."))
    }

    pub fn delete_files(&self, files: Vec<String>) -> Result<(), String> {
        delete_paths(&files)
    }

    /// Replaces every occurrence of `source_string` with `target_string`.
    pub fn replace_file_content(
        &self,
        file_path: String,
        source_string: String,
        target_string: String,
    ) -> Result<(), String> {
        tracing::info!(
            "Replacing file content {source_string} with {target_string} in file {file_path}"
        );
        make_writable(Path::new(&file_path));
        let contents = fs::read_to_string(&file_path).map_err(|e| e.to_string())?;
        fs::write(&file_path, contents.replace(&source_string, &target_string))
            .map_err(|e| e.to_string())
    }

    /// Appends `data` to the end of the file (creating it when missing).
    pub fn append_file_content(&self, file_path: String, data: String) -> Result<(), String> {
        tracing::info!("Appending file content {data} to file {file_path}");
        make_writable(Path::new(&file_path));
        append(Path::new(&file_path), &data)
    }

    /// Appends `data` on a new line unless the file already contains it.
    pub fn append_file_content_on_nl_if_not_exists(
        &self,
        file_path: String,
        data: String,
    ) -> Result<(), String> {
        tracing::info!("Appending file content {data} to file {file_path}");
        make_writable(Path::new(&file_path));
        let contents = fs::read_to_string(&file_path).map_err(|e| e.to_string())?;
        if !contents.contains(&data) {
            append(Path::new(&file_path), &format!("\n{data}"))?;
            tracing::info!("File is updated!");
        }
        Ok(())
    }

    pub fn get_file_content(&self, file_path: String) -> Result<String, String> {
        tracing::info!("getting file content from file {file_path}");
        fs::read_to_string(&file_path).map_err(|e| e.to_string())
    }

    /// Writes `data` plus a line break, encoded with `format` (e.g. UTF-8, ISO-8859-1).
    pub fn create_file_from_content(
        &self,
        file_name: String,
        data: String,
        format: String,
    ) -> Result<(), String> {
        let encoding = encoding_rs::Encoding::for_label(format.trim().as_bytes())
            .ok_or_else(|| format!("Unsupported encoding: {format}"))?;
        let text = format!("{data}{}", line_separator());
        let (bytes, _, unmappable) = encoding.encode(&text);
        if unmappable {
            return Err(format!("Data cannot be encoded as {format}"));
        }
        fs::write(&file_name, bytes).map_err(|e| e.to_string())
    }

    pub fn get_last_modified_file_path(&self, dir_path: String) -> Result<String, String> {
        last_modified_file(Path::new(&dir_path)).map(|path| absolute(&path))
    }

    pub fn get_last_modified_file(&self, dir_path: String) -> Result<String, String> {
        last_modified_file(Path::new(&dir_path)).map(|path| absolute(&path))
    }

    pub fn unzip_file(&self, zip_file: String, extract_to: String) -> Result<(), String> {
        unzip(Path::new(&zip_file), Path::new(&extract_to))
    }

    /// Zips the files under `source_folder` into `output_zip_folder/output_zip_file_name`.
    pub fn zip_file(
        &self,
        source_folder: String,
        output_zip_folder: String,
        output_zip_file_name: String,
    ) -> Result<(), String> {
        let source = Path::new(&source_folder);
        if !source.is_dir() {
            tracing::info!("Provided paths could not be found.");
            return Ok(());
        }
        fs::create_dir_all(&output_zip_folder).map_err(|e| e.to_string())?;
        let target = Path::new(&output_zip_folder).join(&output_zip_file_name);
        zip_directory(source, &target)?;
        tracing::info!("Creating zipfile.");
        Ok(())
    }
}

fn ftp_login(server: &str, port: &str, user: &str, password: &str) -> Result<FtpStream, String> {
    let port: u16 = port
        .trim()
        .parse()
        .map_err(|e| format!("Invalid FTP port {port}: {e}"))?;
    let mut ftp = FtpStream::connect((server, port)).map_err(|e| e.to_string())?;
    ftp.login(user, password).map_err(|e| e.to_string())?;
    ftp.set_mode(suppaftp::Mode::Passive);
    ftp.transfer_type(FileType::Binary)
        .map_err(|e| e.to_string())?;
    Ok(ftp)
}

fn line_separator() -> &'static str {
    if cfg!(windows) { "\r\n" } else { "\n" }
}

fn absolute(path: &Path) -> String {
    std::path::absolute(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .into_owned()
}

fn make_writable(path: &Path) {
    if let Ok(metadata) = fs::metadata(path) {
        let mut permissions = metadata.permissions();
        if permissions.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            permissions.set_readonly(false);
            let _ = fs::set_permissions(path, permissions);
        }
    }
}

fn append(path: &Path, data: &str) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.write_all(data.as_bytes()).map_err(|e| e.to_string())
}

pub(crate) fn find_files_with_extension(
    dir: &Path,
    extension: &str,
) -> Result<Vec<String>, String> {
    let suffix = format!(".{extension}");
    let mut files: Vec<String> = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(&suffix))
        .map(|entry| entry.path().to_string_lossy().into_owned())
        .collect();
    files.sort();
    Ok(files)
}

pub(crate) fn delete_paths(paths: &[String]) -> Result<(), String> {
    for path in paths {
        tracing::info!("Deleting file: {path}");
        let path = Path::new(path);
        let result = if path.is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        };
        result.map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn last_modified_file(dir: &Path) -> Result<PathBuf, String> {
    fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .max_by_key(|(modified, _)| *modified)
        .map(|(_, path)| path)
        .ok_or_else(|| format!("No files in {}", dir.display()))
}

pub(crate) fn unzip(zip_file: &Path, extract_to: &Path) -> Result<(), String> {
    fs::create_dir_all(extract_to).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(File::open(zip_file).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let relative = entry
            .enclosed_name()
            .ok_or_else(|| format!("Unsafe path in zip: {:?}", entry.name()))?;
        let target = extract_to.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut out = File::create(&target).map_err(|e| e.to_string())?;
        io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub(crate) fn zip_directory(source: &Path, target: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    collect_files(source, &mut files).map_err(|e| e.to_string())?;
    files.sort();
    let mut writer = zip::ZipWriter::new(File::create(target).map_err(|e| e.to_string())?);
    let options = zip::write::SimpleFileOptions::default();
    for file in files {
        let name = file
            .strip_prefix(source)
            .map_err(|e| e.to_string())?
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        tracing::info!("File Added : {name}");
        writer
            .start_file(name, options)
            .map_err(|e| e.to_string())?;
        io::copy(
            &mut File::open(&file).map_err(|e| e.to_string())?,
            &mut writer,
        )
        .map_err(|e| e.to_string())?;
    }
    writer.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn collect_files(node: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    if node.is_file() {
        files.push(node.to_path_buf());
    } else if node.is_dir() {
        for entry in fs::read_dir(node)? {
            collect_files(&entry?.path(), files)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(path: &Path) -> String {
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn append_keeps_existing_content() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.txt");
        fs::write(&file, "one").unwrap();
        let util = FileUtil;
        util.append_file_content(s(&file), "two".into()).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "onetwo");
        util.append_file_content_on_nl_if_not_exists(s(&file), "three".into())
            .unwrap();
        util.append_file_content_on_nl_if_not_exists(s(&file), "three".into())
            .unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "onetwo\nthree");
    }

    #[test]
    fn replace_find_and_delete() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("b.log");
        fs::write(&file, "hello world").unwrap();
        fs::write(dir.path().join("c.txt"), "x").unwrap();
        let util = FileUtil;
        util.replace_file_content(s(&file), "world".into(), "rust".into())
            .unwrap();
        assert_eq!(util.get_file_content(s(&file)).unwrap(), "hello rust");
        let logs = util
            .find_files_with_extension(s(dir.path()), "log".into())
            .unwrap();
        assert_eq!(logs, vec![s(&file)]);
        util.delete_files(logs).unwrap();
        assert!(!file.exists());
    }

    #[test]
    fn create_file_with_encoding() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("enc.txt");
        let util = FileUtil;
        util.create_file_from_content(s(&file), "é".into(), "ISO-8859-1".into())
            .unwrap();
        assert_eq!(fs::read(&file).unwrap()[0], 0xE9);
        assert!(
            util.create_file_from_content(s(&file), "x".into(), "nope".into())
                .is_err()
        );
    }

    #[test]
    fn zip_round_trip_and_last_modified() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("src");
        fs::create_dir_all(source.join("nested")).unwrap();
        fs::write(source.join("a.txt"), "A").unwrap();
        fs::write(source.join("nested/b.txt"), "B").unwrap();
        let util = FileUtil;
        util.zip_file(s(&source), s(&dir.path().join("out")), "files.zip".into())
            .unwrap();
        let extracted = dir.path().join("extracted");
        util.unzip_file(s(&dir.path().join("out/files.zip")), s(&extracted))
            .unwrap();
        assert_eq!(
            fs::read_to_string(extracted.join("nested/b.txt")).unwrap(),
            "B"
        );
        let last = util
            .get_last_modified_file_path(s(&dir.path().join("out")))
            .unwrap();
        assert!(last.ends_with("files.zip"));
    }

    #[test]
    fn unzip_rejects_paths_outside_the_target() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = dir.path().join("evil.zip");
        let mut writer = zip::ZipWriter::new(File::create(&zip_path).unwrap());
        writer
            .start_file("../escape.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"x").unwrap();
        writer.finish().unwrap();
        assert!(unzip(&zip_path, &dir.path().join("out")).is_err());
        assert!(!dir.path().join("escape.txt").exists());
    }
}
