//! Experimental Chotu tone rules for the Kokoro Mandarin path.
//! Reads TSV lines `item_id\ttext` from stdin; writes `item_id\tIPA`.
//! Usage: cargo run --release --example chotu_tone -- [chotu|default] < items.tsv
//! This is an opt-in experiment; it does not change the default profile.

use std::io::{self, BufRead, Write};
use uccharan::profile::Profile;
use uccharan::{Lang, Options, Phonemizer};

fn main() {
    let chotu = std::env::args().nth(1).as_deref() == Some("chotu");
    let p = Phonemizer::new();
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            continue;
        }
        let Some((id, text)) = line.split_once('\t') else {
            eprintln!("bad line (expected id<TAB>text): {line}");
            std::process::exit(2);
        };
        let mut opt = Options::new(Lang::Cmn);
        opt.chotu_tone = chotu;
        let ipa = p.render(text, &opt, Profile::Kokoro, true);
        let _ = writeln!(out, "{id}\t{ipa}");
    }
}
