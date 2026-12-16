#![cfg(unix)]

use std::{
    ffi::{c_char, c_int, CStr, CString},
    fs,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr::{self, NonNull},
    sync::atomic::{AtomicUsize, Ordering},
};

use gettextpo::*;

const CATALOG: &str = r#"msgid ""
msgstr ""
"Language: fr\n"
"Content-Type: text/plain; charset=UTF-8\n"
"Plural-Forms: nplurals=2; plural=(n > 1);\n"

#: inventory.rs:12
#, fuzzy
msgctxt "inventory"
msgid "apple"
msgid_plural "apples"
msgstr[0] "pomme"
msgstr[1] "pommes"
"#;

struct File(NonNull<po_file>);

impl Drop for File {
    fn drop(&mut self) {
        // SAFETY: The file was returned by po_file_read, and has one owner.
        unsafe { po_file_free(self.0.as_ptr()) };
    }
}

struct Messages(NonNull<po_message_iterator>);

impl Drop for Messages {
    fn drop(&mut self) {
        // SAFETY: The iterator was created from a file that is still live.
        unsafe { po_message_iterator_free(self.0.as_ptr()) };
    }
}

struct TestFiles(PathBuf);

impl TestFiles {
    fn new() -> Self {
        for suffix in 0.. {
            let path = std::env::temp_dir().join(format!(
                "gettextpo-roundtrip-{}-{suffix}",
                std::process::id()
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("could not create {}: {error}", path.display()),
            }
        }
        unreachable!()
    }
}

impl Drop for TestFiles {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

static DIAGNOSTICS: AtomicUsize = AtomicUsize::new(0);

fn record_diagnostic(severity: c_int) {
    DIAGNOSTICS.fetch_add(1, Ordering::Relaxed);
    if severity == PO_SEVERITY_FATAL_ERROR as c_int {
        // libgettextpo requires fatal handlers not to return. Never unwind
        // through the C caller, and never take ownership of callback strings.
        std::process::abort();
    }
}

unsafe extern "C" fn record_one(
    severity: c_int,
    _: po_message_t,
    _: *const c_char,
    _: usize,
    _: usize,
    _: c_int,
    _: *const c_char,
) {
    record_diagnostic(severity);
}

unsafe extern "C" fn record_two(
    severity: c_int,
    _: po_message_t,
    _: *const c_char,
    _: usize,
    _: usize,
    _: c_int,
    _: *const c_char,
    _: po_message_t,
    _: *const c_char,
    _: usize,
    _: usize,
    _: c_int,
    _: *const c_char,
) {
    record_diagnostic(severity);
}

static HANDLER: po_xerror_handler = po_xerror_handler {
    xerror: Some(record_one),
    xerror2: Some(record_two),
};

fn path_as_c_string(path: &Path) -> CString {
    CString::new(path.as_os_str().as_bytes()).unwrap()
}

fn read(path: &CStr) -> File {
    // SAFETY: The path and handler are valid for the call; ownership of
    // the returned file is transferred to File.
    File(
        NonNull::new(unsafe { po_file_read(path.as_ptr(), &HANDLER) })
            .expect("libgettextpo did not return a file"),
    )
}

#[test]
fn reads_edits_and_writes_a_catalog_through_the_raw_api() {
    let files = TestFiles::new();
    let input = files.0.join("input.po");
    let output = files.0.join("output.po");
    fs::write(&input, CATALOG).unwrap();
    let file = read(&path_as_c_string(&input));
    let output = path_as_c_string(&output);

    // SAFETY: Handles remain live during these calls; each iterator drops
    // before its file, and insertion transfers ownership of the new message.
    unsafe {
        let messages = Messages(
            NonNull::new(po_message_iterator(file.0.as_ptr(), ptr::null()))
                .expect("could not open default domain"),
        );
        assert!(!po_next_message(messages.0.as_ptr()).is_null());
        assert!(!po_next_message(messages.0.as_ptr()).is_null());
        assert!(po_next_message(messages.0.as_ptr()).is_null());

        let extra = po_message_create();
        assert!(!extra.is_null());
        po_message_set_msgid(extra, c"%s pear".as_ptr());
        po_message_set_msgstr(extra, c"%s poire".as_ptr());
        po_message_set_format(extra, c"c-format".as_ptr(), 1);
        po_message_insert(messages.0.as_ptr(), extra);
        drop(messages);

        assert!(!po_file_write(file.0.as_ptr(), output.as_ptr(), &HANDLER).is_null());
    }

    let reread = read(&output);
    // SAFETY: Each C string is non-null and borrowed from the live reread
    // file. No string outlives the file, and we never free borrowed strings.
    unsafe {
        let header = po_file_domain_header(reread.0.as_ptr(), ptr::null());
        assert!(!header.is_null());
        assert_eq!(
            header::field(CStr::from_ptr(header), c"Language").as_deref(),
            Some(c"fr")
        );

        let messages =
            Messages(NonNull::new(po_message_iterator(reread.0.as_ptr(), ptr::null())).unwrap());
        let header_entry = po_next_message(messages.0.as_ptr());
        assert!(!header_entry.is_null());
        assert_eq!(CStr::from_ptr(po_message_msgid(header_entry)), c"");

        let apple = po_next_message(messages.0.as_ptr());
        assert!(!apple.is_null());
        let context = po_message_msgctxt(apple);
        assert!(!context.is_null());
        assert_eq!(CStr::from_ptr(context), c"inventory");
        assert_eq!(CStr::from_ptr(po_message_msgid(apple)), c"apple");

        let plural = po_message_msgid_plural(apple);
        assert!(!plural.is_null());
        assert_eq!(CStr::from_ptr(plural), c"apples");
        for (index, expected) in [(0, c"pomme"), (1, c"pommes")] {
            let translation = po_message_msgstr_plural(apple, index);
            assert!(!translation.is_null());
            assert_eq!(CStr::from_ptr(translation), expected);
        }
        assert!(po_message_msgstr_plural(apple, 2).is_null());
        assert_ne!(po_message_is_fuzzy(apple), 0);

        let source = po_message_filepos(apple, 0);
        assert!(!source.is_null());
        assert_eq!(CStr::from_ptr(po_filepos_file(source)), c"inventory.rs");
        assert_eq!(po_filepos_start_line(source), 12);

        let pear = po_next_message(messages.0.as_ptr());
        assert!(!pear.is_null());
        assert_eq!(CStr::from_ptr(po_message_msgid(pear)), c"%s pear");
        assert_eq!(CStr::from_ptr(po_message_msgstr(pear)), c"%s poire");
        assert_ne!(po_message_is_format(pear, c"c-format".as_ptr()), 0);
        po_message_check_format(pear, &HANDLER);
        assert!(po_next_message(messages.0.as_ptr()).is_null());
    }
    assert_eq!(DIAGNOSTICS.load(Ordering::Relaxed), 0);
}
