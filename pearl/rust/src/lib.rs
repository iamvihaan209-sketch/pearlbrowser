//! Pearl Rust core (new code in Rust; Gecko itself stays C++/Rust upstream)
pub fn normalize_url(s:&str)->String{if s.contains("://"){s.into()}else if s.contains('.')&&!s.contains(' '){format!("https://{s}")}else{format!("https://duckduckgo.com/?q={}",s.replace(' ',"+"))}}
