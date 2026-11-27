use holotype::{seq::fib, tedd::testing, text::article, text::parse, tydd::phantomtype};

use std::{env, fs, path::PathBuf};

fn main() {
    // use std::{env, fs, path::PathBuf};
    //
    // fn asset_path(name: &str) -> PathBuf {
    //     let exe = env::current_exe().expect("no exe path");
    //     exe.parent()
    //         .expect("exe has no parent")
    //         .join("data")        // subfolder
    //         .join("assets")      // nested subfolder
    //         .join(name)
    // }
    //
    // fn main() {
    //     let content = fs::read_to_string(asset_path("content.txt"))
    //         .expect("could not read asset");
    //     println!("{}", content);
    // }
    let path = PathBuf::from(env!("HOLOTYPE_ASSET_DIR")).join("content.txt");
    println!("asset at: {}", path.display());

    let contents = fs::read_to_string(&path).expect("could not read asset");

    let novel = Article(contents);
    let segments = novel.sentences();
    dbg!(segments);

    let mut fib = Fib { prev: 1, curr: 1 };
    let sums: Vec<u64> = fib.by_ref().take(10).collect();
    dbg!(sums);
}
