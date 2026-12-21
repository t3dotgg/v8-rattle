// From gen/torque-generated/exported-macros-assembler.h

use crate::src::compiler::code_assembler::CodeAssemblerState;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGeneratedExportedMacrosAssembler {
    pub state: Ptr<CodeAssemblerState>,
}

impl TorqueGeneratedExportedMacrosAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { self.m().state = state; }
}
