pub mod google;
pub mod groq;
pub mod http;
pub mod local;
pub mod normalization;
pub mod openai;
pub mod registry;
pub mod shared;
pub mod stub_adapters;
pub mod traits;

pub use openai::OpenAiAdapter;
pub use stub_adapters::*;
