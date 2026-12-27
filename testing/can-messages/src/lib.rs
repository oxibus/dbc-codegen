#[expect(clippy::disallowed_names)]
mod messages {
    include!(concat!(env!("OUT_DIR"), "/messages.rs"));
}

pub use messages::*;

pub mod all_values_described {
    include!(concat!(env!("OUT_DIR"), "/all_values_described.rs"));
}

pub mod no_messages {
    include!(concat!(env!("OUT_DIR"), "/no_messages.rs"));
}

pub mod no_signals {
    include!(concat!(env!("OUT_DIR"), "/no_signals.rs"));
}
