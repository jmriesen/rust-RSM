use chumsky::{IterParser, prelude::*};
use ir::{Line, Spanned, Tag, commands::Command, variable::Ident};

use crate::{
    ParsingError,
    parser::{
        Extra,
        commands::{command, comment},
        space_or_eol,
        variable::identifier,
    },
};
pub fn line_parser<'src>() -> impl Parser<'src, &'src str, Line, Extra<'src>> {
    let tag = identifier()
        .then(
            (identifier()
                .map(|ident| Ident(ident.to_owned()))
                .spanned()
                .map(Spanned::from)
                .separated_by(just(",")))
            .collect()
            .delimited_by(just("("), just(")"))
            .or_not(),
        )
        .map(|(tag, parameters)| Tag {
            name: tag.to_owned(),
            parameters,
        })
        .spanned()
        .map(Spanned::from);

    let line_level = just(".")
        .padded()
        .repeated()
        .count()
        .map(|level| level as u16);

    let commands = command()
        //Try to find next command
        .recover_with(via_parser(
            // Skip forward over anything that is not a command or newline.
            // NOTE: the at at_least(1) is important otherwise this parser can infinitely loop
            (none_of("\n").and_is(command().not()).repeated().at_least(1)).ignore_then(
                //Parse command we found or insert error command.
                choice((
                    command(),
                    just("\n")
                        .rewind()
                        .to(Command::Error)
                        .spanned()
                        .map(Spanned::from),
                )),
            ),
        ))
        .repeated()
        .collect()
        .then_ignore(space_or_eol().or_not());

    let normal_line = (tag
        .or_not()
        .then(
            one_of(" \t")
                .ignore_then(line_level)
                .then(commands.or_not().map(|x| x.unwrap_or_default()))
                .or_not()
                .map(|x| x.unwrap_or((0, vec![]))),
        )
        .map(|(tag, (level, commands))| Line {
            tag,
            level,
            commands,
        }))
    .then_ignore(just("\n").ignored())
    .validate(|line, extra, emitter| {
        if line.tag.is_some() && line.level != 0 {
            emitter.emit(Rich::custom(
                extra.span(),
                ParsingError::TagsLineLevelMustBeZero,
            ));
        }
        line
    });
    choice((
        // Special case for comment only lines.
        comment().to(Command::Comment).spanned().map(|x| Line {
            tag: None,
            level: 0,
            commands: vec![Spanned::from(x)],
        }),
        normal_line,
    ))
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn tag_no_commands() {
        insta::assert_debug_snapshot!(line_parser().parse("foo\n").into_output_errors());
    }

    #[test]
    fn tag_and_commands() {
        insta::assert_debug_snapshot!(line_parser().parse("foo w !\n").into_output_errors());
    }

    #[test]
    fn line_levels_and_command() {
        insta::assert_debug_snapshot!(line_parser().parse(" ...w !\n").into_output_errors());
    }

    #[test]
    fn tag_and_line_level_not_allowed() {
        //Note currently parsing as an error
        insta::assert_debug_snapshot!(line_parser().parse("foo ...w !\n").into_output_errors());
    }

    #[test]
    fn recover_by_skipping_to_end_of_line() {
        //Note currently parsing as an error
        insta::assert_debug_snapshot!(
            line_parser()
                //                -><- write is missing and argument
                .parse(" set i=1 w !, \n")
                .into_output_errors()
        );
    }
    #[test]
    fn recover_from_bad_command_by_looking_for_next_good_one() {
        insta::assert_debug_snapshot!(
            line_parser()
                //                -><- write is missing and argument
                .parse(" set i=1 w !, s i=1\n")
                .into_output_errors()
        );
    }
}
