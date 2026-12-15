use super::*;
use fruitboard_filesystem_enumeration::{NoProgress, WindowsFilesystemPort};
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Fixture {
    base: PathBuf,
    root: PathBuf,
    outside: PathBuf,
    junctions: Vec<PathBuf>,
}

impl Fixture {
    fn new(label: &str) -> Self {
        let raw = std::env::temp_dir().join(format!(
            "fruitboard-media-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir(&raw).expect("create owned fixture base");
        let canonical = fs::canonicalize(&raw).expect("resolve owned fixture base");
        let text = canonical.to_string_lossy();
        let base = PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text));
        let root = base.join("root");
        let outside = base.join("outside");
        fs::create_dir(&root).expect("create fixture root");
        fs::create_dir(&outside).expect("create outside fixture");
        Self {
            base,
            root,
            outside,
            junctions: Vec::new(),
        }
    }

    fn write(&self, path: &Path, bytes: &[u8]) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create fixture parent");
        }
        fs::write(path, bytes).expect("write disposable fixture");
    }

    fn junction(&mut self, link: &Path, target: &Path) {
        let result = Command::new("cmd.exe")
            .args([
                "/C",
                "mklink",
                "/J",
                &link.to_string_lossy(),
                &target.to_string_lossy(),
            ])
            .output()
            .expect("launch mklink for disposable junction");
        assert!(
            result.status.success(),
            "junction fixture unavailable: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        self.junctions.push(link.to_path_buf());
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for link in &self.junctions {
            if fs::symlink_metadata(link).is_ok() {
                let _ = fs::remove_dir(link);
            }
        }
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn limits(max_candidate_bytes: u64) -> ExportEnumerationLimits {
    ExportEnumerationLimits {
        max_candidate_bytes,
        ..ExportEnumerationLimits::default()
    }
}

#[test]
fn ntfs_fixture_is_metadata_only_flags_hardlinks_and_preserves_bytes() {
    let fixture = Fixture::new("ntfs");
    let single = fixture.root.join("single.FLAC");
    let inside_a = fixture.root.join("inside-a.wav");
    let inside_b = fixture.root.join("inside-b.WAV");
    let outside_origin = fixture.outside.join("outside-origin.mp3");
    let linked_from_outside = fixture.root.join("linked-from-outside.mp3");
    let oversized = fixture.root.join("oversized.wav");
    let unsupported = fixture.root.join("unsupported.ogg");
    let notes = fixture.root.join("notes.txt");
    let project = fixture.root.join("project.flp");
    let outside_secret = fixture.outside.join("secret.wav");
    let single_bytes = b"single synthetic FLAC sentinel";
    let inside_bytes = b"inside hardlink synthetic sentinel";
    let outside_bytes = b"outside origin synthetic sentinel";
    let secret_bytes = b"outside secret must remain untouched";
    fixture.write(&single, single_bytes);
    fixture.write(&inside_a, inside_bytes);
    fs::hard_link(&inside_a, &inside_b).expect("hardlink alias inside root");
    fixture.write(&outside_origin, outside_bytes);
    fs::hard_link(&outside_origin, &linked_from_outside).expect("hardlink from outside root");
    fixture.write(&outside_secret, secret_bytes);
    let large = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(&oversized)
        .expect("create oversized sparse fixture");
    large.set_len(4096).expect("extend oversized fixture");
    drop(large);
    fixture.write(&unsupported, b"unsupported synthetic bytes");
    fixture.write(&notes, b"ignored synthetic notes");
    fixture.write(
        &project,
        format!(
            "FLP synthetic saved string pointing at {}",
            outside_secret.to_string_lossy()
        )
        .as_bytes(),
    );

    let before_single = fs::read(&single).unwrap();
    let before_inside = fs::read(&inside_a).unwrap();
    let before_outside = fs::read(&outside_origin).unwrap();
    let before_secret = fs::read(&outside_secret).unwrap();
    let before_project = fs::read(&project).unwrap();

    let mut port = WindowsFilesystemPort::new();
    let mut progress = NoProgress;
    let result = enumerate_audio_exports(
        &mut port,
        &fixture.root,
        &limits(1024),
        &fruitboard_filesystem_enumeration::NeverCancelled,
        &mut progress,
    );
    assert!(result.is_authoritative(), "outcome {:?}", result.outcome());
    let names: Vec<_> = result
        .candidates()
        .iter()
        .map(|candidate| candidate.display_filename())
        .collect();
    assert!(names.contains(&"single.FLAC"));
    assert!(names.contains(&"inside-a.wav"));
    assert!(names.contains(&"inside-b.WAV"));
    assert!(names.contains(&"linked-from-outside.mp3"));
    assert!(!names.contains(&"oversized.wav"));
    assert!(!names.contains(&"unsupported.ogg"));
    assert!(!names.contains(&"notes.txt"));
    assert!(!names.contains(&"project.flp"));

    let single_candidate = result
        .candidates()
        .iter()
        .find(|candidate| candidate.display_filename() == "single.FLAC")
        .unwrap();
    assert_eq!(single_candidate.format(), AudioExportFormat::Flac);
    assert_eq!(single_candidate.hardlink_count(), Some(1));
    assert_eq!(single_candidate.hardlink_state(), HardlinkState::Exclusive);
    assert!(!single_candidate.content_read_eligible());
    for name in ["inside-a.wav", "inside-b.WAV", "linked-from-outside.mp3"] {
        let candidate = result
            .candidates()
            .iter()
            .find(|candidate| candidate.display_filename() == name)
            .unwrap();
        assert!(
            candidate.hardlink_count().is_some_and(|count| count >= 2),
            "{name} link count"
        );
        assert_eq!(candidate.hardlink_state(), HardlinkState::Ambiguous);
        assert!(
            !candidate
                .hardlink_state()
                .content_reads_allowed_by_hardlink_policy()
        );
        assert!(candidate.identity().volume_serial().parse::<u64>().is_ok());
        assert!(candidate.identity().file_id().parse::<u128>().is_ok());
    }
    let exclusions: Vec<_> = result
        .exclusions()
        .iter()
        .map(|exclusion| (exclusion.label(), exclusion.reason()))
        .collect();
    assert!(exclusions.contains(&("oversized.wav", ExportExclusionReason::Oversized)));
    assert!(exclusions.contains(&("unsupported.ogg", ExportExclusionReason::UnsupportedFormat)));

    assert_eq!(fs::read(&single).unwrap(), before_single);
    assert_eq!(fs::read(&inside_a).unwrap(), before_inside);
    assert_eq!(fs::read(&outside_origin).unwrap(), before_outside);
    assert_eq!(fs::read(&outside_secret).unwrap(), before_secret);
    assert_eq!(fs::read(&project).unwrap(), before_project);
}

#[test]
fn ntfs_fixture_junctions_are_never_followed_or_hydrated() {
    let mut fixture = Fixture::new("junction");
    let outside_target = fixture.outside.join("joined-target");
    fs::create_dir(&outside_target).unwrap();
    let outside_audio = outside_target.join("secret.wav");
    fixture.write(&outside_audio, b"outside junction target sentinel");
    let before = fs::read(&outside_audio).unwrap();
    let local = fixture.root.join("local.wav");
    fixture.write(&local, b"local sentinel");
    let jump = fixture.root.join("jump");
    fixture.junction(&jump, &outside_target);

    let mut port = WindowsFilesystemPort::new();
    let mut progress = NoProgress;
    let result = enumerate_audio_exports(
        &mut port,
        &fixture.root,
        &limits(1024),
        &fruitboard_filesystem_enumeration::NeverCancelled,
        &mut progress,
    );
    assert_eq!(result.outcome(), ExportEnumerationOutcome::Partial);
    assert!(!result.is_authoritative());
    assert!(result.candidates().is_empty());
    assert_eq!(fs::read(&outside_audio).unwrap(), before);
    assert_eq!(fs::read(&local).unwrap(), b"local sentinel");
}

#[test]
fn ntfs_fixture_root_junction_is_rejected_before_traversal() {
    let mut fixture = Fixture::new("root-junction");
    let target = fixture.outside.join("root-target");
    fs::create_dir(&target).unwrap();
    let secret = target.join("secret.wav");
    fixture.write(&secret, b"outside root target sentinel");
    let before = fs::read(&secret).unwrap();
    let linked_root = fixture.base.join("linked-root");
    fixture.junction(&linked_root, &target);

    let mut port = WindowsFilesystemPort::new();
    let mut progress = NoProgress;
    let result = enumerate_audio_exports(
        &mut port,
        &linked_root,
        &limits(1024),
        &fruitboard_filesystem_enumeration::NeverCancelled,
        &mut progress,
    );
    assert_eq!(result.outcome(), ExportEnumerationOutcome::RootUnavailable);
    assert!(result.candidates().is_empty());
    assert_eq!(fs::read(&secret).unwrap(), before);
}
