// free signals: https://194-242-56-10.sslip.io/m/gh
fn main() {
    uniffi::generate_scaffolding("src/lightspark_crypto.udl").unwrap();
}
