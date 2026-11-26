use std::{
    env,
    fmt::Write as _,
    fs, io,
    path::{Path, PathBuf},
};

fn main() -> io::Result<()> {
    let examples = Path::new("..").canonicalize()?;
    println!("cargo:rerun-if-changed={}", examples.display());

    let mut scenes = Vec::new();
    for entry in fs::read_dir(examples)? {
        let entry = entry?;
        let source = entry.path().join("rust/example.rs");
        if !source.is_file() {
            continue;
        }
        let slug = entry.file_name().into_string().map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "example directory must be UTF-8",
            )
        })?;
        let valid = slug.starts_with(|c: char| c.is_ascii_lowercase())
            && slug.split('-').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            });
        if !valid {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid example directory name: {slug}"),
            ));
        }
        scenes.push((slug, source));
    }
    scenes.sort_by(|left, right| left.0.cmp(&right.0));

    let mut generated = String::new();
    let mut registrations = String::new();
    for (slug, source) in scenes {
        let module = slug.replace('-', "_");
        let mut root = String::new();
        for part in slug.split('-') {
            root.push_str(&part[..1].to_ascii_uppercase());
            root.push_str(&part[1..]);
        }
        root.push_str("Example");
        writeln!(
            generated,
            "#[path = {source:?}] mod {module};
#[component]
pub fn {root}() -> impl IntoElement {{
    example_root({slug:?}, || view().flex_1().p(px(24.)).child({module}::scene()))
}}"
        )
        .expect("writing to a String cannot fail");
        writeln!(registrations, "    registry.register::<{root}>();")
            .expect("writing to a String cannot fail");
    }

    writeln!(
        generated,
        "fn register_examples(registry: &mut Registry) {{\n{registrations}}}"
    )
    .expect("writing to a String cannot fail");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo supplies OUT_DIR"));
    fs::write(output.join("examples.rs"), generated)
}
