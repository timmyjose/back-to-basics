#[derive(Debug)]
struct ImportantExcerpt<'a> {
    part: &'a str,
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");

    let excerpt;
    {
        let first_sentence = novel.split('.').next().unwrap();
        excerpt = ImportantExcerpt {
            part: first_sentence,
        };
    }

    println!("{excerpt:#?}");
}
