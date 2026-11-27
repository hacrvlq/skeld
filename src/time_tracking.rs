use std::{
    fs,
    io::{Read as _, Seek as _, Write as _},
    path::PathBuf,
    time::{Duration, Instant},
};

pub struct OpenProjectGuard {
    name: String,
    start: Instant,
}

impl OpenProjectGuard {
    pub fn start(project_name: &str) -> Self {
        OpenProjectGuard {
            name: project_name.to_owned(),
            start: Instant::now(),
        }
    }
}
impl Drop for OpenProjectGuard {
    fn drop(&mut self) {
        let _ = add_time_to_project(&self.name, self.start.elapsed());
    }
}

pub fn get_time_of_project(project_name: &str) -> Option<Duration> {
    let tracking_filepath = get_project_tracking_filepath(project_name).ok()?;
    let tracking_file_contents = fs::read_to_string(tracking_filepath).ok()?;
    let tracked_time_sec = tracking_file_contents.trim().parse::<u64>().ok()?;
    Some(Duration::from_secs(tracked_time_sec))
}

fn add_time_to_project(project_name: &str, dur: Duration) -> Option<()> {
    let tracking_filepath = get_project_tracking_filepath(project_name).ok()?;
    fs::create_dir_all(tracking_filepath.parent()?).ok()?;
    let mut tracking_file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(tracking_filepath)
        .ok()?;

    let _ = tracking_file.lock();

    let mut tracking_file_contents = String::new();
    let _ = tracking_file.read_to_string(&mut tracking_file_contents);
    let mut tracked_time_sec = tracking_file_contents
        .trim()
        .parse::<u64>()
        .unwrap_or_default();
    tracked_time_sec += dur.as_secs();

    let _ = tracking_file.set_len(0);
    let _ = tracking_file.rewind();
    let _ = writeln!(tracking_file, "{tracked_time_sec}");

    let _ = tracking_file.unlock();

    Some(())
}

fn get_project_tracking_filepath(project_name: &str) -> Result<PathBuf, crate::dirs::Error> {
    let escaped_project_name = match project_name {
        "" => "\\e".to_string(),
        "." => "\\.".to_string(),
        ".." => "\\:".to_string(),
        name => name
            .replace('\\', "\\\\")
            .replace('/', "\\l")
            .replace('\0', "\\0"),
    };

    Ok(crate::dirs::get_skeld_state_dir()?
        .join("tracking")
        .join(format!("{escaped_project_name}.time")))
}
