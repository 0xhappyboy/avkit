#[cfg(test)]
mod test_mp4 {
    use avkit_mp4::{Mp4, print_mp4_info};
    use std::fs;
    use std::path::Path;
    #[test]
    fn decode_test_mp4() {
        let path = r"C:\Users\admin\Downloads\mp4test\test.mp4";
        let mp4 = Mp4::open(path).expect("open mp4 failed");
        print_mp4_info(&mp4);
    }
    #[test]
    fn extract_frame_with_config_test() {
        let src = r"C:\Users\admin\Downloads\mp4test\test.mp4";
        let out_dir = r"C:\Users\admin\Downloads\mp4test";
        let mp4 = Mp4::open(src).expect("open mp4 failed");
        let data = mp4.extract_frame_with_config(src, 0).expect("extract failed");
        let out_path = Path::new(out_dir).join("frame_0.h264");
        fs::write(&out_path, &data).expect("write failed");
        println!("saved to: {:?}", out_path);
        println!("size: {} bytes", data.len());
    }
}
