//! The fork reports nothing to Zed. `event!` stays so that its call sites, spread over many
//! upstream crates, need no change; it only borrows its arguments, so that values computed just
//! for an event don't trigger unused warnings.

/// Records nothing; see the crate documentation.
///
/// ```
/// # let url = "https://example.com";
/// telemetry::event!("Keymap Changed", version = "1.0.0");
/// telemetry::event!("Documentation Viewed", url, source = "Extension Upsell");
/// ```
#[macro_export]
macro_rules! event {
    ($name:expr) => {{
        let _ = &$name;
    }};
    ($name:expr, $($key:ident $(= $value:expr)?),+ $(,)?) => {{
        let _ = &$name;
        let _ = || {
            $(
                let _ = &$crate::serialize_property!($key $(= $value)?);
            )+
        };
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! serialize_property {
    ($key:ident) => {
        $key
    };
    ($key:ident = $value:expr) => {
        $value
    };
}
