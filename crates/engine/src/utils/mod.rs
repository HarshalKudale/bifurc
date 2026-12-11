//! Small shared pieces with no state of their own (except the cache policy switch).

pub mod cache_policy;
pub mod content_type;
pub mod curl;
pub mod decompress;
pub mod http;
pub mod id;
pub mod json;
pub mod net;
pub mod process;
pub mod random_names;
pub mod randomizer;
pub mod regex;
pub mod replay;
pub mod send_html;
pub mod tls;
