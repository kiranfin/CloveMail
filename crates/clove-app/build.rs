//! Puts the app icon into the program, where Windows looks for it.

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=clove-mail.rc");
    println!("cargo:rerun-if-changed=../clove-ui/assets/app-icon/clove-mail.ico");
    embed_resource::compile("clove-mail.rc", embed_resource::NONE).manifest_optional()?;
    Ok(())
}
