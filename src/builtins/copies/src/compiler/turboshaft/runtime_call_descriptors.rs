// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/runtime-call-descriptors.h

use crate::src::base::small_vector::SmallVector_OpIndex_8;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag_0, IndexTag_1};
use crate::src::compiler::turboshaft::index::{V_BigInt, V_Object, V_Smi};
use crate::src::compiler::turboshaft::operations::{EffectDimensions, OpEffects, TSCallDescriptor};
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    runtime_BigIntUnaryOp, runtime_BigIntUnaryOp_Arguments, runtime_ReThrow, runtime_ReThrow_Arguments,
};
use crate::src::copies::base::flags::{base_Flags_Flag_u32_e813d, op_and_Flags_Property_u8_ref_Property};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_BigIntUnaryOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_ReThrow {
    pub _empty: u8,
}

impl runtime_Descriptor_BigIntUnaryOp {
    // Default effects are CanCallAnything to be as safe as possible. Individual
    // RuntimeCallDescriptor can declare their own kEffects fields with narrower
    // effects if desired.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_ReThrow {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_BigIntUnaryOp {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_BigIntUnaryOp::kFunction,
            actual_argument_count as i32,
            runtime_BigIntUnaryOp::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(if runtime_BigIntUnaryOp::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_BigIntUnaryOp::kProperties, Operator::kNoThrow).to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_ReThrow {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ReThrow::kFunction,
            actual_argument_count as i32,
            runtime_ReThrow::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(if runtime_ReThrow::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_ReThrow::kProperties, Operator::kNoThrow).to_u8() != 0 {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_BigIntUnaryOp_Arguments {
    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_BigInt(
        this: *const Self,
        arg: V_BigInt,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag_1 { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Smi(
        this: *const Self,
        arg: V_Smi,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_1,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_ReThrow_Arguments {
    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V_Object,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}
