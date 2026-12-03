//! learnloop-core: the heart of Learnloop.
//!
//! Everything the CLI, the server and the Android app share lives here:
//! the domain types (Learner, Lesson, Curriculum) and the logic that decides
//! what to learn next. It knows nothing about terminals, HTTP or phones.
//!
//! This file is intentionally almost empty. You fill it in, lesson by lesson:
//!
//!   Day 10  Learner, Lesson, Curriculum structs
//!   Day 11  Level and LessonKind enums, next_lesson() -> Option<&Lesson>
//!   Day 13  move your Playground code here and split it into modules
//!   Day 17  LearnloopError, a custom error type
//!   Day 19  trait LessonSource
//!   Day 36+ design patterns: newtypes, builder, typestate, strategy ...
//!   Day 47  trait AiClient (with a fake for tests)
//!   Day 48  trait ProgressRepo (file now, database later)

/// The app's name, shared by every front end.
pub const APP_NAME: &str = "Learnloop";

/// A one-line tagline shown in the welcome banner.
pub fn tagline() -> &'static str {
    "learn anything, a little every day"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tagline_is_not_empty() {
        assert!(!tagline().is_empty());
    }
}
