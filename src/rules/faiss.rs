//! FAISS's optional AVX2 import may fail and then successfully load its regular implementation.
//! This is evidence exclusion, not a new hypothesis about FAISS versions or CPU capabilities.

const OPTIONAL_IMPORT_FAILURE: &str = "could not load library with avx2 support due to:";
const IMPORT_SUCCESS: &str = "successfully loaded faiss.";
// The upstream loader emits four lines for this fallback. Allow a few interleaved messages,
// but never suppress an arbitrary span of log history.
const RECOVERY_LOOKAHEAD: usize = 8;

pub(crate) fn recovered_lines(lines: &[String]) -> Vec<bool> {
    let mut recovered = vec![false; lines.len()];
    for (i, line) in lines.iter().enumerate() {
        if !line.contains(OPTIONAL_IMPORT_FAILURE) {
            continue;
        }
        let completed = lines
            .iter()
            .skip(i + 1)
            .take(RECOVERY_LOOKAHEAD)
            .any(|line| line.ends_with(IMPORT_SUCCESS));
        if !completed {
            continue;
        }
        recovered[i] = true;
        if let Some(exception) = lines.get(i + 1) {
            // The loader logs repr(ImportError) on the following line. Do not erase any
            // unrelated exception, and keep every other line for the real terminal failure.
            if [
                "importerror(",
                "importerror:",
                "modulenotfounderror(",
                "modulenotfounderror:",
            ]
            .iter()
            .any(|prefix| exception.starts_with(prefix))
            {
                recovered[i + 1] = true;
            }
        }
    }
    recovered
}
