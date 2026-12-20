// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/builtin-call-descriptors.h

use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::StubCallMode;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    BuiltinDescriptor, NonNumberToNumeric, NonNumberToNumericArguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::IndexTag0;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::operations::TSCallDescriptor;
use crate::src::objects::union::UnionStringBigInt;
use crate::src::zone::zone::Zone;

impl BuiltinDescriptor<NonNumberToNumeric> {
    #[inline]
    pub unsafe fn create_non_number_to_numeric(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(NonNumberToNumeric::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if NonNumberToNumeric::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            NonNumberToNumeric::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(NonNumberToNumeric::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl NonNumberToNumericArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<UnionStringBigInt>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}
