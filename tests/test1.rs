use holotype::text::article::Article;
use holotype::text::parse::*;

use std::fs;

#[test]
fn parse_by_word() {
    let file_path: String = String::from("/home/mj/Projects/Rust/holotype/assets/content.txt");
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let novel = Article(contents);
    let segments = novel.words();
    // dbg!(segments.clone());
    assert_eq!(segments.len(), 4745);
}

#[test]
fn parse_by_sentence() {
    let file_path: String = String::from("/home/mj/Projects/Rust/holotype/assets/content.txt");
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let novel = Article(contents);
    let segments = novel.sentences();
    // dbg!(segments.clone());
    assert_eq!(segments.len(), 83);
}

#[test]
fn parse_by_paragraph() {
    let file_path: String = String::from("/home/mj/Projects/Rust/holotype/assets/content.txt");
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let novel = Article(contents);
    let segments = novel.paragraphs();
    // dbg!(segments.clone());
    assert_eq!(segments.len(), 35);
}
