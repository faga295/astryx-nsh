//! Generate the same declaration used by both translations of the component pages.
fn main() {
    print!(
        "{}",
        nsh_core::element::declarations(&astryx_nsh::registry(), &[])
    );
}
