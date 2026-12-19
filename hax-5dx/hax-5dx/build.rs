fn main() {
	println!("cargo:rerun-if-changed=proto/wm5.proto");
	prost_build::compile_protos(&["proto/wm5.proto"], &["proto"]).unwrap();
}
