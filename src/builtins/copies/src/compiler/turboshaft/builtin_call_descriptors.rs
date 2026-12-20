// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/builtin-call-descriptors.h

use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::StubCallMode;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    builtin_Descriptor, builtin_NonNumberToNumeric, builtin_NonNumberToNumeric_Arguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::IndexTag_0;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::operations::TSCallDescriptor;
use crate::src::objects::union::JSAnyNotNumber;
use crate::src::zone::zone::Zone;

impl builtin_Descriptor<builtin_NonNumberToNumeric> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_ea9b1(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_NonNumberToNumeric::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_NonNumberToNumeric::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_NonNumberToNumeric::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_NonNumberToNumeric::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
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
        arg: V<JSAnyNotNumber>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}
