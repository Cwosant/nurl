use eyre::Result;

use crate::{Url, config::FetcherConfig, prefetch::url_prefetch, revless::RevlessFetcher};

pub struct BuiltinsFetchurl;

impl RevlessFetcher for BuiltinsFetchurl {
    const HASH_KEY: &'static str = "sha256";
    const NAME: &'static str = "builtins.fetchurl";

    fn fetch(&self, url: &Url, _: &FetcherConfig) -> Result<String> {
        url_prefetch(url.as_str())
    }
}
