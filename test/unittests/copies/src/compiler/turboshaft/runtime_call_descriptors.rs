// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/runtime-call-descriptors.h

use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::v8_fatal;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag, IndexTag0};
use crate::src::compiler::turboshaft::index::{OpIndex, OptionalV, V};
use crate::src::compiler::turboshaft::operations::TSCallDescriptor;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    RuntimeDescriptor, ThrowTypeError, ThrowTypeErrorArguments,
};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::zone::zone::Zone;

impl RuntimeDescriptor<ThrowTypeError> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            ThrowTypeError::FUNCTION,
            actual_argument_count as i32,
            ThrowTypeError::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowTypeError::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(ThrowTypeError::PROPERTIES, OperatorProperty::NoThrow).to_u8() != 0 {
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

impl ThrowTypeErrorArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object(
        this: *const Self,
        arg: OptionalV<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        p4: IndexTag<1>,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.base.has_value(),
            v8_fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.base.has_value() {
            <SmallVector<OpIndex, 8>>::push_back(args, arg.value().base);
            Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
        } else {
            Self::collect_arguments_3(this, args, true, IndexTag::<2> { _empty: 0 });
        }
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object_2(
        this: *const Self,
        arg: OptionalV<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        p4: IndexTag<2>,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.base.has_value(),
            v8_fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.base.has_value() {
            <SmallVector<OpIndex, 8>>::push_back(args, arg.value().base);
            Self::collect_arguments_4(this, args, false, IndexTag::<3> { _empty: 0 });
        } else {
            Self::collect_arguments_4(this, args, true, IndexTag::<3> { _empty: 0 });
        }
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object_3(
        this: *const Self,
        arg: OptionalV<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        p4: IndexTag<3>,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.base.has_value(),
            v8_fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.base.has_value() {
            <SmallVector<OpIndex, 8>>::push_back(args, arg.value().base);
        }
    }
}
