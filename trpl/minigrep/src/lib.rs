pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + 'static + Send + Sync>>;

#[derive(Debug)]
pub struct Config {
    pub query: String,
    pub file_path: String,
}

impl Config {
    pub fn new(args: &[String]) -> Self {
        Self {
            query: args[0].to_string(),
            file_path: args[1].to_string(),
        }
    }
}

pub fn search<'a>(query: &'a str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut res = Vec::new();

    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            res.push(line);
        }
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_positive() {
        let contents = "hello, world\nHow do you do?";
        let query = "hell";

        assert_eq!(search(query, contents), vec!["hello, world"])
    }
    #[test]
    fn test_search_positive_case_insensitive() {
        let contents = "HELLO, world\nHow do you do?";
        let query = "hell";

        assert_eq!(search(query, contents), vec!["HELLO, world"])
    }

    #[test]
    fn test_search_negative() {
        let contents = "hello, world\nHow do you do?";
        let query = "hella";

        assert_eq!(search(query, contents), Vec::<&str>::new());
    }
}
