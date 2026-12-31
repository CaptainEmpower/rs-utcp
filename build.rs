fn main() {
    println!("cargo:rerun-if-changed=src/grpcpb/utcp.proto");
    tonic_prost_build::configure()
        .build_server(true)
        .compile_protos(&["src/grpcpb/utcp.proto"], &["src/grpcpb"])
        .expect("Failed to compile gRPC protos");
}
