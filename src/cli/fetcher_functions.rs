//! definition of fetcher function for command line interface
//! with or without clap

// macro to build our enum and its implementation
// it's actually pretty simple :
// first we wrap everyting in a macro that will
// let us write a enum of pairs
// and will define a function to get the name without using clap
macro_rules! fetchers {
    ($($variant:ident => $name:literal,)*) => {
        #[derive(Clone, Copy, Debug)]
        #[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
        pub enum FetcherFunction {
            $(
                #[cfg_attr(feature = "cli", value(name = $name))]
                $variant,
            )*
        }

        impl FetcherFunction {
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];

            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)*
                }
            }
        }
    };
}

// use the macro to generate the underlying fetchers
fetchers! {
    BuiltinsFetchGit => "builtins.fetchGit",
    BuiltinsFetchClosure => "builtins.fetchClosure",
    BuiltinsFetchTarball => "builtins.fetchTarball",
    BuiltinsFetchTree => "builtins.fetchTree",
    BuiltinsFetchurl => "builtins.fetchurl",
    FetchCrate => "fetchCrate",
    FetchFromBitbucket => "fetchFromBitbucket",
    FetchFromGitHub => "fetchFromGitHub",
    FetchFromGitLab => "fetchFromGitLab",
    FetchFromGitea => "fetchFromGitea",
    FetchFromGitiles => "fetchFromGitiles",
    FetchFromRepoOrCz => "fetchFromRepoOrCz",
    FetchFromSourcehut => "fetchFromSourcehut",
    FetchHex => "fetchHex",
    FetchPypi => "fetchPypi",
    Fetchgit => "fetchgit",
    Fetchhg => "fetchhg",
    Fetchpatch => "fetchpatch",
    Fetchpatch2 => "fetchpatch2",
    Fetchsvn => "fetchsvn",
    Fetchurl => "fetchurl",
    Fetchzip => "fetchzip",
}

impl FetcherFunction {
    /// shared implementation
    pub fn is_builtin(self) -> bool {
        matches!(
            self,
            Self::BuiltinsFetchClosure
                | Self::BuiltinsFetchGit
                | Self::BuiltinsFetchTarball
                | Self::BuiltinsFetchTree
                | Self::BuiltinsFetchurl
        )
    }
}
