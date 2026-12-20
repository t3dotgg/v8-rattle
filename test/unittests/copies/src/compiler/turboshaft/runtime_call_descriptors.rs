// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/runtime-call-descriptors.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_OpIndex_8;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag_0, IndexTag_1, IndexTag_2, IndexTag_3};
use crate::src::compiler::turboshaft::index::V_Smi;
use crate::src::compiler::turboshaft::operations::{EffectDimensions, OpEffects, TSCallDescriptor};
use crate::src::compiler::turboshaft::runtime_call_descriptors::{runtime_ThrowTypeError, runtime_ThrowTypeError_Arguments};
use crate::src::copies::base::flags::{base_Flags_Flag_u32_e813d, op_and_Flags_Property_u8_ref_Property};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::src::compiler::turboshaft::index::OptionalV_Object;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_ThrowTypeError {
    pub _empty: u8,
}

impl runtime_Descriptor_ThrowTypeError {
    // Default effects are CanCallAnything to be as safe as possible. Individual
    // RuntimeCallDescriptor can declare their own kEffects fields with narrower
    // effects if desired.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowTypeError::kFunction,
            actual_argument_count as i32,
            runtime_ThrowTypeError::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(if runtime_ThrowTypeError::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_ThrowTypeError::kProperties, Operator::kNoThrow).to_u8()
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

impl runtime_ThrowTypeError_Arguments {
    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Smi(
        this: *const Self,
        arg: V_Smi,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag_1 { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_OptionalV_Object(
        this: *const Self,
        arg: OptionalV_Object,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        p4: IndexTag_1,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.base.has_value(),
            V8_Fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.base.has_value() {
            SmallVector_OpIndex_8::push_back(args, arg.value().base);
            Self::CollectArguments_IndexTag_2(this, args, false, IndexTag_2 { _empty: 0 });
        } else {
            Self::CollectArguments_IndexTag_2(this, args, true, IndexTag_2 { _empty: 0 });
        }
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_OptionalV_Object_IndexTag_2(
        this: *const Self,
        arg: OptionalV_Object,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        p4: IndexTag_2,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.base.has_value(),
            V8_Fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.base.has_value() {
            SmallVector_OpIndex_8::push_back(args, arg.value().base);
            Self::CollectArguments_IndexTag_3(this, args, false, IndexTag_3 { _empty: 0 });
        } else {
            Self::CollectArguments_IndexTag_3(this, args, true, IndexTag_3 { _empty: 0 });
        }
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_OptionalV_Object_IndexTag_3(
        this: *const Self,
        arg: OptionalV_Object,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        p4: IndexTag_3,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.base.has_value(),
            V8_Fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.base.has_value() {
            SmallVector_OpIndex_8::push_back(args, arg.value().base);
        }
    }
}
