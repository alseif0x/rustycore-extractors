// SPDX-License-Identifier: GPL-3.0-or-later
// Authored 2026-10-11: original synthetic private repository adversarial tests.
use super::*;
use std::sync::atomic::{AtomicU64, Ordering};
static NEXT: AtomicU64 = AtomicU64::new(0);
pub(crate) struct Paths {
    pub(crate) base: PathBuf,
    pub(crate) source: PathBuf,
    pub(crate) parent: PathBuf,
    pub(crate) path: PathBuf,
}
impl Paths {
    pub(crate) fn new() -> Self {
        let base = std::env::temp_dir().join(format!(
            "rce-spool-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        DirBuilder::new().mode(0o700).create(&base).unwrap();
        let source = base.join("source");
        let parent = base.join("private");
        for p in [&source, &parent] {
            DirBuilder::new().mode(0o700).create(p).unwrap();
        }
        let path = parent.join("namespace");
        Self {
            base,
            source,
            parent,
            path,
        }
    }
    pub(crate) fn create(&self, limits: Limits) -> Spool {
        Spool::create(
            &self.path,
            ProtectedInputs::capture(&self.source, &[]).unwrap(),
            limits,
        )
        .unwrap()
    }
    fn create_with_resources(
        &self,
        limits: Limits,
        resources: super::super::resources::Profile,
    ) -> Spool {
        Spool::create_with_policy(
            &self.path,
            ProtectedInputs::capture(&self.source, &[]).unwrap(),
            limits,
            Profile::SameMountV1,
            resources,
        )
        .unwrap()
    }
}
impl Drop for Paths {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.base).unwrap();
    }
}
fn write(spool: &mut Spool, bytes: &[u8]) -> Record {
    spool.write(bytes.len(), |out| out.bytes(bytes)).unwrap()
}
/// Create sealed on-disk records with their real captured identities, without the
/// per-write rescan of every earlier record. The next `write` still verifies all.
fn seed_empty_records(spool: &mut Spool, count: usize) {
    let digest = Sha256::new().finish();
    for _ in 0..count {
        let ordinal = spool.entries.len();
        let path = spool.path(ordinal);
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .unwrap();
        file.set_permissions(Permissions::from_mode(0o400)).unwrap();
        let identity = Identity::of(&file.metadata().unwrap());
        spool.entries.push(Entry {
            identity,
            mount: mount_id(&file).unwrap(),
            digest,
            bytes: 0,
        });
    }
}
#[test]
fn roundtrip_ordinal_private_files_and_no_drop_cleanup() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    let b = write(&mut s, b"second");
    assert_eq!(s.with_record(a, 3, |b| Ok(b.to_vec())).unwrap(), b"abc");
    assert_eq!(s.with_record(b, 6, |b| Ok(b.to_vec())).unwrap(), b"second");
    assert_eq!(fs::metadata(&p.path).unwrap().mode() & 0o777, 0o700);
    assert_eq!(
        fs::metadata(p.path.join("00000000.payload"))
            .unwrap()
            .mode()
            & 0o777,
        0o400
    );
    assert_eq!(s.stats().unwrap().disk_bytes, 9);
    assert_eq!(s.stats().unwrap().reload_bytes, 9);
    drop(s);
    assert_eq!(fs::read(p.path.join("00000000.payload")).unwrap(), b"abc");
}
#[test]
fn disk_quota_is_terminal_preserves_successful_files() {
    let p = Paths::new();
    let mut s = p.create(Limits {
        max_disk_bytes: 3,
        ..Limits::default()
    });
    let a = write(&mut s, b"abc");
    assert_eq!(s.write(1, |out| out.bytes(b"x")).err(), Some(Error::Limit));
    assert_eq!(s.with_record(a, 3, |_| Ok(())).err(), Some(Error::Limit));
    assert_eq!(fs::read(p.path.join("00000000.payload")).unwrap(), b"abc");
}
#[test]
fn failed_write_keeps_created_partial_and_no_quota_refund() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    assert_eq!(
        s.write(8, |out| {
            out.bytes(b"x")?;
            Err(Error::Callback)
        })
        .err(),
        Some(Error::Callback)
    );
    assert_eq!(fs::read(p.path.join("00000000.payload")).unwrap(), b"x");
    assert_eq!(s.stats().unwrap().disk_bytes, 8);
    assert_eq!(s.verify_unchanged(), Err(Error::Callback));
}
#[test]
fn model_heavy_spool_accepts_only_the_profiled_model_record_capacity() {
    let p = Paths::new();
    let profile = super::super::resources::Profile::ModelHeavyV1;
    let mut limits = profile.spool_limits();
    assert_eq!(limits.max_records, 65_536);
    limits.max_records = 65_537;
    assert_eq!(
        Spool::create_with_policy(
            &p.path,
            ProtectedInputs::capture(&p.source, &[]).unwrap(),
            limits,
            Profile::SameMountV1,
            profile,
        )
        .err(),
        Some(Error::InvalidLimits)
    );
    assert!(!p.path.exists());

    let mut spool = p.create_with_resources(profile.spool_limits(), profile);
    // The older profiles stop at 4,096 records: cross that boundary through the
    // real API, which verifies every earlier record before and after writing.
    seed_empty_records(&mut spool, 4095);
    let last_default = write(&mut spool, b"");
    let first_heavy = write(&mut spool, b"x");
    assert_eq!((last_default.0, first_heavy.0), (4095, 4096));
    assert_eq!(spool.stats().unwrap().records, 4097);
    assert_eq!(
        spool
            .with_record(first_heavy, 1, |b| Ok(b.to_vec()))
            .unwrap(),
        b"x"
    );
    // The seeded records are really guarded: changing one is detected.
    fs::set_permissions(spool.path(0), Permissions::from_mode(0o600)).unwrap();
    assert_eq!(spool.verify_unchanged(), Err(Error::Changed));
    assert_eq!(
        Limits {
            max_records: 4097,
            ..Limits::default()
        }
        .validate_resources(super::super::resources::Profile::ReadHeavyV1),
        Err(Error::InvalidLimits)
    );
}

#[test]
fn short_writer_is_terminal_format_failure() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    assert_eq!(s.write(2, |out| out.bytes(b"x")).err(), Some(Error::Format));
    assert_eq!(fs::read(p.path.join("00000000.payload")).unwrap(), b"x");
}
#[test]
fn too_long_writer_never_writes_beyond_declared_size() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    assert_eq!(
        s.write(1, |out| out.bytes(b"xx")).err(),
        Some(Error::Format)
    );
    assert_eq!(
        fs::metadata(p.path.join("00000000.payload")).unwrap().len(),
        0
    );
}
#[test]
fn exact_read_budget_and_cumulative_reload_charge() {
    let p = Paths::new();
    let mut s = p.create(Limits {
        max_reload_bytes: 6,
        ..Limits::default()
    });
    let a = write(&mut s, b"abc");
    s.with_record(a, 3, |_| Ok(())).unwrap();
    s.with_record(a, 3, |_| Ok(())).unwrap();
    assert_eq!(s.with_record(a, 3, |_| Ok(())).err(), Some(Error::Limit));
    assert_eq!(s.stats().unwrap().reload_bytes, 6);
}
#[test]
fn reload_budget_failure_before_allocation_is_sticky() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    assert_eq!(s.with_record(a, 2, |_| Ok(())).err(), Some(Error::Limit));
    assert_eq!(s.stats().unwrap().reloads, 0);
    assert_eq!(s.with_record(a, 3, |_| Ok(())).err(), Some(Error::Limit));
}
#[test]
fn parser_failure_still_checks_held_named_identity() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    let f = p.path.join("00000000.payload");
    assert_eq!(
        s.with_record(a, 3, |_| {
            fs::rename(&f, f.with_extension("old")).unwrap();
            fs::write(&f, b"abc").unwrap();
            Err::<(), _>(Error::Callback)
        })
        .err(),
        Some(Error::Changed)
    );
    assert_eq!(s.verify_unchanged(), Err(Error::Changed));
}
#[test]
fn metadata_and_hash_mutation_are_rejected() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    let f = p.path.join("00000000.payload");
    fs::set_permissions(&f, Permissions::from_mode(0o600)).unwrap();
    fs::write(&f, b"abd").unwrap();
    assert_eq!(s.with_record(a, 3, |_| Ok(())).err(), Some(Error::Changed));
}
#[test]
fn digest_check_is_independent_of_metadata_check() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    s.entries[a.0].digest = [0; 32];
    assert_eq!(s.with_record(a, 3, |_| Ok(())).err(), Some(Error::Changed));
}
#[test]
fn hardlink_alias_of_record_rejected() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    fs::hard_link(p.path.join("00000000.payload"), p.parent.join("alias")).unwrap();
    assert_eq!(s.with_record(a, 3, |_| Ok(())).err(), Some(Error::Changed));
}
#[test]
fn symlink_record_replacement_rejected() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    let f = p.path.join("00000000.payload");
    fs::rename(&f, p.parent.join("held")).unwrap();
    std::os::unix::fs::symlink(p.parent.join("held"), &f).unwrap();
    assert_eq!(s.with_record(a, 3, |_| Ok(())).err(), Some(Error::Changed));
}
#[test]
fn namespace_replacement_and_ancestor_rename_rejected() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    write(&mut s, b"abc");
    fs::rename(&p.path, p.parent.join("old")).unwrap();
    DirBuilder::new().mode(0o700).create(&p.path).unwrap();
    assert_eq!(s.verify_unchanged(), Err(Error::Changed));
}
#[test]
fn namespace_mode_change_stays_terminal_after_restore() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    fs::set_permissions(&p.path, Permissions::from_mode(0o755)).unwrap();
    assert_eq!(s.verify_unchanged(), Err(Error::Changed));
    fs::set_permissions(&p.path, Permissions::from_mode(0o700)).unwrap();
    assert_eq!(s.verify_unchanged(), Err(Error::Changed));
}
#[test]
fn protected_key_mutation_checked_after_callback_error() {
    let p = Paths::new();
    let key = p.source.join("provided.keys");
    fs::write(&key, b"synthetic-not-a-key").unwrap();
    let mut s = Spool::create(
        &p.path,
        ProtectedInputs::capture(&p.source, &[&key]).unwrap(),
        Limits::default(),
    )
    .unwrap();
    let a = write(&mut s, b"abc");
    assert_eq!(
        s.with_record(a, 3, |_| {
            fs::write(&key, b"changed").unwrap();
            Err::<(), _>(Error::Callback)
        })
        .err(),
        Some(Error::Changed)
    );
}
#[test]
fn protected_source_containment_and_existing_output_rejected() {
    let p = Paths::new();
    let inside = p.source.join("new");
    assert_eq!(
        Spool::create(
            &inside,
            ProtectedInputs::capture(&p.source, &[]).unwrap(),
            Limits::default()
        )
        .err(),
        Some(Error::Alias)
    );
    let s = p.create(Limits::default());
    assert_eq!(
        Spool::create(
            &p.path,
            ProtectedInputs::capture(&p.source, &[]).unwrap(),
            Limits::default()
        )
        .err(),
        Some(Error::Exists)
    );
    drop(s);
}
#[test]
fn symlink_ancestor_and_nonprivate_parent_rejected() {
    let p = Paths::new();
    let alias = p.base.join("alias");
    std::os::unix::fs::symlink(&p.parent, &alias).unwrap();
    assert_eq!(
        Spool::create(
            &alias.join("new"),
            ProtectedInputs::capture(&p.source, &[]).unwrap(),
            Limits::default()
        )
        .err(),
        Some(Error::Path)
    );
    fs::set_permissions(&p.parent, Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        Spool::create(
            &p.path,
            ProtectedInputs::capture(&p.source, &[]).unwrap(),
            Limits::default()
        )
        .err(),
        Some(Error::Privacy)
    );
}
#[test]
fn limits_are_downward_and_descriptors_charged() {
    let p = Paths::new();
    assert_eq!(
        Spool::create(
            &p.path,
            ProtectedInputs::capture(&p.source, &[]).unwrap(),
            Limits {
                max_records: 4097,
                ..Limits::default()
            }
        )
        .err(),
        Some(Error::InvalidLimits)
    );
    assert_eq!(
        Spool::create(
            &p.path,
            ProtectedInputs::capture(&p.source, &[]).unwrap(),
            Limits {
                max_descriptor_bytes: 0,
                ..Limits::default()
            }
        )
        .err(),
        Some(Error::Limit)
    );
    assert!(!p.path.exists());
}

#[test]
fn lexical_dot_and_parent_paths_reject_before_creation() {
    let p = Paths::new();
    for path in [
        p.parent.join(".").join("bad"),
        p.parent.join("..").join("bad"),
    ] {
        assert_eq!(
            Spool::create(
                &path,
                ProtectedInputs::capture(&p.source, &[]).unwrap(),
                Limits::default()
            )
            .err(),
            Some(Error::Path)
        );
    }
    assert_eq!(fs::read_dir(&p.parent).unwrap().count(), 0);
}
#[test]
fn preexisting_ordinal_key_alias_is_never_overwritten() {
    let p = Paths::new();
    let key = p.parent.join("key");
    fs::write(&key, b"synthetic-not-key-data").unwrap();
    let mut s = Spool::create(
        &p.path,
        ProtectedInputs::capture(&p.source, &[&key]).unwrap(),
        Limits::default(),
    )
    .unwrap();
    // A new namespace beside a key is safe; it cannot overwrite the key or use
    // an existing key alias as its new ordinal record.
    fs::hard_link(&key, p.path.join("00000000.payload")).unwrap();
    assert_eq!(s.write(3, |w| w.bytes(b"abc")).err(), Some(Error::Changed));
    assert_eq!(fs::read(&key).unwrap(), b"synthetic-not-key-data");
}

#[test]
fn entry_reallocation_requires_old_plus_full_new_capacity() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    write(&mut s, b"a");
    let old = s.entries.capacity();
    assert_eq!(old, 1);
    // Net growth would fit one Entry, but full new allocation needs two.
    assert_eq!(s.prepare_records(2, size_of::<Entry>()), Err(Error::Limit));
    assert_eq!(s.entries.capacity(), old);
    s.prepare_records(2, 2 * size_of::<Entry>()).unwrap();
    assert_eq!(s.entries.capacity(), 2);
}
#[test]
fn allocation_failure_after_open_rechecks_named_and_held_file() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    let path = p.path.join("00000000.payload");
    assert_eq!(
        s.with_record_alloc(
            a,
            3,
            |_| {
                fs::rename(&path, p.parent.join("old")).unwrap();
                fs::write(&path, b"abc").unwrap();
                Err(Error::Allocation)
            },
            |_| Ok(())
        )
        .err(),
        Some(Error::Changed)
    );
    assert_eq!(s.stats().unwrap().reload_bytes, 3);
    assert_eq!(s.verify_unchanged(), Err(Error::Changed));
}
#[test]
fn actual_capacity_refusal_after_open_still_rechecks_file() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    let path = p.path.join("00000000.payload");
    assert_eq!(
        s.with_record_alloc(
            a,
            3,
            |_| {
                fs::rename(&path, p.parent.join("old")).unwrap();
                fs::write(&path, b"abc").unwrap();
                Ok(Vec::with_capacity(4))
            },
            |_| Ok(())
        )
        .err(),
        Some(Error::Changed)
    );
    assert_eq!(s.stats().unwrap().reload_bytes, 3);
}
#[test]
fn ordinary_allocation_failure_is_sticky_without_reading_payload() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    assert_eq!(
        s.with_record_alloc(a, 3, |_| Err(Error::Allocation), |_| Ok(()))
            .err(),
        Some(Error::Allocation)
    );
    assert_eq!(s.verify_unchanged(), Err(Error::Allocation));
    assert_eq!(s.stats().unwrap().peak_reload_bytes, 0);
}
#[test]
fn failed_writer_checks_created_object_not_nonexistent_entry() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let path = p.path.join("00000000.payload");
    assert_eq!(
        s.write(3, |out| {
            out.bytes(b"x")?;
            fs::rename(&path, p.parent.join("old")).unwrap();
            fs::write(&path, b"abc").unwrap();
            Err(Error::Callback)
        })
        .err(),
        Some(Error::Changed)
    );
    assert_eq!(fs::read(p.parent.join("old")).unwrap(), b"x");
    assert_eq!(fs::read(&path).unwrap(), b"abc");
    assert_eq!(s.entries.len(), 0);
}
#[test]
fn completed_writer_checks_actual_disk_sha_and_eof_before_descriptor_commit() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let path = p.path.join("00000000.payload");
    assert_eq!(
        s.write(3, |out| {
            out.bytes(b"abc")?;
            fs::write(&path, b"abd").unwrap();
            Ok(())
        })
        .err(),
        Some(Error::Changed)
    );
    assert_eq!(s.entries.len(), 0);
    assert_eq!(fs::read(&path).unwrap(), b"abd");
}
#[test]
fn sticky_allocation_failure_does_not_skip_later_namespace_guards() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    s.with_record_alloc(a, 3, |_| Err(Error::Allocation), |_| Ok(()))
        .unwrap_err();
    fs::set_permissions(&p.path, Permissions::from_mode(0o755)).unwrap();
    assert_eq!(s.verify_unchanged(), Err(Error::Changed));
    fs::set_permissions(&p.path, Permissions::from_mode(0o700)).unwrap();
    assert_eq!(s.verify_unchanged(), Err(Error::Changed));
}

#[test]
fn mount_parser_accepts_only_complete_bounded_decimal_record() {
    assert_eq!(
        parse_mount(b"pos:\t0\nflags:\t0100000\nmnt_id:\t1234\nino:\t42\n"),
        Ok(1234)
    );
    assert_eq!(parse_mount(b"mnt_id: 18446744073709551615\n"), Ok(u64::MAX));
    for data in [
        &b""[..],
        &b"pos: 0\n"[..],
        &b"mnt_id: 1"[..],
        &b"mnt_id: 1\nmnt_id: 1\n"[..],
        &b"mnt_id: \n"[..],
        &b"mnt_id: 0\n"[..],
        &b"mnt_id: -1\n"[..],
        &b"mnt_id: 1x\n"[..],
        &b"mnt_id: 1 \n"[..],
        &b"mnt_id: 18446744073709551616\n"[..],
        &b"mnt_id: 1\nbroken\n"[..],
        &b"mnt_id: 1\n\xff: 2\n"[..],
    ] {
        assert_eq!(parse_mount(data), Err(Error::Mount));
    }
    let mut long = Vec::from(&b"mnt_id: 1\nother:"[..]);
    long.resize(MAX_FDINFO, b'0');
    long.push(b'\n');
    assert_eq!(parse_mount(&long), Err(Error::Mount));
}
#[test]
fn mount_fastpath_only_falls_back_for_explicit_unavailability() {
    use forever_platform::linux::mount::Error as MountError;
    for result in [
        Err(MountError::Unsupported),
        Err(MountError::Unavailable),
        Err(MountError::MissingMask),
    ] {
        let mut invoked = false;
        assert_eq!(
            mount_id_or_else(result, || {
                invoked = true;
                Ok(11)
            }),
            Ok(11)
        );
        assert!(invoked);
    }
    for result in [Ok(11), Err(MountError::Query), Err(MountError::Invalid)] {
        let expected = result.map_err(|_| Error::Mount);
        assert_eq!(
            mount_id_or_else(result, || panic!("unexpected mount fallback")),
            expected
        );
    }
    assert_eq!(
        mount_id_or_else(Err(MountError::Unavailable), || Err(Error::Mount)),
        Err(Error::Mount)
    );
}
#[test]
fn mount_query_matches_original_bounded_reader_on_owned_file_and_directory() {
    let p = Paths::new();
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(p.parent.join("authored-mount"))
        .unwrap();
    let directory = File::open(&p.parent).unwrap();
    for held in [&file, &directory] {
        assert_eq!(mount_id(held), proc_mount_id(held));
        assert!(mount_id(held).unwrap() > 0);
    }
}
#[test]
fn mount_mismatch_rejects_before_namespace_creation() {
    let p = Paths::new();
    let mut protected = ProtectedInputs::capture(&p.source, &[]).unwrap();
    let node = protected.chains[0].nodes.last_mut().unwrap();
    node.mount = node.mount.checked_add(1).unwrap();
    assert_eq!(
        Spool::create(&p.path, protected, Limits::default()).err(),
        Some(Error::Changed)
    );
    assert!(!p.path.exists());
    assert_eq!(same_mount(10, 11), Err(Error::Mount));
    assert_eq!(same_mount(10, 10), Ok(()));
}
#[test]
fn retained_mount_mismatch_rejects_before_first_record_write() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let node = s.root.nodes.last_mut().unwrap();
    node.mount = node.mount.checked_add(1).unwrap();
    let mut invoked = false;
    assert_eq!(
        s.write(3, |out| {
            invoked = true;
            out.bytes(b"abc")
        })
        .err(),
        Some(Error::Changed)
    );
    assert!(!invoked);
    assert_eq!(fs::read_dir(&p.path).unwrap().count(), 0);
    assert_eq!(s.stats().unwrap().disk_bytes, 0);
}
#[test]
fn record_mount_mismatch_rejects_before_reload_callback() {
    let p = Paths::new();
    let mut s = p.create(Limits::default());
    let a = write(&mut s, b"abc");
    s.entries[a.0].mount = s.entries[a.0].mount.checked_add(1).unwrap();
    let mut invoked = false;
    assert_eq!(
        s.with_record(a, 3, |_| {
            invoked = true;
            Ok(())
        })
        .err(),
        Some(Error::Changed)
    );
    assert!(!invoked);
    assert_eq!(s.stats().unwrap().reload_bytes, 0);
}

fn v2(p: &Paths, limits: Limits) -> Spool {
    Spool::create_with_profile(
        &p.path,
        ProtectedInputs::capture(&p.source, &[]).unwrap(),
        limits,
        Profile::CapturedVolumesV2,
    )
    .unwrap()
}
#[test]
fn explicit_volume_profiles_preserve_default_and_nonzero_mount_admission() {
    assert_eq!(Profile::default(), Profile::SameMountV1);
    assert_eq!(
        Profile::SameMountV1.id(),
        "linux-private-collision-spool-same-mount-v1"
    );
    assert_eq!(
        Profile::CapturedVolumesV2.id(),
        "linux-private-collision-spool-captured-volumes-v2"
    );
    for profile in [Profile::SameMountV1, Profile::CapturedVolumesV2] {
        assert_eq!(profile.admit_mounts(0, 1), Err(Error::Mount));
        assert_eq!(profile.admit_mounts(1, 0), Err(Error::Mount));
        assert_eq!(profile.admit_mounts(7, 7), Ok(()));
    }
    assert_eq!(Profile::SameMountV1.admit_mounts(7, 8), Err(Error::Mount));
    assert_eq!(Profile::CapturedVolumesV2.admit_mounts(7, 8), Ok(()));
    let p = Paths::new();
    assert_eq!(p.create(Limits::default()).profile(), Profile::SameMountV1);
}
#[test]
fn captured_volumes_same_mount_keeps_private_complete_bytes_and_limits() {
    let p = Paths::new();
    let limits = Limits::default();
    let mut s = v2(&p, limits);
    assert_eq!(s.profile(), Profile::CapturedVolumesV2);
    assert_eq!(s.limits(), limits);
    let r = write(&mut s, b"complete-synthetic-body");
    assert_eq!(
        s.with_record(r, 23, |b| Ok(b.to_vec())).unwrap(),
        b"complete-synthetic-body"
    );
    assert_eq!(s.entries[r.0].mount, s.root.leaf().mount);
    assert_eq!(s.root.leaf().mount, s.protected.chains[0].leaf().mount);
    assert_eq!(
        fs::metadata(p.path.join("00000000.payload"))
            .unwrap()
            .mode()
            & 0o7777,
        0o400
    );
    s.verify_unchanged().unwrap();
    drop(s);
    assert!(p.path.join("00000000.payload").exists());
}
#[test]
fn captured_volumes_never_raise_any_v1_resource_ceiling() {
    for axis in 0..6 {
        let p = Paths::new();
        let mut limits = Limits::default();
        match axis {
            0 => limits.max_records += 1,
            1 => limits.max_disk_bytes += 1,
            2 => limits.max_active_bytes += 1,
            3 => limits.max_descriptor_bytes += 1,
            4 => limits.max_reloads += 1,
            _ => limits.max_reload_bytes += 1,
        }
        assert_eq!(
            Spool::create_with_profile(
                &p.path,
                ProtectedInputs::capture(&p.source, &[]).unwrap(),
                limits,
                Profile::CapturedVolumesV2
            )
            .err(),
            Some(Error::InvalidLimits)
        );
        assert!(!p.path.exists());
    }
}
#[test]
fn captured_volumes_reject_containment_alias_symlink_privacy_and_reuse() {
    for axis in 0..5 {
        let p = Paths::new();
        let (path, error) = match axis {
            0 => (p.source.join("inside"), Error::Alias),
            1 => {
                let alias = p.base.join("alias");
                std::os::unix::fs::symlink(&p.parent, &alias).unwrap();
                (alias.join("new"), Error::Path)
            }
            2 => {
                fs::set_permissions(&p.parent, Permissions::from_mode(0o755)).unwrap();
                (p.path.clone(), Error::Privacy)
            }
            3 => {
                let old = v2(&p, Limits::default());
                drop(old);
                (p.path.clone(), Error::Exists)
            }
            _ => (p.parent.join("..").join("bad"), Error::Path),
        };
        assert_eq!(
            Spool::create_with_profile(
                &path,
                ProtectedInputs::capture(&p.source, &[]).unwrap(),
                Limits::default(),
                Profile::CapturedVolumesV2
            )
            .err(),
            Some(error)
        );
    }
}
#[test]
fn captured_volumes_recheck_each_input_after_capture_before_creation() {
    for axis in 0..3 {
        let p = Paths::new();
        let key = p.base.join("synthetic-protected-input");
        fs::write(&key, b"synthetic-not-key-data").unwrap();
        let mut inputs = ProtectedInputs::capture(&p.source, &[&key]).unwrap();
        match axis {
            0 => {
                fs::rename(&p.source, p.base.join("old-source")).unwrap();
                DirBuilder::new().mode(0o700).create(&p.source).unwrap();
            }
            1 => fs::write(&key, b"changed-synthetic-input").unwrap(),
            _ => inputs.chains[1].nodes.last_mut().unwrap().mount += 1,
        }
        assert_eq!(
            Spool::create_with_profile(
                &p.path,
                inputs,
                Limits::default(),
                Profile::CapturedVolumesV2
            )
            .err(),
            Some(Error::Changed)
        );
        assert!(!p.path.exists());
    }
}
#[test]
fn captured_volumes_each_retained_chain_mount_stays_bound() {
    // Includes every ancestor of destination, source and supplied key, not just
    // the leaf volumes admitted by the explicit profile.
    let probe = Paths::new();
    let key = probe.base.join("synthetic-input");
    fs::write(&key, b"synthetic-not-a-key").unwrap();
    let s = Spool::create_with_profile(
        &probe.path,
        ProtectedInputs::capture(&probe.source, &[&key]).unwrap(),
        Limits::default(),
        Profile::CapturedVolumesV2,
    )
    .unwrap();
    let counts = [
        s.root.nodes.len(),
        s.protected.chains[0].nodes.len(),
        s.protected.chains[1].nodes.len(),
    ];
    drop(s);
    drop(probe);
    for (group, &count) in counts.iter().enumerate() {
        for index in 0..count {
            let p = Paths::new();
            let key = p.base.join("synthetic-input");
            fs::write(&key, b"synthetic-not-a-key").unwrap();
            let mut s = Spool::create_with_profile(
                &p.path,
                ProtectedInputs::capture(&p.source, &[&key]).unwrap(),
                Limits::default(),
                Profile::CapturedVolumesV2,
            )
            .unwrap();
            let nodes = if group == 0 {
                &mut s.root.nodes
            } else {
                &mut s.protected.chains[group - 1].nodes
            };
            nodes[index].mount += 1;
            let mut invoked = false;
            assert_eq!(
                s.write(3, |w| {
                    invoked = true;
                    w.bytes(b"abc")
                })
                .err(),
                Some(Error::Changed)
            );
            assert!(!invoked);
            assert_eq!(s.stats().unwrap().disk_bytes, 0);
            assert_eq!(fs::read_dir(&p.path).unwrap().count(), 0);
        }
    }
}
#[test]
fn captured_volumes_record_mount_is_still_destination_bound() {
    let p = Paths::new();
    let mut s = v2(&p, Limits::default());
    let r = write(&mut s, b"abc");
    s.entries[r.0].mount += 1;
    let mut invoked = false;
    assert_eq!(
        s.with_record(r, 3, |_| {
            invoked = true;
            Ok(())
        })
        .err(),
        Some(Error::Changed)
    );
    assert!(!invoked);
    assert_eq!(s.stats().unwrap().reload_bytes, 0);
    assert_eq!(s.verify_unchanged(), Err(Error::Changed));
}
#[test]
fn captured_volumes_callback_failures_preserve_full_guard_checks() {
    for axis in 0..6 {
        let p = Paths::new();
        let key = p.base.join("synthetic-input");
        fs::write(&key, b"synthetic-not-a-key").unwrap();
        let mut s = Spool::create_with_profile(
            &p.path,
            ProtectedInputs::capture(&p.source, &[&key]).unwrap(),
            Limits::default(),
            Profile::CapturedVolumesV2,
        )
        .unwrap();
        let r = write(&mut s, b"abc");
        let body = p.path.join("00000000.payload");
        assert_eq!(
            s.with_record(r, 3, |_| {
                match axis {
                    0 => {
                        fs::rename(&body, p.parent.join("old")).unwrap();
                        fs::write(&body, b"abc").unwrap();
                    }
                    1 => {
                        fs::set_permissions(&body, Permissions::from_mode(0o600)).unwrap();
                        fs::write(&body, b"abd").unwrap();
                    }
                    2 => fs::hard_link(&body, p.parent.join("alias")).unwrap(),
                    3 => fs::write(&key, b"changed-synthetic-input").unwrap(),
                    4 => fs::set_permissions(&p.path, Permissions::from_mode(0o755)).unwrap(),
                    _ => {
                        fs::rename(&p.source, p.base.join("old-source")).unwrap();
                        DirBuilder::new().mode(0o700).create(&p.source).unwrap();
                    }
                }
                Err::<(), _>(Error::Callback)
            })
            .err(),
            Some(Error::Changed)
        );
        assert_eq!(s.verify_unchanged(), Err(Error::Changed));
    }
}
#[test]
fn captured_volumes_quota_refusals_are_sticky_and_not_refunded() {
    for axis in 0..3 {
        let p = Paths::new();
        let mut limits = Limits::default();
        match axis {
            0 => limits.max_disk_bytes = 3,
            1 => limits.max_reloads = 0,
            _ => limits.max_reload_bytes = 2,
        }
        let mut s = v2(&p, limits);
        let r = write(&mut s, b"abc");
        if axis == 0 {
            assert_eq!(s.write(1, |w| w.bytes(b"x")).err(), Some(Error::Limit));
        } else {
            assert_eq!(s.with_record(r, 3, |_| Ok(())).err(), Some(Error::Limit));
        }
        assert_eq!(s.verify_unchanged(), Err(Error::Limit));
        assert_eq!(s.stats().unwrap().disk_bytes, 3);
        assert_eq!(s.stats().unwrap().reloads, 0);
        assert_eq!(fs::read(p.path.join("00000000.payload")).unwrap(), b"abc");
    }
}
