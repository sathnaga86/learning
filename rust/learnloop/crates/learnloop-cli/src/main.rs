//! learnloop-cli: the first front end for Learnloop, in your terminal.
//!
//! Commands you will add over the course:
//!   Day 14  learnloop today        print today's lesson
//!   Day 16  learnloop done <day>   mark a lesson complete
//!   Day 21  learnloop new <topic>  start a new curriculum
//!   Day 28  learnloop stats / week
//!   Day 41  learnloop undo         (command pattern)

use learnloop_core::{APP_NAME, tagline};

fn main() {
    println!("{APP_NAME}: {}", tagline());
    println!("Nothing to learn yet. Your lessons will build me, one day at a time.");
}
