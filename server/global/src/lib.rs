pub use jsonwebtoken::Validation;

pub mod global;

#[macro_export]
macro_rules! project_info {
    ($($arg:tt)+) => {{
        let span = tracing::span!(
            tracing::Level::INFO,
            module_path!(),
            file = file!(),
            line = line!(),
        );
        let _enter = span.enter();
        tracing::info!(
            target: "[rust-web-template]",
            $($arg)+
        );
    }}
}

#[macro_export]
macro_rules! project_warn {
    ($($arg:tt)+) => {{
        let span = tracing::span!(
            tracing::Level::WARN,
            module_path!(),
            file = file!(),
            line = line!(),
        );
        let _enter = span.enter();
        tracing::warn!(
            target: "[rust-web-template]",
            $($arg)+
        );
    }}
}

#[macro_export]
macro_rules! project_error {
    ($($arg:tt)+) => {{
        let span = tracing::span!(
            tracing::Level::ERROR,
            module_path!(),
            file = file!(),
            line = line!(),
        );
        let _enter = span.enter();
        tracing::error!(
            target: "[rust-web-template]",
            $($arg)+
        );

        tracing::error!(
            target: "[rust-web-template]",
            "SpanTrace:\n{}",
            tracing_error::SpanTrace::capture()
        );
    }}
}
