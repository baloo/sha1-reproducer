fn main() {
    println!("Hello, world!");
}

mod tests {
    use hex_literal::hex;
    use sha1::Digest;

    #[test]
    fn test_sha1() {
        let prehash = sha1::Sha1::digest("sample").to_vec();
        assert_eq!(prehash, hex!("8151325dcdbae9e0ff95f9f9658432dbedfdb209"));
    }
}
