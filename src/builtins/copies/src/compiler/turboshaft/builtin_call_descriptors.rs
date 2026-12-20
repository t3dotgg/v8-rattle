// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/builtin-call-descriptors.h

use crate::src::base::small_vector::SmallVector_OpIndex_8;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::src::compiler::turboshaft::index::V_JSAnyNotNumber;
use crate::src::common::globals::StubCallMode;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    builtin_NonNumberToNumeric, builtin_NonNumberToNumeric_Arguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::IndexTag_0;
use crate::src::compiler::turboshaft::operations::TSCallDescriptor;
use crate::src::copies::base::flags::{base_Flags_Flag_u32_e813d, op_and_Flags_Property_u8_ref_Property};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Descriptor_NonNumberToNumeric {
    pub _empty: u8,
}

impl builtin_Descriptor_NonNumberToNumeric {
    #[inline]
    pub unsafe fn Create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_NonNumberToNumeric::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            base_Flags_Flag_u32_e813d::new_Flag(
                if builtin_NonNumberToNumeric::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            builtin_NonNumberToNumeric::kProperties,
            call_mode,
        );
        let can_throw: bool =
            op_and_Flags_Property_u8_ref_Property(builtin_NonNumberToNumeric::kProperties, Operator::kNoThrow)
                .op_lnot();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw { CanThrow::new(true) } else { CanThrow::new(false) },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_NonNumberToNumeric_Arguments {
    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_JSAnyNotNumber(
        this: *const Self,
        arg: V_JSAnyNotNumber,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}
