use std::sync::LazyLock;

use derive_visitor::{Drive, Visitor};
use ir::{
    commands::{Command, Write},
    expression::{NumberLiteral, StringLiteral},
    variable::Ident,
    ExtrinsicFunction, Spanned, Tag, Variable,
};
use tower_lsp::lsp_types::{
    Position, SemanticToken, SemanticTokenType, SemanticTokensFullOptions, SemanticTokensLegend,
    SemanticTokensOptions, SemanticTokensServerCapabilities,
};
pub static SEMANTIC_TOKENS_CAPABILITIES: LazyLock<Option<SemanticTokensServerCapabilities>> =
    LazyLock::new(|| {
        Some(SemanticTokensServerCapabilities::SemanticTokensOptions(
            SemanticTokensOptions {
                full: Some(SemanticTokensFullOptions::Bool(true)),
                legend: SemanticTokensLegend {
                    token_types: TokenTypes::reference_ordering(),
                    ..Default::default()
                },
                ..Default::default()
            },
        ))
    });

//NOTE: I am using a macro to define this type so the order of items always stays in sync.
//The reference ordering must mach the variant ordering for the client/server to understand
//each other.
// Old Tree-sitter query.
// Eventually want to get to feature parity again.

macro_rules! tokens {
    ($( {$name:ident,  $semantic:expr})*) => {
        #[repr(u32)]
        pub enum TokenTypes {
            $( $name, )*
            Other,
        }
        impl TokenTypes {

            pub fn reference_ordering() -> Vec<SemanticTokenType> {
                vec![
                    $( $semantic, )*
                    SemanticTokenType::KEYWORD
                ]
            }
        }

    };
}

tokens! {
    {Number,       SemanticTokenType::NUMBER}
    {String,       SemanticTokenType::STRING}
    {Variable,     SemanticTokenType::VARIABLE}
    {TagName,      SemanticTokenType::METHOD}
    {Command,      SemanticTokenType::KEYWORD}
    {Comment,      SemanticTokenType::COMMENT}
    {Bang,         SemanticTokenType::KEYWORD}
    {BinOp,        SemanticTokenType::OPERATOR}
    {UnaryOpp,     SemanticTokenType::OPERATOR}
}

/// Wrapper around a Node that is known to correspond to a Token

/// `SemanticToken` but position is measure in absolute rather than relative terms
#[derive(Clone, Copy, Debug)]
pub struct AbsolutToken {
    pub start_position: Position,
    pub length: u32,
    pub token_type: u32,
    pub token_modifiers_bitset: u32,
}

impl AbsolutToken {
    pub fn to_relitive(mut tokens: Vec<Self>) -> Vec<SemanticToken> {
        // Tokens need to be in order for diff calculation.
        tokens.sort_by_key(|x| (x.start_position.line, x.start_position.character));
        // Inserting starting values.
        tokens.insert(
            0,
            AbsolutToken {
                start_position: Position {
                    line: 0,
                    character: 0,
                },
                length: 0,
                token_type: TokenTypes::Other as u32,
                token_modifiers_bitset: 0,
            },
        );
        tokens
            .array_windows()
            .map(|[previuse, current]| {
                SemanticToken {
                    delta_line: current.start_position.line - previuse.start_position.line,
                    delta_start: if current.start_position.line == previuse.start_position.line {
                        //Otherwise, calculate the diff.
                        current.start_position.character - previuse.start_position.character
                    } else {
                        //If starting a newline just use the current column.
                        current.start_position.character
                    },
                    length: current.length,
                    token_type: current.token_type,
                    token_modifiers_bitset: current.token_modifiers_bitset,
                }
            })
            .collect()
    }
}

pub fn remove_over_lapping(mut tokens: Vec<SemanticToken>) -> Vec<SemanticToken> {
    for i in 1..tokens.len() {
        // If token is to long clip it.
        // Only needed if overlapping tokes are not supported.
        if tokens[i].delta_line == 0 && tokens[i - 1].length > tokens[i].delta_start {
            tokens[i - 1].length = tokens[i].delta_start;
        }
    }
    tokens
}

impl crate::Document {
    pub fn tokens(&self) -> Vec<AbsolutToken> {
        if let Some(test_file) = self.ir().clone().into_output() {
            let index_to_position = &self.index_converter();
            let mut tokens = TokensVisitor::default();
            for line in test_file.routine.iter().map(|x| &x.1).flatten() {
                line.drive(&mut tokens);
            }

            tokens
                .tokens
                .into_iter()
                .map(|x| AbsolutToken {
                    start_position: index_to_position(x.span.start),
                    length: (x.span.end - x.span.start) as u32,
                    token_type: x.inner as u32,
                    token_modifiers_bitset: 0,
                })
                .collect()
        } else {
            vec![]
        }
    }
}

use pastey::paste;

macro_rules! token_visitor {
    ($(($type:ty,$token:expr),)*) => {
paste!{
        $(
            type [<Spanned$type>] = Spanned<$type>;
        )*
        //Commands are handled as a special case to accommodate comments.
        type SpannedCommand = Spanned<Command>;

        #[derive(Visitor, Default)]
        #[visitor(
        $(
            [<Spanned$type>],
        )*
        SpannedCommand
        )]
        struct TokensVisitor {
            tokens: Vec<Spanned<TokenTypes>>,
        }

        impl TokensVisitor {

        $(
        fn [<enter_spanned_$type:snake>](&mut self, span: &[<Spanned$type>]) {
            self.tokens.push(
                Spanned {
                    inner: $token,
                    span: span.span.clone(),
                }
            );
        }
        fn [<exit_spanned_$type:snake>](&mut self, _span: &[<Spanned$type>]) {
        }
        )*
        }
}
    };
}

impl TokensVisitor {
    fn exit_spanned_command(&mut self, _span: &SpannedCommand) {}
    fn enter_spanned_command(&mut self, span: &SpannedCommand) {
        self.tokens.push(Spanned {
            inner: if span.inner == Command::Comment {
                TokenTypes::Comment
            } else {
                TokenTypes::Command
            },
            span: span.span.clone(),
        });
    }
}
token_visitor!(
    (Write, TokenTypes::Command),
    (Tag, TokenTypes::TagName),
    (ExtrinsicFunction, TokenTypes::TagName),
    (NumberLiteral, TokenTypes::Number),
    (StringLiteral, TokenTypes::String),
    (Variable, TokenTypes::Variable),
    (Ident, TokenTypes::Variable),
);

#[cfg(test)]
mod test {
    use crate::tokens::remove_over_lapping;
    use tower_lsp::lsp_types::SemanticToken;

    #[test]
    fn de_overlap_tokens() {
        let overlapping = vec![
            SemanticToken {
                delta_line: 0,
                delta_start: 0,
                length: 5,
                token_type: 0,
                token_modifiers_bitset: 0,
            },
            //Not adjacent, not overlapping.
            SemanticToken {
                delta_line: 0,
                delta_start: 5,
                length: 10,
                token_type: 0,
                token_modifiers_bitset: 0,
            },
            //Overlapping.
            SemanticToken {
                delta_line: 0,
                delta_start: 5,
                length: 10,
                token_type: 0,
                token_modifiers_bitset: 0,
            },
            //On newline (never overlapping)
            //Mumps tokens should not overlap
            SemanticToken {
                delta_line: 1,
                delta_start: 10,
                length: 10,
                token_type: 0,
                token_modifiers_bitset: 0,
            },
        ];
        assert_eq!(
            remove_over_lapping(overlapping),
            vec![
                SemanticToken {
                    delta_line: 0,
                    delta_start: 0,
                    length: 5,
                    token_type: 0,
                    token_modifiers_bitset: 0,
                },
                //Not adjacent, not overlapping.
                SemanticToken {
                    delta_line: 0,
                    delta_start: 5,
                    // truncated to accommodate next token
                    length: 5,
                    token_type: 0,
                    token_modifiers_bitset: 0,
                },
                //Overlapping.
                SemanticToken {
                    delta_line: 0,
                    delta_start: 5,
                    length: 10,
                    token_type: 0,
                    token_modifiers_bitset: 0,
                },
                //On newline (never overlapping)
                //Mumps tokens should not overlap
                SemanticToken {
                    delta_line: 1,
                    delta_start: 10,
                    length: 10,
                    token_type: 0,
                    token_modifiers_bitset: 0,
                },
            ]
        );
    }
}
