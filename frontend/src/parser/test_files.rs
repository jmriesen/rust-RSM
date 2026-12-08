pub use chumsky::Parser;
use chumsky::{prelude::*, text::newline};
use ir::Routine;

use crate::{
    ParsingError,
    parser::{Extra, routine},
};

#[derive(Debug, Clone)]
pub struct TestFile {
    pub routine: Vec<(String, Routine)>,
    pub syntax_error: Option<String>,
    pub runtime_error: Option<String>,
    pub output: Option<String>,
    pub lints: Option<String>,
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
        .then(string_data_segment("SyntaxError").or_not())
        .then(string_data_segment("RuntimeError").or_not())
        .then(string_data_segment("Output").or_not())
        .then(string_data_segment("Lints").or_not())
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
    heading(just(segment_name))
        // Stop before we get to the next segment.
        .ignore_then(
            any()
                .and_is(
                    choice((
                        //Formatting comment
                        just("\n").then(end()).ignored(),
                        just("\n---").ignored(),
                    ))
                    .not(),
                )
                .repeated()
                .to_slice()
                .map(String::from),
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

//Extract heading name
// Consumes a line
fn heading<'src>(
    label: impl Parser<'src, &'src str, &'src str, Extra<'src>>,
) -> impl Parser<'src, &'src str, &'src str, Extra<'src>> {
    label.delimited_by(just("---"), just(":\n"))
}

fn segment_end_marker<'src>() -> impl Parser<'src, &'src str, &'src str, Extra<'src>> {
    just("###\n")
}

// Lines always end \n.
// Routine always consumes a full line.
// File format standard reject if a file does not do this.
fn segment<'src, T>(
    label: impl Parser<'src, &'src str, &'src str, Extra<'src>>,
    body: impl Parser<'src, &'src str, T, Extra<'src>>,
) -> impl Parser<'src, &'src str, (&'src str, T), Extra<'src>> {
    heading(label).then(body).then_ignore(segment_end_marker())
}

fn text_body<'src>() -> impl Parser<'src, &'src str, &'src str, Extra<'src>> {
    let line_of_text = none_of("\n").repeated().then(just("\n"));
    line_of_text
        //I really don't like how this peaks in here.
        //Could/should I do two parsing passes?
        .and_is(segment_end_marker().not())
        .repeated()
        .to_slice()
}
