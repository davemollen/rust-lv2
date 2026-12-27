use std::{fs, path::Path};

fn create_new_header_file_without_pragmas(
    lib_path: &str,
    input_file_path: &str,
    output_file_path: &str,
) {
    let include_dir = Path::new(lib_path);
    let input_header = include_dir.join(input_file_path);
    let output_header = include_dir.join(output_file_path);
    let content = fs::read_to_string(&input_header)
        .expect(format!("Failed to read {}", input_file_path).as_str());

    // Remove the visibility pragmas
    let cleaned = content
        .lines()
        .filter(|line| {
            let trimmed_line = line.trim();
            trimmed_line != "#pragma GCC visibility push(hidden)"
                && trimmed_line != "#pragma GCC visibility pop"
        })
        .collect::<Vec<_>>()
        .join("\n");

    // Write the output header
    fs::write(&output_header, cleaned)
        .expect(format!("Failed to write {}", output_file_path).as_str());
}

fn main() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    create_new_header_file_without_pragmas(
        &format!("{}/../lv2/mod-license", manifest_dir),
        "libmodla.h",
        "libmodla-clean.h",
    );
    create_new_header_file_without_pragmas(
        &format!("{}/../lv2/darkglass-license", manifest_dir),
        "libnickel.h",
        "libnickel-clean.h",
    );
}
