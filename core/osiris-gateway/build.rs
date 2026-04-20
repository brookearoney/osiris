fn main() -> Result<(), Box<dyn std::error::Error>> {
    prost_build::Config::new()
        .out_dir("src/pb")
        .compile_protos(&["../../proto/osiris.proto"], &["../../proto"])?;
    println!("cargo:rerun-if-changed=../../proto/osiris.proto");
    Ok(())
}
