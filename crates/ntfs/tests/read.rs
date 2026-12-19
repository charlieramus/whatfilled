//! Reading bytes from an image in memory.

use whatfilled_ntfs::ReadAt;

#[test]
fn reads_inside_and_refuses_outside() {
    let image: &[u8] = &[1, 2, 3, 4];
    let mut two = [0; 2];
    image.read_at(2, &mut two).unwrap();
    assert_eq!(two, [3, 4]);
    for offset in [3, 4, 5, u64::MAX] {
        assert!(image.read_at(offset, &mut two).is_err(), "offset {offset}");
    }
}
