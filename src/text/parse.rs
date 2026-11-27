use super::article::Article;

pub trait Parse {
    fn words(&self) -> Vec<&str>;
    fn sentences(&self) -> Vec<&str>;
    fn lines(&self) -> Vec<&str>;
    fn paragraphs(&self) -> Vec<&str>;
    fn pages(&self) -> Vec<&str>;
}

macro_rules! parser {
    ($delim:literal, $name:ident) => {
        fn $name(&self) -> Vec<&str> {
            self.0.split($delim).collect()
        }
    };
}

impl Parse for Article {
    parser!(" ", words);
    parser!(". ", sentences);
    parser!("\n", lines);
    parser!("\n\n", paragraphs);
    parser!("Page ", pages);
}
