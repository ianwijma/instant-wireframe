// Prints "<path> faces_after_add=<n>" for each file given: does FontSet accept it?
fn main() {
    for p in std::env::args().skip(1) {
        let bytes = std::fs::read(&p).expect("read font");
        let mut fonts = wf_core::FontSet::new();
        fonts.add_font(&bytes);
        println!("{} faces_after_add={}", p, fonts.len());
    }
}
