#[cfg(test)]
mod test_mp4 {
    use avkit_mp4::{Mp4, print_mp4_info};

    #[test]
    fn decode_test_mp4() {
        let path = r"C:\Users\admin\Downloads\mp4test\test.mp4";
        let mp4 = Mp4::open(path).expect("open mp4 failed");
        print_mp4_info(&mp4);
    }
}
