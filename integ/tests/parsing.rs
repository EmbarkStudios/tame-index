use tame_index::index::{self, IndexEntry};

#[test]
fn walks_entries() {
    const EXTRA_SPACES: &[u8] = include_bytes!("extra_spaces.json");
    const STUPID_LINE_ENDINGS: &[u8] = include_bytes!("stupid_line_endings.json");
    const EGREGIOUS_LINE_ENDINGS: &[u8] = include_bytes!("egregious_line_endings.json");

    // Ensure that gitattributes are correct, these files must use stupid line endings to actually be useful test cases
    assert!(EGREGIOUS_LINE_ENDINGS.contains(&b'\r') && STUPID_LINE_ENDINGS.contains(&b'\r'));

    let lock = tame_index::flock::FileLock::unlocked();

    let dir = format!("{}/tests/", env!("CARGO_MANIFEST_DIR"));

    fn matches_serde(ie: &IndexEntry<'_, '_>) {
        let ik = ie.deserialize().unwrap();

        for (i, entry) in ie.iter().unwrap().enumerate() {
            let expected = &ik.versions[i];
            {
                let ent = entry.deserialize().unwrap();
                assert_eq!(&ent, expected);
            }

            {
                let (rawv, json) = entry.raw();
                assert_eq!(rawv, expected.version.to_string());
                let des: tame_index::IndexVersion = serde_json::from_slice(json).unwrap();
                assert_eq!(&des, expected);
            }

            {
                let (vers, is_yanked) = entry.yanked().unwrap();
                assert_eq!(vers, expected.version.parse().unwrap());
                assert_eq!(is_yanked, expected.yanked);
            }
        }
    }

    let all = [
        IndexEntry::Local(
            index::LockedMmap::mmap(tame_index::Path::new(&format!("{dir}normal.json")), &lock)
                .unwrap(),
        ),
        IndexEntry::Cache(
            index::LockedMmap::mmap(tame_index::Path::new(&format!("{dir}cache.bin")), &lock)
                .unwrap(),
        ),
        IndexEntry::Cache(
            index::LockedMmap::mmap(
                tame_index::Path::new(&format!("{dir}cache_stupid.bin")),
                &lock,
            )
            .unwrap(),
        ),
        IndexEntry::Remote(index::JsonLines::validate(EXTRA_SPACES).unwrap()),
        IndexEntry::Remote(index::JsonLines::validate(STUPID_LINE_ENDINGS).unwrap()),
        IndexEntry::Remote(index::JsonLines::validate(EGREGIOUS_LINE_ENDINGS).unwrap()),
        IndexEntry::Cache(
            index::LockedMmap::mmap(
                tame_index::Path::new(&format!("{dir}cache_fail.bin")),
                &lock,
            )
            .unwrap(),
        ),
        IndexEntry::Cache(
            index::LockedMmap::mmap(
                tame_index::Path::new(&format!("{dir}cache_insane.bin")),
                &lock,
            )
            .unwrap(),
        ),
    ];

    for ie in &all {
        matches_serde(ie);
    }

    for crate_two in all[1..all.len() - 3].iter() {
        for (actual, expected) in crate_two
            .iter()
            .unwrap()
            .zip([("0.1.0", true), ("0.2.0", false)])
        {
            let status = actual.yanked().unwrap();
            assert_eq!((status.0.to_string().as_str(), status.1), expected);
        }
    }
}
