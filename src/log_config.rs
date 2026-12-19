use log::kv::{Key, Value, VisitSource};
use std::io;

struct KvsVisitor<'a> {
    buf: &'a mut env_logger::fmt::Formatter,
}

impl<'a, 'kvs> VisitSource<'kvs> for KvsVisitor<'a> {
    fn visit_pair(&mut self, k: Key<'kvs>, v: Value<'kvs>) -> Result<(), log::kv::Error> {
        use std::io::Write;
        write!(self.buf, " {}={}", k, v).map_err(log::kv::Error::from)
    }
}

pub fn init(verbose: u8) {
    env_logger::builder()
        .filter_level(level_filter(verbose))
        .format_key_values(|buf, rec| {
            let mut visitor = KvsVisitor { buf };
            rec.visit(&mut visitor).map_err(io::Error::other)
        })
        .format_timestamp(None)
        .init();
}

fn level_filter(verbose: u8) -> log::LevelFilter {
    match verbose {
        0 => log::LevelFilter::Error,
        1 => log::LevelFilter::Error,
        2 => log::LevelFilter::Warn,
        3 => log::LevelFilter::Info,
        4 => log::LevelFilter::Debug,
        _ => log::LevelFilter::Trace,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_level_shows_errors() {
        assert_eq!(level_filter(0), log::LevelFilter::Error);
    }
}
