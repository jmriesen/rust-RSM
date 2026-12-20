use std::cmp::Ordering;

use symbol_table::SymbolTable;

use crate::{
    r#do::runtime::DoFrame,
    runtime::{Job, StackAssembally, program_counter::ProgramCounter},
};

use super::LineAsm;

impl<'a> Job<'a> {
    pub(crate) fn line_asm(
        line_info: LineAsm,
        call_stack: &mut Vec<DoFrame<'a>>,
        symbol_table: &mut SymbolTable,
    ) -> anyhow::Result<()> {
        let do_frame = call_stack.last_mut().unwrap();
        match line_info {
            LineAsm::End => (),
            LineAsm::Start(line_info) => {
                match line_info.level.cmp(&do_frame.line_level) {
                    Ordering::Less => {
                        call_stack.pop();
                        symbol_table.pop_new_frame();
                    }
                    Ordering::Equal => { /*continue*/ }
                    Ordering::Greater => {
                        do_frame.pc().advance_to_next_line();
                    }
                }
            }
        }

        Ok(())
    }
}

impl<'a> ProgramCounter<'a> {
    pub fn advance_to_next_line(&mut self) {
        loop {
            if let StackAssembally::LineAsm(LineAsm::End) = self
                .next()
                .expect("Advance to next line assumes we are in a line so their must only be an end of line. (may not apply during routine front/end material, but we this function logically should never be called then)")
            {
                break;
            };
        }
    }
}
