// From gen/torque-generated/exported-macros-assembler.h

use crate::src::compiler::code_assembler::CodeAssemblerState;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGeneratedExportedMacrosAssembler {
    pub state: *mut CodeAssemblerState,
}

impl TorqueGeneratedExportedMacrosAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) { (*this).state = state; }
}
