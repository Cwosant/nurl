//! Command line interface without clap

use super::FetcherFunction;


/// Generate Nix fetcher calls from repository URLs
pub struct Opts {
    /// URL to the repository to be fetched
    pub url: String,

    /// The revision or reference to be fetched
    pub rev: Option<String>,

    /// Fetch submodules instead of using the fetcher's default
    pub submodules: Option<bool>,

    /// Specify the fetcher function instead of inferring from the URL
    pub fetcher: Option<FetcherFunction>,

    /// The fetcher to fall back to when nurl fails to infer it from the URL
    pub fallback: FetcherFunction,

    /// Only generate from builtins fetchers
    /// (fetchTarball, fetchUrl, fetchTree, fetchClosure)
    pub only_builtins: bool,

    /// Path to nixpkgs (in nix)
    pub nixpkgs: String,

    /// Extra indentation (in number of spaces)
    pub indent: usize,

    /// Only output the hash
    pub hash: bool,

    /// Output in json format
    pub json: bool,

    /// Parse the url without fetching the hash, output in json format
    ///
    /// Note that --arg(-str) and --overwrite(-str) will be ignored silently
    pub parse: bool,

    /// Additional arguments to pass to the fetcher
    pub args: Vec<String>,

    /// Same as --arg, but accepts strings instead Nix expressions
    pub args_str: Vec<String>,

    /// Overwrite arguments in the final output,
    /// not taken into consideration when fetching the hash
    ///
    /// Note that nurl does not verify any of the overwrites,
    /// for the final output to be valid,
    /// the user should not overwrite anything that would change the hash
    ///
    /// Examples:
    /// {n}  --overwrite repo pname
    /// {n}  --overwrite rev version
    pub overwrites: Vec<String>,

    /// Same as --overwrite, but accepts strings instead Nix expressions
    ///
    /// Examples:
    /// {n}  --overwrite-str rev 'v${version}'
    /// {n}  --overwrite-str meta.homepage https://example.org
    pub overwrites_str: Vec<String>,

    /// Same as --overwrite (rev|tag|version) <EXPR>,
    /// depending on the rev-like attribute the fetcher uses
    pub overwrite_rev: Option<String>,

    /// Same as --overwrite-str (rev|tag|version) <STRING>,
    /// depending on the rev-like attribute the fetcher uses
    pub overwrite_rev_str: Option<String>,

    /// Instead of fetching a URL, get the hash of a fixed-output derivation,
    /// implies --hash and ignores all other options
    ///
    /// Example: --expr '(import <nixpkgs> { }).nurl.src'
    pub expr: Option<String>,

    /// List all available fetchers
    pub list_fetchers: bool,

    /// List all fetchers that can be generated without --fetcher
    pub list_possible_fetchers: bool,

    /// Print out the listed fetchers with the specified separator,
    /// only used when --list-fetchers or --list-possible-fetchers is specified
    pub list_sep: Option<String>,
}
