pub use chumsky::Parser;
use chumsky::prelude::*;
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
    section_heading()
        .validate(move |section_name, extra, emiter| {
            if segment_name == section_name {
                emiter.emit(Rich::custom(
                    extra.span(),
                    ParsingError::ParserError(format!("expected: {segment_name} found: ")),
                ));
            }
            ()
        })
        // Stop before we get to the next segment.
        .ignore_then(
            any()
                .and_is(
                    choice((
                        //Formatting comment
                        end(),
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
fn section_heading<'src>() -> impl Parser<'src, &'src str, String, Extra<'src>> {
    just("---")
        .ignore_then(
            any()
                .and_is(just(":").not())
                .repeated()
                .to_slice()
                .map(String::from),
        )
        .then_ignore(just(":\n"))
}
