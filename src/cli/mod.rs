//! Command line interface:
//! if clap is used, this direclty generates the command line

mod fetcher_functions;
pub use fetcher_functions::FetcherFunction;

#[cfg(feature = "cli")]
mod cli;
#[cfg(feature = "cli")]
pub use cli::Opts;

#[cfg(not(feature = "cli"))]
mod lib;
#[cfg(not(feature = "cli"))]
pub use lib::Opts;

impl Opts {
    /// CTR helper
    /// especially useful for when not using clap
    pub fn new(url: String, rev: Option<String>) -> Self {
        Self {
            url,
            rev,
            submodules: None,
            fetcher : None,
            fallback : FetcherFunction::Fetchgit,
            only_builtins : false,
            nixpkgs : "<nixpkgs>".to_string(),
            indent: 0,
            hash : false,
            json: false,
            parse: false,
            args: Vec::new(),
            args_str: Vec::new(),
            overwrites: Vec::new(),
            overwrites_str: Vec::new(),
            overwrite_rev: None,
            overwrite_rev_str: None,
            expr: None,
            list_fetchers: false,
            list_possible_fetchers: false,
            list_sep: None,
            }
    }
}
