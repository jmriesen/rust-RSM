pub use chumsky::Parser;
use chumsky::prelude::*;
use ir::Routine;

use crate::parser::{Extra, routine};

#[derive(Debug, Clone)]
pub struct TestFile {
    pub routine: Vec<(String, Routine)>,
    pub syntax_error: String,
    pub runtime_error: String,
    pub output: String,
    pub lints: String,
}

/// Test file format
/// Code to execute
/// ---Routine File_Name:
/// ---SyntaxError:
/// ---RuntimeError:
/// ---Output:
/// ---Lints:
pub fn test_file<'src>() -> impl Parser<'src, &'src str, TestFile, Extra<'src>> {
    test_segment_string_routine()
        .repeated()
        .collect()
        .then(
            string_data_segment("SyntaxError")
                .or_not()
                .map(|x| x.unwrap_or_default()),
        )
        .then(
            string_data_segment("RuntimeError")
                .or_not()
                .map(|x| x.unwrap_or_default()),
        )
        .then(
            string_data_segment("Output")
                .or_not()
                .map(|x| x.unwrap_or_default()),
        )
        .then(
            string_data_segment("Lints")
                .or_not()
                .map(|x| x.unwrap_or_default()),
        )
        //Some Ides will add newlines to make files POSIX compliant
        //https://stackoverflow.com/questions/729692/why-should-text-files-end-with-a-newline
        .then_ignore(just("\n").or_not())
        .map(
            |((((routine, syntax_error), runtime_error), output), lints)| TestFile {
                routine: routine,
                syntax_error,
                runtime_error,
                output,
                lints,
            },
        )
}

fn string_data_segment<'src>(
    segment_name: &'static str,
) -> impl Parser<'src, &'src str, String, Extra<'src>> {
    let line = none_of("\n").repeated().then(just("\n"));
    heading(just(segment_name))
        // Stop before we get to the next segment.
        .ignore_then(
            line.and_is(segment_start_marker().not())
                .repeated()
                .to_slice()
                .map(String::from)
                .map(|mut x| {
                    if !x.is_empty() {
                        x.pop().expect("Removing the trailing newline");
                    }
                    x
                }),
        )
        .then_ignore(just("\n").or_not())
}

fn test_segment_string_routine<'src>()
-> impl Parser<'src, &'src str, (String, Routine), Extra<'src>> {
    just("---Routine ")
        .ignore_then(
            any()
                .and_is(just(":").not())
                .repeated()
                .to_slice()
                .map(String::from),
        )
        .then_ignore(just(":"))
        .then_ignore(just("\n"))
        .then(routine())
    //Ignore the trailing metadata in the test files.
}

fn segment_start_marker<'src>() -> impl Parser<'src, &'src str, (), Extra<'src>> {
    just("---").ignored()
}
//Extract heading name
// Consumes a line
fn heading<'src>(
    label: impl Parser<'src, &'src str, &'src str, Extra<'src>>,
) -> impl Parser<'src, &'src str, &'src str, Extra<'src>> {
    label.delimited_by(segment_start_marker(), just(":\n"))
}
