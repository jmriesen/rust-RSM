use std::{collections::HashMap, io::Cursor, str::FromStr, sync::RwLock};

use backend::{compile_routine, runtime::Job, Workspace};
use serde_json::Value;
use symbol_table::Ident;
use tower_lsp::lsp_types::{MessageType, Url};

use crate::{client::Client, document::Document};

// Impl to/from string
macro_rules! commands {
    ($( {$name:ident, $str_rep:expr})*) => {
        pub enum Commands {
            $( $name, )*
        }

        impl FromStr for Commands {
            type Err = ();

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Ok(match s {
                    $( $str_rep => Self::$name, )*
                    _ => return Err(()),
                })
            }
        }
        impl From<Commands> for String {
            fn from(value: Commands) -> Self {
                match value {
                    $( Commands::$name => $str_rep,)*
                }
                .to_string()
            }
        }
    };
}
commands!(
    {RunRoutine, "mumps.RunRoutine"}
);

impl Commands {
    pub async fn run(
        &self,
        client: &impl Client,
        args: Vec<Value>,
        documents: &RwLock<HashMap<Url, Document>>,
    ) -> Option<Value> {
        match self {
            Commands::RunRoutine => {
                let uri = match args.first().unwrap() {
                    Value::String(uri) => Url::parse(uri).unwrap(),
                    _ => panic!(),
                };

                let output = {
                    let documents = documents.read().unwrap();
                    let document = documents.get(&uri).unwrap();
                    let parse_result = document.ir().clone();

                    match parse_result.into_result() {
                        Ok(test_file) => {
                            let source = Workspace(HashMap::from_iter(
                                test_file.routine.iter().map(|(name, source)| {
                                    (
                                        Ident::try_from(name.as_str()).unwrap(),
                                        compile_routine(source),
                                    )
                                }),
                            ));
                            let mut job = Job::new(
                                Ident::try_from(test_file.routine[0].0.as_str()).unwrap(),
                                &source,
                            );
                            let mut output = Cursor::new(vec![]);
                            //NOTE: We don't have a good way of displaying this right now.
                            let _ = job.run(&mut output);
                            String::from_utf8(output.into_inner()).unwrap()
                        }
                        Err(errs) => {
                            format!(
                                "Could not compile {:?}",
                                errs.into_iter()
                                    .map(|x| format!("{x:?}"))
                                    .collect::<String>()
                            )
                        }
                    }
                };

                client.show_message(MessageType::INFO, output).await;
                None
            }
        }
    }
}
