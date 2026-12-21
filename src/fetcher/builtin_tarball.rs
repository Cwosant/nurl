use eyre::Result;

use crate::{Url, config::FetcherConfig, prefetch::flake_prefetch, revless::RevlessFetcher};
pub struct BuiltinsFetchTarball;

impl RevlessFetcher for BuiltinsFetchTarball {
    const HASH_KEY: &'static str = "sha256";
    const NAME: &'static str = "builtins.fetchTarball";

    fn fetch(&self, url: &Url, _: &FetcherConfig) -> Result<String> {
        flake_prefetch(format!("tarball+{url}"))
    }
}
