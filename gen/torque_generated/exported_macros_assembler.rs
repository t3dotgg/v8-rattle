// From gen/torque-generated/exported-macros-assembler.h

use crate::src::compiler::code_assembler::CodeAssemblerState;

pub static TorqueGeneratedExportedMacrosAssembler_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal38TorqueGeneratedExportedMacrosAssemblerE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGeneratedExportedMacrosAssembler {
    pub state_: *mut CodeAssemblerState,
}

impl TorqueGeneratedExportedMacrosAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) { (*this).state_ = state; }
}
