use std::{
    collections::{BTreeMap, HashMap},
    fmt::{Debug, Display, Formatter},
};

use symbol_table::Ident;

use crate::{ByteCode, Compile, byte_code::Location, runtime::program_counter::ProgramCounter};

pub struct Workspace(pub HashMap<Ident, CompiledRoutine>);

impl Workspace {
    pub fn routine(&self, routine: &Ident) -> Option<&CompiledRoutine> {
        self.0.get(&routine)
    }

    pub fn tag(
        &self,
        routine: &Ident,
        tag: &Option<Ident>,
    ) -> Option<(ProgramCounter<'_>, &Option<Vec<Ident>>)> {
        self.routine(routine).map(|x| x.tag(tag)).flatten()
    }
}

#[derive(Debug)]
pub struct CompiledRoutine {
    byte_code: ByteCode,
    tags: HashMap<Ident, (Location, Option<Vec<Ident>>)>,
}
#[cfg_attr(test, mutants::skip)]
impl Display for CompiledRoutine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.write(f, |_, _| Ok(()))
    }
}

impl CompiledRoutine {
    pub fn beginning_of_file(&self) -> ProgramCounter<'_> {
        ProgramCounter::new(&self.byte_code)
    }
    /// Returns position + parameter list details for the requested tag.
    /// NOTE: Follows do calling convention so None -> start of the routine.
    pub fn tag(
        &self,
        tag_name: &Option<Ident>,
    ) -> Option<(ProgramCounter<'_>, &Option<Vec<Ident>>)> {
        match tag_name {
            Some(tag) => {
                let (index, parameters) = self.tags.get(&tag)?;
                let mut pc = ProgramCounter::new(&self.byte_code);
                pc.jump(*index);
                Some((pc, parameters))
            }
            None => Some((self.beginning_of_file(), &None)),
        }
    }
    #[cfg_attr(test, mutants::skip)]
    pub(crate) fn write(
        &self,
        f: &mut Formatter<'_>,
        mut extra: impl FnMut(&mut Formatter<'_>, Location) -> std::fmt::Result,
    ) -> std::fmt::Result {
        let tags: BTreeMap<_, _> = self
            .tags
            .iter()
            .map(|(name, (location, _args))| (location, name))
            .collect();

        self.byte_code
            .write(f, |f: &mut std::fmt::Formatter<'_>, location| {
                extra(f, location)?;
                if let Some(&name) = tags.get(&location) {
                    writeln!(f, "{name:<9} ")?
                }
                Ok(())
            })?;
        Ok(())
    }
}

pub fn compile_routine(routine: &ir::Routine) -> CompiledRoutine {
    let mut byte_code = ByteCode::new();
    let mut tags = HashMap::new();
    for (i, line) in routine.iter().enumerate() {
        if let Some(tag) = &line.tag {
            let tag = &tag.inner;

            if let Some(_) = tags.insert(
                tag.name.as_str().try_into().unwrap(),
                (
                    byte_code.current_location(),
                    tag.parameters.as_ref().map(|x| {
                        x.iter()
                            .map(|x| Ident::new(x.inner.0.as_bytes()).unwrap())
                            .collect()
                    }),
                ),
            ) {
                panic!("Duplicate key");
            };
        }

        line.compile(&mut byte_code, &(i as u16));
    }
    CompiledRoutine { byte_code, tags }
}
