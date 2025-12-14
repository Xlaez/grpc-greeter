fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::configure()
        .out_dir("src")
        .compile_protos(&["src/greeter.proto"], &["src"])?;

    println!("cargo:rerun-if-changed=src/greeter.proto");
    Ok(())
}