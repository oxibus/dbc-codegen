#[expect(clippy::disallowed_names)]
// Generated code must stay quiet even if the user enables pedantic lints
#[warn(clippy::pedantic)]
mod messages {
    include!(concat!(env!("OUT_DIR"), "/messages.rs"));
}

pub use messages::*;
