pub fn fix_url(input: &str) -> String {
    if input.contains("://") {
        return String::from(input);
    }

    let protocol = if input.starts_with("localhost")
        || input.starts_with("127.0.0.1")
        || input.starts_with("[::1]")
    {
        "http"
    } else {
        "https"
    };

    format!("{}://{}", protocol, input)
}

