// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/c-linkage.cc

use std::marker::PhantomData;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{cmp_ge_impl_i32, v8_fatal};
use crate::src::base::macros::{arraysize, arraysize_2};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineType, is_floating_point};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{LocationSignature, MachineSignature, SignatureBuilder};
use crate::src::codegen::x64::register_x64::{
    R8, R9, RCX, RDI, RDX, RETURN_REGISTER0, RETURN_REGISTER1, RSI, Register, XMM0, XMM1, XMM2, XMM3, XMM4, XMM5, XMM6,
    XMM7, XMMRegister,
};
use crate::src::common::globals::{INVALID_WASM_SIGNATURE_HASH, kDontAdaptArgumentsSentinel};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, CallDescriptorKind, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::sandbox::code_entrypoint_tag::INVALID_ENTRYPOINT_TAG;
use crate::src::zone::zone::Zone;

/// As defined in https://www.agner.org/optimize/calling_conventions.pdf,
/// Section 7, Linux and Mac place parameters in consecutive registers,
/// differentiating between GP and FP params. That's why we maintain two
/// separate counters here. This also applies to Arm systems following
/// the AAPCS and Windows on Arm.
pub unsafe fn build_parameter_locations(
    msig: *const MachineSignature,
    fp_param_register_count: usize,
    param_register_count: usize,
    fp_param_registers: *const XMMRegister,
    param_registers: *const Register,
    out_locations: *mut SignatureBuilder<LocationSignature, LinkageLocation>,
) {
    let mut stack_offset: i32 = 0;
    let mut num_params: usize = 0;
    let mut num_fp_params: usize = 0;
    let mut i: usize = 0;
    while i < MachineSignature::parameter_count(msig) {
        let type_ = MachineSignature::get_param(msig, i);
        let spill: bool = if is_floating_point(type_.representation()) {
            num_fp_params >= fp_param_register_count
        } else {
            num_params >= param_register_count
        };
        if spill {
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                out_locations,
                LinkageLocation::for_caller_frame_slot(-1 - stack_offset, type_),
            );
            stack_offset = stack_offset.wrapping_add(1);
        } else if is_floating_point(type_.representation()) {
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                out_locations,
                LinkageLocation::for_register((*fp_param_registers.add(num_fp_params)).base.code() as i32, type_),
            );
            num_fp_params = num_fp_params.wrapping_add(1);
        } else {
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                out_locations,
                LinkageLocation::for_register((*param_registers.add(num_params)).base.code() as i32, type_),
            );
            num_params = num_params.wrapping_add(1);
        }
        i += 1;
    }
}

impl Linkage {
    /// Creates a call descriptor for simplified C calls that is appropriate
    /// for the host platform. This simplified calling convention only supports
    /// integers and pointers of one word size each, i.e. no floating point,
    /// structs, pointers to members, etc.
    /// General code uses the above configuration data.
    pub unsafe fn get_simplified_c_descriptor(
        zone: *mut Zone,
        msig: *const MachineSignature,
        mut flags: Flags<CallDescriptorFlag, u32>,
        properties: Flags<OperatorProperty, u8>,
    ) -> *mut CallDescriptor {
        rt::dcheck!(properties.eq_2(OperatorProperty::NoThrow) || properties.eq_2(OperatorProperty::Pure));
        // DCHECK_LE(msig->parameter_count(), static_cast<size_t>(kMaxCParameters));
        let mut locations = SignatureBuilder::<LocationSignature, LinkageLocation>::new(
            zone,
            MachineSignature::return_count(msig),
            MachineSignature::parameter_count(msig),
        );
        let _cmp = cmp_ge_impl_i32(2, locations.return_count);
        rt::check!(_cmp, v8_fatal, c"2 >= locations.return_count_");
        if locations.return_count > 0 {
            let fp_return_register = XMM0;
            let reg: i8 = if is_floating_point(MachineSignature::get_return(msig, 0).representation()) {
                fp_return_register.base.code()
            } else {
                RETURN_REGISTER0.base.code()
            };
            // TODO(chromium:1052746): Use the correctly sized register here (e.g. "al"
            // if the return type is Bit), so we don't have to use a hacky bitwise AND
            // elsewhere.
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
                &raw mut locations,
                LinkageLocation::for_register(reg as i32, MachineSignature::get_return(msig, 0)),
            );
        }
        if locations.return_count > 1 {
            // DCHECK(!is_floating_point(msig->get_return(0).representation()));
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
                &raw mut locations,
                LinkageLocation::for_register(
                    RETURN_REGISTER1.base.code() as i32,
                    MachineSignature::get_return(msig, 1),
                ),
            );
        }
        let param_registers: [Register; 6] = [RDI, RSI, RDX, RCX, R8, R9];
        let param_register_count = arraysize_2!(param_registers);
        let fp_param_registers: [XMMRegister; 8] = [XMM0, XMM1, XMM2, XMM3, XMM4, XMM5, XMM6, XMM7];
        let fp_param_register_count: usize = arraysize!(fp_param_registers);
        // Add register and/or stack parameter(s).
        build_parameter_locations(
            msig,
            fp_param_register_count,
            param_register_count as usize,
            &raw const fp_param_registers as *const XMMRegister,
            &raw const param_registers as *const Register,
            &raw mut locations,
        );
        let callee_save_registers = RegListBase::<Register> { regs: 61448, _of: PhantomData };
        let callee_save_fp_registers = RegListBase::<XMMRegister>::new();
        // The target for C calls is always an address (i.e. machine pointer).
        let target_type = MachineType::Pointer();
        let target_loc = LinkageLocation::for_any_register(target_type);
        Flags::bitor_assign(&raw mut flags, CallDescriptorFlag::NoAllocate);
        // Use INVALID_ENTRYPOINT_TAG since C call functions are never supposed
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
        Zone::make_call_descriptor_2(
            zone,
            CallDescriptorKind::CallAddress,
            INVALID_ENTRYPOINT_TAG,
            target_type,
            target_loc,
            SignatureBuilder::get(&raw const locations),
            0,
            properties,
            callee_save_registers,
            callee_save_fp_registers,
            flags,
            c"c-call".as_ptr(),
            RegListBase::new(),
            0,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }
}
