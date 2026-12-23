//! A small C ABI over the shared command line. Node can run it with no glue generator.
//!
//! The host writes each file it may need into memory with [`zc_add_file`], then calls
//! [`zc_run`] with the arguments joined by NUL bytes. The result buffer holds three little
//! endian `u32` values (the exit code and the lengths of standard output and standard error)
//! followed by both texts in UTF-8.
use std::cell::RefCell;
use std::collections::BTreeMap;
use zacess_contrast::cli;

thread_local! {
    static FILES: RefCell<BTreeMap<String, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) };
    static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Runs the command line against files held in memory, for tests and other Rust hosts.
pub fn run_in_memory(args: &[String], files: &BTreeMap<String, Vec<u8>>) -> cli::Outcome {
    let read = |path: &str, limit: usize| -> Result<Vec<u8>, String> {
        files
            .get(path)
            .map(|bytes| bytes[..bytes.len().min(limit)].to_vec())
            .ok_or_else(|| "no such file or it could not be read".to_string())
    };
    cli::run(args, &read)
}

fn encode(outcome: &cli::Outcome) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + outcome.stdout.len() + outcome.stderr.len());
    out.extend_from_slice(&u32::from(outcome.code).to_le_bytes());
    out.extend_from_slice(&(outcome.stdout.len() as u32).to_le_bytes());
    out.extend_from_slice(&(outcome.stderr.len() as u32).to_le_bytes());
    out.extend_from_slice(outcome.stdout.as_bytes());
    out.extend_from_slice(outcome.stderr.as_bytes());
    out
}

/// Reserves `len` bytes for the host to write into.
#[unsafe(no_mangle)]
pub extern "C" fn zc_alloc(len: usize) -> *mut u8 {
    let mut buffer = std::mem::ManuallyDrop::new(Vec::<u8>::with_capacity(len.max(1)));
    buffer.as_mut_ptr()
}

/// Releases a buffer from [`zc_alloc`].
///
/// # Safety
///
/// `ptr` and `len` must come from one call to [`zc_alloc`] and be freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zc_free(ptr: *mut u8, len: usize) {
    // SAFETY: the caller passes back a pointer and capacity from zc_alloc
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Stores a file under the path the arguments will use for it.
///
/// # Safety
///
/// Both ranges must be initialised memory from [`zc_alloc`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zc_add_file(
    name_ptr: *const u8,
    name_len: usize,
    data_ptr: *const u8,
    data_len: usize,
) -> u32 {
    // SAFETY: the caller guarantees both ranges are valid for reads
    let (name, data) = unsafe {
        (
            std::slice::from_raw_parts(name_ptr, name_len),
            std::slice::from_raw_parts(data_ptr, data_len),
        )
    };
    let Ok(name) = std::str::from_utf8(name) else {
        return 1;
    };
    FILES.with(|f| f.borrow_mut().insert(name.to_owned(), data.to_vec()));
    0
}

/// Runs the command and returns a pointer to the encoded result, valid until the next run.
///
/// # Safety
///
/// The range must be initialised memory from [`zc_alloc`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zc_run(args_ptr: *const u8, args_len: usize) -> *const u8 {
    // SAFETY: the caller guarantees the range is valid for reads
    let raw = unsafe { std::slice::from_raw_parts(args_ptr, args_len) };
    let outcome = match std::str::from_utf8(raw) {
        Ok(text) => {
            let args: Vec<String> = if text.is_empty() {
                Vec::new()
            } else {
                text.split('\0').map(str::to_owned).collect()
            };
            FILES.with(|f| run_in_memory(&args, &f.borrow()))
        }
        Err(_) => cli::Outcome {
            code: cli::EXIT_ERROR,
            stdout: String::new(),
            stderr: "arguments must be UTF-8\n".into(),
        },
    };
    FILES.with(|f| f.borrow_mut().clear());
    RESULT.with(|r| {
        *r.borrow_mut() = encode(&outcome);
        r.borrow().as_ptr()
    })
}

/// The length of the buffer [`zc_run`] last returned.
#[unsafe(no_mangle)]
pub extern "C" fn zc_result_len() -> usize {
    RESULT.with(|r| r.borrow().len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_against_memory() {
        let mut files = BTreeMap::new();
        files.insert(
            "t.conf".to_string(),
            b"foreground #111111\nbackground #ffffff\n".to_vec(),
        );
        let outcome = run_in_memory(&["--json".into(), "t.conf".into()], &files);
        assert_eq!(outcome.code, 0, "{}", outcome.stderr);
        assert!(outcome.stdout.contains("\"scheme\": \"t\""));
        let missing = run_in_memory(&["nope.conf".into()], &files);
        assert_eq!(missing.code, 2);
    }

    #[test]
    fn encodes_lengths_first() {
        let bytes = encode(&cli::Outcome {
            code: 1,
            stdout: "ab".into(),
            stderr: "c".into(),
        });
        assert_eq!(&bytes[..12], &[1, 0, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(&bytes[12..], b"abc");
    }
}
