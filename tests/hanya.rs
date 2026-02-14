use belajar_rust_unit_test::hanya_contoh;

#[test]
fn hanya_test() {
    let a = hanya_contoh();
    assert_eq!(a, 4)
}
