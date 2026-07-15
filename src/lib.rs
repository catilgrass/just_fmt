#![doc = include_str!("../README.md")]

#[cfg(feature = "case-fmt")]
mod case_style;
#[cfg(feature = "path-fmt")]
mod path;

#[cfg(feature = "case-fmt")]
pub use case_style::*;
#[cfg(feature = "path-fmt")]
pub use path::*;

#[cfg(feature = "case-fmt")]
#[doc = include_str!("./case_style.md")]
#[deprecated = "This module has been re-exported directly under crate::"]
pub mod fmt_case_style {
    pub use crate::case_style::CaseFormatter;
}

#[cfg(feature = "path-fmt")]
#[doc = include_str!("./path.md")]
#[deprecated = "This module has been re-exported directly under crate::"]
pub mod fmt_path {
    pub use crate::path::PathFormatterConfig as PathFormatConfig;
    pub use crate::path::PathFormatterError as PathFormatError;
    pub use crate::path::fmt_path;
    pub use crate::path::fmt_path_custom;
    pub use crate::path::fmt_path_str;
    pub use crate::path::fmt_path_str_custom;
}
