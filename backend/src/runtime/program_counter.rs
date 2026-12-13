use crate::{
    ByteCode,
    byte_code::{JumpOffset, Location},
    runtime::StackAssembally,
};

/// Responsible for parsing assembly instruction.
/// This **is allowed** to decode partial instructions.
pub struct AssemblyDecoder<'a> {
    source: &'a [u8],
    program_counter: Location,
}
impl<'a> AssemblyDecoder<'a> {
    pub fn consume(&mut self, bytes: usize) -> &'a [u8] {
        let start = self.program_counter.0;
        self.program_counter.0 += bytes;
        let end = self.program_counter.0;
        let content = &self.source[start..end];
        assert!(
            content.len() == bytes,
            "There should be enough bytes remaining if the code was compile/decode properly"
        );
        content
    }
    pub fn consume_n<const BYTES: usize>(&mut self) -> [u8; BYTES] {
        self.consume(BYTES)
            .try_into()
            .expect("len is already checked in consume")
    }
    pub fn current_location(&self) -> Location {
        self.program_counter
    }
}

#[derive(Clone, Debug)]
pub struct ProgramCounter<'a> {
    source: &'a [StackAssembally],
    program_counter: Location,
}

impl<'a> ProgramCounter<'a> {
    pub fn new(source: &'a ByteCode) -> Self {
        Self {
            source: &source.0,
            program_counter: Location(0),
        }
    }

    pub fn has_next(&self) -> bool {
        self.program_counter.0 == self.source.len()
    }

    pub fn jump(&mut self, location: Location) {
        self.program_counter = location
    }
    pub fn jump_offset(&mut self, offset: JumpOffset) {
        self.program_counter += offset
    }

    pub fn advance_to_next_line(&mut self) {
        loop {
            if let StackAssembally::EndLine(_) = self
                .next()
                .expect("Advance to next line assumes we are in a line so their must only be an end of line. (may not apply during routine front/end material, but we this function logically should never be called then)")
            {
                break;
            };
        }
    }
    pub fn next(&mut self) -> Option<&StackAssembally> {
        let next = self.source.get(self.current_location().0);
        if next.is_some() {
            self.program_counter.0 += 1;
        }
        next
    }

    pub(crate) fn current_location(&self) -> Location {
        self.program_counter
    }
}
