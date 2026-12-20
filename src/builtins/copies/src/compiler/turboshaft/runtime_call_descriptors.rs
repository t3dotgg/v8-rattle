// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/runtime-call-descriptors.h

use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag, IndexTag_0};
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::operations::TSCallDescriptor;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    runtime_BigIntUnaryOp, runtime_BigIntUnaryOp_Arguments, runtime_Descriptor, runtime_ReThrow,
    runtime_ReThrow_Arguments,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::zone::zone::Zone;

impl runtime_Descriptor<runtime_BigIntUnaryOp> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_37677(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_BigIntUnaryOp::kFunction,
            actual_argument_count as i32,
            runtime_BigIntUnaryOp::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_BigIntUnaryOp::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_BigIntUnaryOp::kProperties, Operator::kNoThrow).base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_ReThrow> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_27b8d(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ReThrow::kFunction,
            actual_argument_count as i32,
            runtime_ReThrow::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_ReThrow::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_ReThrow::kProperties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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
        arg: V<BigInt>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_ReThrow_Arguments {
    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}
