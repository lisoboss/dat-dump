use std::io::Result;

fn main() -> Result<()> {
    prost_build::compile_protos(&["src/api/dat.proto"], &["src/api"])?;
    Ok(())
}
