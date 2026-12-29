use std::collections::HashMap;

fn main() {
    let mut m = HashMap::new();

    for w in ["hello", "world", "we", "meet", "again"] {
        m.entry(w).or_insert(w.len());
    }

    for (word, len) in &m {
        println!("{word} => {len}");
    }
}
