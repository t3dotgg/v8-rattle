// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/c-linkage.cc

use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{IsFloatingPoint, MachineType};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{Signature, SignatureBuilder_8166};
use crate::src::codegen::x64::register_x64::{
    Register, XMMRegister, kReturnRegister0, kReturnRegister1, r8, r9, rcx, rdi, rdx, rsi, xmm0, xmm1, xmm2, xmm3,
    xmm4, xmm5, xmm6, xmm7,
};
use crate::src::common::globals::{kDontAdaptArgumentsSentinel, kInvalidWasmSignatureHash};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::copies::base::logging::CmpGEImpl_i32_usize;
use crate::src::sandbox::code_entrypoint_tag::kInvalidEntrypointTag;
use crate::src::zone::zone::Zone;

/// As defined in https://www.agner.org/optimize/calling_conventions.pdf,
/// Section 7, Linux and Mac place parameters in consecutive registers,
/// differentiating between GP and FP params. That's why we maintain two
/// separate counters here. This also applies to Arm systems following
/// the AAPCS and Windows on Arm.
pub unsafe fn BuildParameterLocations(
    msig: *const Signature<MachineType>,
    kFPParamRegisterCount: usize,
    kParamRegisterCount: usize,
    kFPParamRegisters: *const XMMRegister,
    kParamRegisters: *const Register,
    out_locations: *mut SignatureBuilder_8166,
) {
    let mut stack_offset: i32 = 0;
    let mut num_params: usize = 0;
    let mut num_fp_params: usize = 0;
    let mut i: usize = 0;
    while i < Signature::<MachineType>::parameter_count(msig) {
        let type_ = Signature::<MachineType>::GetParam(msig, i);
        let spill: bool = if IsFloatingPoint(type_.representation()) {
            num_fp_params >= kFPParamRegisterCount
        } else {
            num_params >= kParamRegisterCount
        };
        if spill {
            SignatureBuilder_8166::AddParam_LinkageLocation(
                out_locations,
                LinkageLocation::ForCallerFrameSlot((-1i32).wrapping_sub(stack_offset), type_),
            );
            stack_offset = stack_offset.wrapping_add(1);
        } else if IsFloatingPoint(type_.representation()) {
            SignatureBuilder_8166::AddParam_LinkageLocation(
                out_locations,
                LinkageLocation::ForRegister((*kFPParamRegisters.add(num_fp_params)).base.code() as i32, type_),
            );
            num_fp_params = num_fp_params.wrapping_add(1);
        } else {
            SignatureBuilder_8166::AddParam_LinkageLocation(
                out_locations,
                LinkageLocation::ForRegister((*kParamRegisters.add(num_params)).base.code() as i32, type_),
            );
            num_params = num_params.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}

impl Linkage {
    /// Creates a call descriptor for simplified C calls that is appropriate
    /// for the host platform. This simplified calling convention only supports
    /// integers and pointers of one word size each, i.e. no floating point,
    /// structs, pointers to members, etc.
    /// General code uses the above configuration data.
    pub unsafe fn GetSimplifiedCDescriptor(
        zone: *mut Zone,
        msig: *const Signature<MachineType>,
        mut flags: Flags<u32, u32>,
        properties: Flags<u8, u8>,
    ) -> *mut CallDescriptor {
        let mut locations = SignatureBuilder_8166::new(
            zone,
            Signature::<MachineType>::return_count(msig),
            Signature::<MachineType>::parameter_count(msig),
        );
        let _cmp = CmpGEImpl_i32_usize(2, locations.return_count_);
        rt::check!(_cmp, V8_Fatal, c"2 >= locations.return_count_");
        if locations.return_count_ > 0 {
            let kFPReturnRegister = xmm0;
            let reg: i8 = if IsFloatingPoint(Signature::<MachineType>::GetReturn(msig, 0).representation()) {
                kFPReturnRegister.base.code()
            } else {
                kReturnRegister0.base.code()
            };
            // TODO(chromium:1052746): Use the correctly sized register here (e.g. "al"
            // if the return type is kBit), so we don't have to use a hacky bitwise AND
            // elsewhere.
            SignatureBuilder_8166::AddReturn_LinkageLocation(
                &raw mut locations,
                LinkageLocation::ForRegister(reg as i32, Signature::<MachineType>::GetReturn(msig, 0)),
            );
        }
        if locations.return_count_ > 1 {
            SignatureBuilder_8166::AddReturn_LinkageLocation(
                &raw mut locations,
                LinkageLocation::ForRegister(
                    kReturnRegister1.base.code() as i32,
                    Signature::<MachineType>::GetReturn(msig, 1),
                ),
            );
        }
        let kParamRegisters: [Register; 6] = [rdi, rsi, rdx, rcx, r8, r9];
        let kParamRegisterCount = rt::len(&raw const kParamRegisters) as i32;
        let kFPParamRegisters: [XMMRegister; 8] = [xmm0, xmm1, xmm2, xmm3, xmm4, xmm5, xmm6, xmm7];
        let kFPParamRegisterCount: usize = rt::len(&raw const kFPParamRegisters);
        // Add register and/or stack parameter(s).
        BuildParameterLocations(
            msig,
            kFPParamRegisterCount,
            kParamRegisterCount as usize,
            &raw const kFPParamRegisters as *const XMMRegister,
            &raw const kParamRegisters as *const Register,
            &raw mut locations,
        );
        let kCalleeSaveRegisters = RegListBase::<Register> { regs_: 61448, _of: std::marker::PhantomData };
        let kCalleeSaveFPRegisters = RegListBase::<XMMRegister>::new();
        // The target for C calls is always an address (i.e. machine pointer).
        let target_type = MachineType::Pointer();
        let target_loc = LinkageLocation::ForAnyRegister(target_type);
        Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut flags, CallDescriptor::kNoAllocate);
        // Use kInvalidEntrypointTag since C call functions are never supposed
        // to be called indirectly through Code objects.
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // properties
        // callee-saved registers
        // callee-saved fp regs
        Zone::New_CallDescriptor(
            zone,
            CallDescriptor::kCallAddress,
            kInvalidEntrypointTag,
            target_type,
            target_loc,
            SignatureBuilder_8166::Get(&raw const locations),
            0,
            properties,
            kCalleeSaveRegisters,
            kCalleeSaveFPRegisters,
            flags,
            c"c-call".as_ptr(),
            RegListBase::<Register>::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        )
    }
}
