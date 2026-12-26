//! Exercise the locked archive API using owned temporary data only.
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

fn archive(method: CompressionMethod) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(method);
    writer.add_directory("nested/", options).unwrap();
    writer.start_file("nested/config.txt", options).unwrap();
    writer.write_all(b"synthetic archive fixture\n").unwrap();
    writer.finish().unwrap().into_inner()
}

#[test]
fn stored_and_deflated_entries_round_trip() {
    for method in [
        CompressionMethod::Stored,
        CompressionMethod::Deflated,
        CompressionMethod::Bzip2,
        CompressionMethod::Zstd,
    ] {
        let mut reader = ZipArchive::new(Cursor::new(archive(method))).unwrap();
        assert_eq!(reader.len(), 2);
        let mut entry = reader.by_name("nested/config.txt").unwrap();
        assert_eq!(entry.enclosed_name().unwrap().to_str(), Some("nested/config.txt"));
        let mut contents = String::new();
        entry.read_to_string(&mut contents).unwrap();
        assert_eq!(contents, "synthetic archive fixture\n");
    }
}

#[test]
fn archive_extracts_only_into_owned_temporary_directory() {
    let temporary = tempfile::Builder::new().prefix("zip-archive-test").tempdir().unwrap();
    let mut reader = ZipArchive::new(Cursor::new(archive(CompressionMethod::Deflated))).unwrap();
    reader.extract(temporary.path()).unwrap();
    assert_eq!(std::fs::read(temporary.path().join("nested/config.txt")).unwrap(),
               b"synthetic archive fixture\n");
}

#[test]
fn malformed_archive_is_rejected() {
    assert!(ZipArchive::new(Cursor::new(b"not a zip archive")).is_err());
}
