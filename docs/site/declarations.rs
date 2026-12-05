//! Generate TS declarations for the native Astryx UI set.
use nsh_core::element::description::SetDescription;

fn main() {
    let registry = astryx_nsh::registry();
    let set = SetDescription::of(&registry).expect("Astryx UI set");
    print!("{}", set.declarations);
}
