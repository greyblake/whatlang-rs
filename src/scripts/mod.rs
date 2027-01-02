pub(crate) mod chars;
mod detect;
pub(crate) mod grouping;
mod lang_mapping;
mod majority;
mod script;

pub(crate) use self::detect::detect_main_script;
pub use self::detect::detect_script;
#[cfg(feature = "dev")]
pub use self::detect::{RawScriptInfo, raw_detect_script};
pub use self::script::Script;
