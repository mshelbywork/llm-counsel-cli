use clap::{command, Arg};

fn main () {
    let match_result = command!().arg(
        Arg::new("firstname")
    )
    .arg(
        Arg::new("lastname")
    )
    .get_matches();
}


