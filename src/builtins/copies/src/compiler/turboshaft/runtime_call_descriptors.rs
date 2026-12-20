// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/runtime-call-descriptors.h

use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag, IndexTag0};
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::operations::TSCallDescriptor;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    BigIntUnaryOpArguments, ReThrow, ReThrowArguments, RuntimeBigIntUnaryOp, RuntimeDescriptor,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::zone::zone::Zone;

impl RuntimeDescriptor<RuntimeBigIntUnaryOp> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            RuntimeBigIntUnaryOp::FUNCTION,
            actual_argument_count as i32,
            RuntimeBigIntUnaryOp::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if RuntimeBigIntUnaryOp::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(RuntimeBigIntUnaryOp::PROPERTIES, OperatorProperty::NoThrow).to_u8()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<ReThrow> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            ReThrow::FUNCTION,
            actual_argument_count as i32,
            ReThrow::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ReThrow::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(ReThrow::PROPERTIES, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BigIntUnaryOpArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<BigInt>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl ReThrowArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}
