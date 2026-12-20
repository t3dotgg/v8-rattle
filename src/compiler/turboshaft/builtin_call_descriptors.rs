// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/builtin-call-descriptors.h

use crate::builtin_definitions::builtin;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::common::globals::StubCallMode;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{HasEffects, HasEffects_2, HasEffects_5};
use crate::src::compiler::turboshaft::call_descriptors_util::{CollectArguments, IndexTag, IndexTag0};
use crate::src::compiler::turboshaft::index::{Float64, OpIndex, V, Word32, Word64};
use crate::src::compiler::turboshaft::operations::{EffectDimensions, OpEffects, TSCallDescriptor};
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{Number, Union, UnionBooleanSmi};
use crate::src::wasm::turboshaft_graph_interface;
use crate::src::wasm::turboshaft_graph_interface::HasEffects_3;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::zone::zone::Zone;
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::JSAnyNotNumber;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDescriptor<Derived> {
    pub _empty: u8,
    pub _of: PhantomData<Derived>,
}

impl<Derived: Copy> BuiltinDescriptor<Derived> {
    #[inline]
    pub unsafe fn create<const N: i32, const M: bool>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor
    where
        Derived: HasProperties_2,
    {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(N);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if M && caller_can_deopt {
                CallDescriptorFlag::NeedsFrameState
            } else {
                CallDescriptorFlag::NoFlags
            }),
            <Derived as HasProperties_2>::value(),
            call_mode,
        );
        let can_throw = bitand_4(<Derived as HasProperties_2>::value(), OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw { CanThrow::new(true) } else { CanThrow::new(false) },
            lazy_deopt_on_throw,
            zone,
            ptr::null(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckTurbofanType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckTurbofanTypeArguments {
    pub value: V<Object>,
    pub expected_type: V<TurbofanType>,
    pub node_id: V<Smi>,
}

impl CheckTurbofanTypeArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).value, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_turbofan_type(this, (*this).expected_type, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_turbofan_type(
        this: *const Self,
        arg: V<TurbofanType>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_smi(this, (*this).node_id, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl CheckTurbofanType {
    pub const FUNCTION: Builtin = builtin::CheckTurbofanType;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCheckMaglevType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMaglevTypeArguments {
    pub object: V<Object>,
    pub type_: V<Smi>,
}

impl CheckMaglevTypeArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_smi(this, (*this).type_, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinCheckMaglevType {
    pub const FUNCTION: Builtin = builtin::CheckMaglevType;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAdd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDivide {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinExponentiate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThan {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThan {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinModulus {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMultiply {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeft {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRight {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogical {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSubtract {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_2 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_3 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_4 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_5 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_6 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_7 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_8 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_9 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_10 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_11 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_12 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_13 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_14 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_15 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_16 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_17 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_18 {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl AddArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_2 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_3 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_4 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_5 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_6 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_7 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_8 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_9 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_10 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_11 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_12 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_13 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_14 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_15 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_16 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_17 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl AddArguments_18 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinAdd {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Add;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BitwiseAnd {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::BitwiseAnd;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BitwiseOr {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::BitwiseOr;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BitwiseXor {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::BitwiseXor;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BuiltinDivide {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Divide;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BuiltinEqual {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Equal;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BuiltinExponentiate {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Exponentiate;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl GreaterThan {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::GreaterThan;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl GreaterThanOrEqual {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::GreaterThanOrEqual;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl LessThan {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::LessThan;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl LessThanOrEqual {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::LessThanOrEqual;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BuiltinModulus {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Modulus;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BuiltinMultiply {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Multiply;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl ShiftLeft {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::ShiftLeft;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl ShiftRight {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::ShiftRight;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl ShiftRightLogical {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::ShiftRightLogical;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl StrictEqual {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::StrictEqual;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BuiltinSubtract {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Subtract;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDecrement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinIncrement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinNegate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotArguments {
    pub input: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotArguments_2 {
    pub input: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotArguments_3 {
    pub input: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotArguments_4 {
    pub input: V<Object>,
}

impl BitwiseNotArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BitwiseNotArguments_2 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BitwiseNotArguments_3 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BitwiseNotArguments_4 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BitwiseNot {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::BitwiseNot;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BuiltinDecrement {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Decrement;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BuiltinIncrement {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Increment;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

impl BuiltinNegate {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Negate;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachContextCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachContextCellArguments {
    pub the_context: V<Context>,
    pub new_value: V<Object>,
    pub i: V<Word64>,
}

impl DetachContextCellArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).the_context, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Context>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_object(this, (*this).new_value, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_word64(this, (*this).i, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word64(
        this: *const Self,
        arg: V<Word64>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl DetachContextCell {
    pub const FUNCTION: Builtin = builtin::DetachContextCell;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 7 },
        consumes: EffectDimensions { bits: 77 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberArguments {
    pub input: V<Object>,
}

impl ToNumberArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl ToNumber {
    pub const FUNCTION: Builtin = builtin::ToNumber;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumeric {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericArguments {
    pub input: V<Object>,
}

impl ToNumericArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl ToNumeric {
    pub const FUNCTION: Builtin = builtin::ToNumeric;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonNumberToNumeric {
    pub _empty: u8,
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonNumberToNumericArguments {
    pub input: V<JSAnyNotNumber>,
}

#[cfg(feature = "builtins")]
impl NonNumberToNumericArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }
}

impl NonNumberToNumeric {
    pub const FUNCTION: Builtin = builtin::NonNumberToNumeric;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyFastSmiOrObjectElements {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyFastSmiOrObjectElementsArguments {
    pub object: V<Object>,
}

impl CopyFastSmiOrObjectElementsArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl CopyFastSmiOrObjectElements {
    pub const FUNCTION: Builtin = builtin::CopyFastSmiOrObjectElements;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashEntry<const B: i32> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashEntryArguments<const B: i32> {
    pub table: V<Object>,
    pub key: V<Object>,
}

impl<const B: i32> FindOrderedHashEntryArguments<B> {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).table, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).key, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl FindOrderedHashEntry<{ builtin::FindOrderedHashMapEntry }> {
    pub const FUNCTION_FIND_ORDERED_HASH_MAP_ENTRY: Builtin = builtin::FindOrderedHashMapEntry;
}

impl FindOrderedHashEntry<{ builtin::FindOrderedHashSetEntry }> {
    pub const FUNCTION_FIND_ORDERED_HASH_SET_ENTRY: Builtin = builtin::FindOrderedHashSetEntry;
}

pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

pub const FIND_ORDERED_HASH_ENTRY_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 96, _of: PhantomData };

/// Looking up a string key can internalize it in place into a ThinString.
pub const FIND_ORDERED_HASH_ENTRY_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 23 },
    consumes: EffectDimensions { bits: 109 },
    bits: 7,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapLookupHashIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapLookupHashIndexArguments {
    pub table: V<EphemeronHashTable>,
    pub key: V<Object>,
}

impl WeakMapLookupHashIndexArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).table, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<EphemeronHashTable>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_object(this, (*this).key, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl WeakMapLookupHashIndex {
    pub const FUNCTION: Builtin = builtin::WeakMapLookupHashIndex;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowFastElements<const B: i32> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowFastElementsArguments<const B: i32> {
    pub object: V<Object>,
    pub size: V<Smi>,
}

impl<const B: i32> GrowFastElementsArguments<B> {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_smi(this, (*this).size, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl GrowFastElements<{ builtin::GrowFastDoubleElements }> {
    pub const FUNCTION_GROW_FAST_DOUBLE_ELEMENTS: Builtin = builtin::GrowFastDoubleElements;
}

impl GrowFastElements<{ builtin::GrowFastSmiOrObjectElements }> {
    pub const FUNCTION_GROW_FAST_SMI_OR_OBJECT_ELEMENTS: Builtin = builtin::GrowFastSmiOrObjectElements;
}

pub const GROW_FAST_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT: bool = false;

pub const GROW_FAST_ELEMENTS_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

pub const GROW_FAST_ELEMENTS_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 31 },
    consumes: EffectDimensions { bits: 111 },
    bits: 7,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewArgumentsElements<const B: i32> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewArgumentsElementsArguments<const B: i32> {
    pub frame: V<Word64>,
    pub formal_parameter_count: V<Word64>,
    pub arguments_count: V<Smi>,
}

impl<const B: i32> NewArgumentsElementsArguments<B> {
    /// TODO(nicohartmann@): First argument should be replaced by a proper
    /// RawPtr.
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        // TODO(nicohartmann@): First argument should be replaced by a proper
        // RawPtr.
        Self::collect_arguments_impl(this, (*this).frame, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Word64>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        // TODO(nicohartmann@): First argument should be replaced by a proper
        // RawPtr.
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).formal_parameter_count, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Word64>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_smi(this, (*this).arguments_count, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl NewArgumentsElements<{ builtin::NewRestArgumentsElements }> {
    pub const FUNCTION_NEW_REST_ARGUMENTS_ELEMENTS: Builtin = builtin::NewRestArgumentsElements;
}

impl NewArgumentsElements<{ builtin::NewSloppyArgumentsElements }> {
    pub const FUNCTION_NEW_SLOPPY_ARGUMENTS_ELEMENTS: Builtin = builtin::NewSloppyArgumentsElements;
}

impl NewArgumentsElements<{ builtin::NewStrictArgumentsElements }> {
    pub const FUNCTION_NEW_STRICT_ARGUMENTS_ELEMENTS: Builtin = builtin::NewStrictArgumentsElements;
}

pub const NEW_ARGUMENTS_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT: bool = false;

pub const NEW_ARGUMENTS_ELEMENTS_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

pub const NEW_ARGUMENTS_ELEMENTS_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 16 },
    consumes: EffectDimensions { bits: 96 },
    bits: 3,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinInt32ToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32ToStringArguments {
    pub input: V<Word32>,
}

impl Int32ToStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Word32>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinInt32ToString {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Int32ToString;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFloat64ToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64ToStringArguments {
    pub input: V<Float64>,
}

impl Float64ToStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Float64>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinFloat64ToString {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Float64ToString;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSmiToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiToStringArguments {
    pub input: V<Smi>,
}

impl SmiToStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinSmiToString {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::SmiToString;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinNumberToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberToStringArguments {
    pub input: V<Number>,
}

impl NumberToStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Number>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinNumberToString {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::NumberToString;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringArguments {
    pub o: V<Object>,
}

impl ToStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).o, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinToString {
    pub const FUNCTION: Builtin = builtin::ToString;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainPrimitiveToNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainPrimitiveToNumberArguments {
    pub input: V<UnionBooleanSmi>,
}

impl PlainPrimitiveToNumberArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<UnionBooleanSmi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl PlainPrimitiveToNumber {
    pub const FUNCTION: Builtin = builtin::PlainPrimitiveToNumber;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueArguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl SameValueArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl SameValue {
    pub const FUNCTION: Builtin = builtin::SameValue;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueNumbersOnly {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueNumbersOnlyArguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl SameValueNumbersOnlyArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl SameValueNumbersOnly {
    pub const FUNCTION: Builtin = builtin::SameValueNumbersOnly;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddNoMapCheck {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddNoMapCheckArguments {
    pub left: V<String>,
    pub right: V<String>,
}

impl StringAddNoMapCheckArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl StringAddNoMapCheck {
    pub const FUNCTION: Builtin = builtin::StringAdd_NoMapCheck;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: PhantomData };

    /// This will only write in a fresh object, so the writes are not visible
    /// from Turboshaft, and can_allocate is enough.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEqualArguments {
    pub left: V<String>,
    pub right: V<String>,
    pub length: V<Word64>,
}

impl StringEqualArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_word64(this, (*this).length, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word64(
        this: *const Self,
        arg: V<Word64>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinStringEqual {
    pub const FUNCTION: Builtin = builtin::StringEqual;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    /// If the strings aren't flat, StringEqual could flatten them, which will
    /// allocate new strings.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCodePointAt {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCodePointAtArguments {
    pub receiver: V<String>,
    pub position: V<Word64>,
}

impl StringFromCodePointAtArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).receiver, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_word64(this, (*this).position, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word64(
        this: *const Self,
        arg: V<Word64>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl StringFromCodePointAt {
    pub const FUNCTION: Builtin = builtin::StringFromCodePointAt;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringIndexOf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIndexOfArguments {
    pub s: V<String>,
    pub search_string: V<String>,
    pub start: V<Smi>,
}

impl StringIndexOfArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).s, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).search_string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_smi(this, (*this).start, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinStringIndexOf {
    pub const FUNCTION: Builtin = builtin::StringIndexOf;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    /// StringIndexOf does a ToString on the receiver, which can allocate a new
    /// string.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringComparison<const B: i32> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringComparisonArguments<const B: i32> {
    pub left: V<String>,
    pub right: V<String>,
}

impl<const B: i32> StringComparisonArguments<B> {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinStringComparison<{ builtin::StringLessThan }> {
    pub const FUNCTION_STRING_LESS_THAN: Builtin = builtin::StringLessThan;
}

impl BuiltinStringComparison<{ builtin::StringLessThanOrEqual }> {
    pub const FUNCTION_STRING_LESS_THAN_OR_EQUAL: Builtin = builtin::StringLessThanOrEqual;
}

pub const STRING_COMPARISON_CAN_TRIGGER_LAZY_DEOPT: bool = false;

pub const STRING_COMPARISON_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

pub const STRING_COMPARISON_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 19 },
    consumes: EffectDimensions { bits: 108 },
    bits: 2,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringSubstring {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSubstringArguments {
    pub string: V<String>,
    pub from: V<Word64>,
    pub to: V<Word64>,
}

impl StringSubstringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_word64(this, (*this).from, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word64(
        this: *const Self,
        arg: V<Word64>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_word64_2(this, (*this).to, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word64_2(
        this: *const Self,
        arg: V<Word64>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinStringSubstring {
    pub const FUNCTION: Builtin = builtin::StringSubstring;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToLowerCaseIntl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToLowerCaseIntlArguments {
    pub string: V<String>,
}

impl StringToLowerCaseIntlArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl StringToLowerCaseIntl {
    pub const FUNCTION: Builtin = builtin::StringToLowerCaseIntl;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 28, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFastLocaleCompare {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFastLocaleCompareArguments {
    pub locale_compare_fn: V<JSFunction>,
    pub left: V<Object>,
    pub right: V<Object>,
    pub locales: V<Union<String, Undefined>>,
}

impl StringFastLocaleCompareArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).locale_compare_fn, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<JSFunction>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_object_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_4(this, args, false, IndexTag::<3> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_4(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        Self::collect_arguments_impl_string(this, (*this).locales, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_string(
        this: *const Self,
        arg: V<Union<String, Undefined>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<3>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl StringFastLocaleCompare {
    pub const FUNCTION: Builtin = builtin::StringFastLocaleCompare;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    /// The bailout calls back into JS via String.prototype.localeCompare, so
    /// worst-case effects.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToNumberArguments {
    pub input: V<String>,
}

impl StringToNumberArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl StringToNumber {
    pub const FUNCTION: Builtin = builtin::StringToNumber;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinToBoolean {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanArguments {
    pub input: V<Object>,
}

impl ToBooleanArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinToBoolean {
    pub const FUNCTION: Builtin = builtin::ToBoolean;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinToObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToObjectArguments {
    pub input: V<Object>,
}

impl ToObjectArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinToObject {
    pub const FUNCTION: Builtin = builtin::ToObject;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCreateFunctionContext<const B: i32> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateFunctionContextArguments<const B: i32> {
    pub scope_info: V<ScopeInfo>,
    pub slots: V<Word32>,
}

impl<const B: i32> CreateFunctionContextArguments<B> {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).scope_info, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<ScopeInfo>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_word32(this, (*this).slots, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word32(
        this: *const Self,
        arg: V<Word32>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinCreateFunctionContext<{ builtin::FastNewFunctionContextEval }> {
    pub const FUNCTION_FAST_NEW_FUNCTION_CONTEXT_EVAL: Builtin = builtin::FastNewFunctionContextEval;
}

impl BuiltinCreateFunctionContext<{ builtin::FastNewFunctionContextFunction }> {
    pub const FUNCTION_FAST_NEW_FUNCTION_CONTEXT_FUNCTION: Builtin = builtin::FastNewFunctionContextFunction;
}

pub const CREATE_FUNCTION_CONTEXT_CAN_TRIGGER_LAZY_DEOPT: bool = true;

pub const CREATE_FUNCTION_CONTEXT_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

pub const CREATE_FUNCTION_CONTEXT_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 19 },
    consumes: EffectDimensions { bits: 108 },
    bits: 3,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewClosureArguments {
    pub shared_function_info: V<SharedFunctionInfo>,
    pub feedback_cell: V<FeedbackCell>,
}

impl FastNewClosureArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).shared_function_info, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<SharedFunctionInfo>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_feedback_cell(this, (*this).feedback_cell, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_feedback_cell(
        this: *const Self,
        arg: V<FeedbackCell>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl FastNewClosure {
    pub const FUNCTION: Builtin = builtin::FastNewClosure;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 112, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinTypeof {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeofArguments {
    pub object: V<Object>,
}

impl TypeofArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinTypeof {
    pub const FUNCTION: Builtin = builtin::Typeof;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeAssertionFailed {
    pub _empty: u8,
}

impl WasmTypeAssertionFailed {
    pub const FUNCTION: Builtin = builtin::WasmTypeAssertionFailed;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 0 },
        consumes: EffectDimensions { bits: 64 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRefFunc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRefFuncArguments {
    pub wasm_instance: V<WasmTrustedInstanceData>,
    pub function_index: V<Word32>,
}

impl WasmRefFuncArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).wasm_instance, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<WasmTrustedInstanceData>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_word32(this, (*this).function_index, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word32(
        this: *const Self,
        arg: V<Word32>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl WasmRefFunc {
    pub const FUNCTION: Builtin = builtin::WasmRefFunc;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoThrow as u8, _of: PhantomData };

    /// TODO(nicohartmann@): Use more precise effects.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinLoadIC {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICArguments {
    pub object: V<Object>,
    pub name: V<Name>,
    pub slot: V<Object>,
    pub vector: V<HeapObject>,
}

impl LoadICArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_name(this, (*this).name, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_name(
        this: *const Self,
        arg: V<Name>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).slot, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_4(this, args, false, IndexTag::<3> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_4(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        Self::collect_arguments_impl_heap_object(this, (*this).vector, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_heap_object(
        this: *const Self,
        arg: V<HeapObject>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<3>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl BuiltinLoadIC {
    pub const FUNCTION: Builtin = builtin::LoadIC;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadSuperIC {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadSuperICArguments {
    pub receiver: V<Object>,
    pub lookup_start_object: V<Object>,
    pub name: V<Name>,
    pub slot: V<Object>,
    pub vector: V<HeapObject>,
}

impl LoadSuperICArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).receiver, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).lookup_start_object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_name(this, (*this).name, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_name(
        this: *const Self,
        arg: V<Name>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_4(this, args, false, IndexTag::<3> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_4(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        Self::collect_arguments_impl_3(this, (*this).slot, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_3(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<3>,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_5(this, args, false, IndexTag::<4> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_5(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<4>,
    ) {
        Self::collect_arguments_impl_heap_object(this, (*this).vector, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_heap_object(
        this: *const Self,
        arg: V<HeapObject>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<4>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl LoadSuperIC {
    pub const FUNCTION: Builtin = builtin::LoadSuperIC;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

pub trait HasProperties_2: Sized {
    unsafe fn value() -> Flags<OperatorProperty, u8>;
}

rt::forward!(CheckTurbofanTypeArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(CheckTurbofanType as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(CheckTurbofanType as HasEffects_5: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(CheckMaglevTypeArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinCheckMaglevType as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BuiltinCheckMaglevType as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(AddArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinAdd as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinAdd as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_2 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BitwiseAnd as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BitwiseAnd as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_3 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BitwiseOr as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BitwiseOr as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_4 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BitwiseXor as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BitwiseXor as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_5 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinDivide as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinDivide as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_6 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinEqual as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinEqual as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_7 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinExponentiate as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinExponentiate as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_8 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(GreaterThan as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(GreaterThan as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_9 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(GreaterThanOrEqual as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(GreaterThanOrEqual as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_10 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(LessThan as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(LessThan as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_11 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(LessThanOrEqual as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(LessThanOrEqual as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_12 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinModulus as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinModulus as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_13 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinMultiply as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinMultiply as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_14 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(ShiftLeft as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(ShiftLeft as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_15 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(ShiftRight as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(ShiftRight as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_16 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(ShiftRightLogical as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(ShiftRightLogical as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_17 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(StrictEqual as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(StrictEqual as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(AddArguments_18 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinSubtract as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinSubtract as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BitwiseNotArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BitwiseNot as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BitwiseNot as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BitwiseNotArguments_2 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinDecrement as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinDecrement as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BitwiseNotArguments_3 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinIncrement as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinIncrement as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BitwiseNotArguments_4 as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinNegate as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinNegate as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(DetachContextCellArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(DetachContextCell as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ToNumberArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(ToNumber as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ToNumber as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(ToNumericArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(ToNumeric as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ToNumeric as HasEffects: value() -> OpEffects = const Self::EFFECTS);
#[cfg(feature = "builtins")]
rt::forward!(NonNumberToNumericArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(NonNumberToNumeric as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(NonNumberToNumeric as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(CopyFastSmiOrObjectElementsArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(CopyFastSmiOrObjectElements as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(CopyFastSmiOrObjectElements as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);

impl<const B: i32> CollectArguments for FindOrderedHashEntryArguments<B> {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        FindOrderedHashEntryArguments::<B>::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

rt::forward!(FindOrderedHashEntry<{ builtin::FindOrderedHashMapEntry }> as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const FIND_ORDERED_HASH_ENTRY_PROPERTIES);
rt::forward!(FindOrderedHashEntry<{ builtin::FindOrderedHashSetEntry }> as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const FIND_ORDERED_HASH_ENTRY_PROPERTIES);
rt::forward!(FindOrderedHashEntry<{ builtin::FindOrderedHashMapEntry }> as HasEffects_5: value() -> OpEffects = const FIND_ORDERED_HASH_ENTRY_EFFECTS);
rt::forward!(FindOrderedHashEntry<{ builtin::FindOrderedHashSetEntry }> as HasEffects_5: value() -> OpEffects = const FIND_ORDERED_HASH_ENTRY_EFFECTS);
rt::forward!(WeakMapLookupHashIndexArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(WeakMapLookupHashIndex as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WeakMapLookupHashIndex as HasEffects_5: value() -> OpEffects = const Self::EFFECTS);

impl<const B: i32> CollectArguments for GrowFastElementsArguments<B> {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        GrowFastElementsArguments::<B>::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

rt::forward!(GrowFastElements<{ builtin::GrowFastDoubleElements }> as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const GROW_FAST_ELEMENTS_PROPERTIES);
rt::forward!(GrowFastElements<{ builtin::GrowFastSmiOrObjectElements }> as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const GROW_FAST_ELEMENTS_PROPERTIES);
rt::forward!(GrowFastElements<{ builtin::GrowFastDoubleElements }> as HasEffects_2: value() -> OpEffects = const GROW_FAST_ELEMENTS_EFFECTS);
rt::forward!(GrowFastElements<{ builtin::GrowFastSmiOrObjectElements }> as HasEffects_2: value() -> OpEffects = const GROW_FAST_ELEMENTS_EFFECTS);

impl<const B: i32> CollectArguments for NewArgumentsElementsArguments<B> {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        NewArgumentsElementsArguments::<B>::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

rt::forward!(NewArgumentsElements<{ builtin::NewRestArgumentsElements }> as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const NEW_ARGUMENTS_ELEMENTS_PROPERTIES);
rt::forward!(NewArgumentsElements<{ builtin::NewSloppyArgumentsElements }> as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const NEW_ARGUMENTS_ELEMENTS_PROPERTIES);
rt::forward!(NewArgumentsElements<{ builtin::NewStrictArgumentsElements }> as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const NEW_ARGUMENTS_ELEMENTS_PROPERTIES);
rt::forward!(NewArgumentsElements<{ builtin::NewRestArgumentsElements }> as HasEffects_2: value() -> OpEffects = const NEW_ARGUMENTS_ELEMENTS_EFFECTS);
rt::forward!(NewArgumentsElements<{ builtin::NewSloppyArgumentsElements }> as HasEffects_2: value() -> OpEffects = const NEW_ARGUMENTS_ELEMENTS_EFFECTS);
rt::forward!(NewArgumentsElements<{ builtin::NewStrictArgumentsElements }> as HasEffects_2: value() -> OpEffects = const NEW_ARGUMENTS_ELEMENTS_EFFECTS);
rt::forward!(Int32ToStringArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinInt32ToString as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinInt32ToString as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(Float64ToStringArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinFloat64ToString as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinFloat64ToString as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(SmiToStringArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinSmiToString as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinSmiToString as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(NumberToStringArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinNumberToString as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(BuiltinNumberToString as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ToStringArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinToString as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BuiltinToString as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(PlainPrimitiveToNumberArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(PlainPrimitiveToNumber as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(PlainPrimitiveToNumber as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(SameValueArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(SameValue as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(SameValue as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(SameValueNumbersOnlyArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(SameValueNumbersOnly as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(SameValueNumbersOnly as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(StringAddNoMapCheckArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(StringAddNoMapCheck as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(StringAddNoMapCheck as HasEffects_5: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(StringEqualArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinStringEqual as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BuiltinStringEqual as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(StringFromCodePointAtArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(StringFromCodePointAt as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(StringFromCodePointAt as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(StringIndexOfArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinStringIndexOf as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BuiltinStringIndexOf as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);

impl<const B: i32> CollectArguments for StringComparisonArguments<B> {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringComparisonArguments::<B>::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

rt::forward!(BuiltinStringComparison<{ builtin::StringLessThan }> as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const STRING_COMPARISON_PROPERTIES);
rt::forward!(BuiltinStringComparison<{ builtin::StringLessThanOrEqual }> as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const STRING_COMPARISON_PROPERTIES);
rt::forward!(BuiltinStringComparison<{ builtin::StringLessThan }> as HasEffects_2: value() -> OpEffects = const STRING_COMPARISON_EFFECTS);
rt::forward!(BuiltinStringComparison<{ builtin::StringLessThanOrEqual }> as HasEffects_2: value() -> OpEffects = const STRING_COMPARISON_EFFECTS);
rt::forward!(StringSubstringArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinStringSubstring as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BuiltinStringSubstring as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(StringToLowerCaseIntlArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(StringToLowerCaseIntl as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(StringToLowerCaseIntl as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(StringFastLocaleCompareArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(StringFastLocaleCompare as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(StringFastLocaleCompare as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(StringToNumberArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(StringToNumber as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(StringToNumber as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(ToBooleanArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinToBoolean as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BuiltinToBoolean as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(ToObjectArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinToObject as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BuiltinToObject as HasEffects_5: value() -> OpEffects = const Self::EFFECTS);

impl<const B: i32> CollectArguments for CreateFunctionContextArguments<B> {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        CreateFunctionContextArguments::<B>::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

rt::forward!(BuiltinCreateFunctionContext<{ builtin::FastNewFunctionContextEval }> as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const CREATE_FUNCTION_CONTEXT_PROPERTIES);
rt::forward!(BuiltinCreateFunctionContext<{ builtin::FastNewFunctionContextFunction }> as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const CREATE_FUNCTION_CONTEXT_PROPERTIES);
rt::forward!(BuiltinCreateFunctionContext<{ builtin::FastNewFunctionContextEval }> as HasEffects: value() -> OpEffects = const CREATE_FUNCTION_CONTEXT_EFFECTS);
rt::forward!(BuiltinCreateFunctionContext<{ builtin::FastNewFunctionContextFunction }> as HasEffects: value() -> OpEffects = const CREATE_FUNCTION_CONTEXT_EFFECTS);
rt::forward!(FastNewClosureArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(FastNewClosure as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(FastNewClosure as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(TypeofArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinTypeof as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BuiltinTypeof as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmTypeAssertionFailed as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmTypeAssertionFailed as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmRefFuncArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(WasmRefFunc as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmRefFunc as HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(LoadICArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(BuiltinLoadIC as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(BuiltinLoadIC as HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(LoadSuperICArguments as CollectArguments: collect_arguments(this: *const Self, args: *mut SmallVector<OpIndex, 8>, must_be_nullopt: bool, tag: IndexTag0) = Self::collect_arguments);
rt::forward!(LoadSuperIC as HasProperties_2: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(LoadSuperIC as HasEffects: value() -> OpEffects = const Self::EFFECTS);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptorDescriptor<Derived> {
    pub _empty: u8,
    pub _of: PhantomData<Derived>,
}

impl<Derived: Copy> BuiltinCallDescriptorDescriptor<Derived> {
    #[inline]
    pub unsafe fn create<const N: i32, const M: bool>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor
    where
        Derived: HasProperties,
    {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(N);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if M && !compiling_builtins {
                CallDescriptorFlag::NeedsFrameState
            } else {
                CallDescriptorFlag::NoFlags
            }),
            <Derived as HasProperties>::value(),
            call_mode,
        );
        let can_throw = bitand_4(<Derived as HasProperties>::value(), OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw { CanThrow::new(true) } else { CanThrow::new(false) },
            lazy_deopt_on_throw,
            zone,
            ptr::null(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAddNoMapCheck {
    pub _empty: u8,
}

impl WasmStringAddNoMapCheck {
    pub const FUNCTION: Builtin = builtin::WasmStringAdd_NoMapCheck;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: PhantomData };

    /// This will only write in a fresh object, so the writes are not visible
    /// from Turboshaft, and can_allocate is enough.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAddNoMapCheckShared {
    pub _empty: u8,
}

impl WasmStringAddNoMapCheckShared {
    pub const FUNCTION: Builtin = builtin::WasmStringAdd_NoMapCheck_Shared;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: PhantomData };

    /// This will only write in a fresh object, so the writes are not visible
    /// from Turboshaft, and can_allocate is enough.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSStringEqual {
    pub _empty: u8,
}

impl WasmJSStringEqual {
    pub const FUNCTION: Builtin = builtin::WasmJSStringEqual;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    /// If the strings aren't flat, StringEqual could flatten them, which will
    /// allocate new strings.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringCompare {
    pub _empty: u8,
}

impl WasmStringCompare {
    pub const FUNCTION: Builtin = builtin::WasmStringCompare;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringIndexOf {
    pub _empty: u8,
}

impl WasmStringIndexOf {
    pub const FUNCTION: Builtin = builtin::WasmStringIndexOf;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    /// StringIndexOf does a ToString on the receiver, which can allocate a new
    /// string.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringToLowerCaseIntl {
    pub _empty: u8,
}

impl WasmStringToLowerCaseIntl {
    pub const FUNCTION: Builtin = builtin::WasmStringToLowerCaseIntl;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAsWtf8 {
    pub _empty: u8,
}

impl WasmStringAsWtf8 {
    pub const FUNCTION: Builtin = builtin::WasmStringAsWtf8;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAsWtf16 {
    pub _empty: u8,
}

impl WasmStringAsWtf16 {
    pub const FUNCTION: Builtin = builtin::WasmStringAsWtf16;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateDescriptorStruct {
    pub _empty: u8,
}

impl WasmAllocateDescriptorStruct {
    pub const FUNCTION: Builtin = builtin::WasmAllocateDescriptorStruct;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 48 },
        consumes: EffectDimensions { bits: 112 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGetOwnProperty {
    pub _empty: u8,
}

impl WasmGetOwnProperty {
    pub const FUNCTION: Builtin = builtin::WasmGetOwnProperty;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoThrow as u8, _of: PhantomData };

    /// Can allocate a HeapNumber when it encounters a MutableHeapNumber. This
    /// won't happen in practice, but can-allocate verification detects it.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 17 },
        consumes: EffectDimensions { bits: 100 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRethrow {
    pub _empty: u8,
}

impl WasmRethrow {
    pub const FUNCTION: Builtin = builtin::WasmRethrow;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 64 },
        consumes: EffectDimensions { bits: 76 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmThrowRef {
    pub _empty: u8,
}

impl WasmThrowRef {
    pub const FUNCTION: Builtin = builtin::WasmThrowRef;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryGrow {
    pub _empty: u8,
}

impl WasmMemoryGrow {
    pub const FUNCTION: Builtin = builtin::WasmMemoryGrow;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringFromCodePoint {
    pub _empty: u8,
}

impl WasmStringFromCodePoint {
    pub const FUNCTION: Builtin = builtin::WasmStringFromCodePoint;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringNewWtf8Array {
    pub _empty: u8,
}

impl WasmStringNewWtf8Array {
    pub const FUNCTION: Builtin = builtin::WasmStringNewWtf8Array;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringNewWtf16Array {
    pub _empty: u8,
}

impl WasmStringNewWtf16Array {
    pub const FUNCTION: Builtin = builtin::WasmStringNewWtf16Array;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf8Slice {
    pub _empty: u8,
}

impl WasmStringViewWtf8Slice {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf8Slice;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf16Slice {
    pub _empty: u8,
}

impl WasmStringViewWtf16Slice {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf16Slice;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringSliceShared {
    pub _empty: u8,
}

impl WasmStringSliceShared {
    pub const FUNCTION: Builtin = builtin::WasmStringSliceShared;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringEncodeWtf8Array {
    pub _empty: u8,
}

impl WasmStringEncodeWtf8Array {
    pub const FUNCTION: Builtin = builtin::WasmStringEncodeWtf8Array;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 87 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringToUtf8Array {
    pub _empty: u8,
}

impl WasmStringToUtf8Array {
    pub const FUNCTION: Builtin = builtin::WasmStringToUtf8Array;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringEncodeWtf16Array {
    pub _empty: u8,
}

impl WasmStringEncodeWtf16Array {
    pub const FUNCTION: Builtin = builtin::WasmStringEncodeWtf16Array;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 87 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFloat64ToString {
    pub _empty: u8,
}

impl WasmFloat64ToString {
    pub const FUNCTION: Builtin = builtin::WasmFloat64ToString;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 96 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmIntToString {
    pub _empty: u8,
}

impl WasmIntToString {
    pub const FUNCTION: Builtin = builtin::WasmIntToString;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringToDouble {
    pub _empty: u8,
}

impl WasmStringToDouble {
    pub const FUNCTION: Builtin = builtin::WasmStringToDouble;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateFixedArray {
    pub _empty: u8,
}

impl WasmAllocateFixedArray {
    pub const FUNCTION: Builtin = builtin::WasmAllocateFixedArray;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    /// Returns an uninitialized array whose elements are filled by later
    /// initializing stores, so the allocation must stay anchored (as for
    /// WasmAllocateDescriptorStruct) and not float across a trap.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 48 },
        consumes: EffectDimensions { bits: 112 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmThrow {
    pub _empty: u8,
}

impl WasmThrow {
    pub const FUNCTION: Builtin = builtin::WasmThrow;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmI32AtomicWait {
    pub _empty: u8,
}

impl WasmI32AtomicWait {
    pub const FUNCTION: Builtin = builtin::WasmI32AtomicWait;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmI64AtomicWait {
    pub _empty: u8,
}

impl WasmI64AtomicWait {
    pub const FUNCTION: Builtin = builtin::WasmI64AtomicWait;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmManagedObjectWait32 {
    pub _empty: u8,
}

impl WasmManagedObjectWait32 {
    pub const FUNCTION: Builtin = builtin::WasmManagedObjectWait32;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmManagedObjectWait64 {
    pub _empty: u8,
}

impl WasmManagedObjectWait64 {
    pub const FUNCTION: Builtin = builtin::WasmManagedObjectWait64;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmManagedObjectWaitRef {
    pub _empty: u8,
}

impl WasmManagedObjectWaitRef {
    pub const FUNCTION: Builtin = builtin::WasmManagedObjectWaitRef;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWaitqueueNew {
    pub _empty: u8,
}

impl WasmWaitqueueNew {
    pub const FUNCTION: Builtin = builtin::WasmWaitqueueNew;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 96 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionTableGet {
    pub _empty: u8,
}

impl WasmFunctionTableGet {
    pub const FUNCTION: Builtin = builtin::WasmFunctionTableGet;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableSetFuncRef {
    pub _empty: u8,
}

impl WasmTableSetFuncRef {
    pub const FUNCTION: Builtin = builtin::WasmTableSetFuncRef;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableSet {
    pub _empty: u8,
}

impl WasmTableSet {
    pub const FUNCTION: Builtin = builtin::WasmTableSet;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableInit {
    pub _empty: u8,
}

impl WasmTableInit {
    pub const FUNCTION: Builtin = builtin::WasmTableInit;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableCopy {
    pub _empty: u8,
}

impl WasmTableCopy {
    pub const FUNCTION: Builtin = builtin::WasmTableCopy;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableGrow {
    pub _empty: u8,
}

impl WasmTableGrow {
    pub const FUNCTION: Builtin = builtin::WasmTableGrow;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableFill {
    pub _empty: u8,
}

impl WasmTableFill {
    pub const FUNCTION: Builtin = builtin::WasmTableFill;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmArrayNewSegment {
    pub _empty: u8,
}

impl WasmArrayNewSegment {
    pub const FUNCTION: Builtin = builtin::WasmArrayNewSegment;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmArrayInitSegment {
    pub _empty: u8,
}

impl WasmArrayInitSegment {
    pub const FUNCTION: Builtin = builtin::WasmArrayInitSegment;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 87 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringNewWtf8 {
    pub _empty: u8,
}

impl WasmStringNewWtf8 {
    pub const FUNCTION: Builtin = builtin::WasmStringNewWtf8;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringNewWtf16 {
    pub _empty: u8,
}

impl WasmStringNewWtf16 {
    pub const FUNCTION: Builtin = builtin::WasmStringNewWtf16;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringFromDataSegment {
    pub _empty: u8,
}

impl WasmStringFromDataSegment {
    pub const FUNCTION: Builtin = builtin::WasmStringFromDataSegment;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    /// No "CanReadMemory" because data segments are immutable.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringConst {
    pub _empty: u8,
}

impl WasmStringConst {
    pub const FUNCTION: Builtin = builtin::WasmStringConst;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 17 },
        consumes: EffectDimensions { bits: 100 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringMeasureUtf8 {
    pub _empty: u8,
}

impl WasmStringMeasureUtf8 {
    pub const FUNCTION: Builtin = builtin::WasmStringMeasureUtf8;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringMeasureWtf8 {
    pub _empty: u8,
}

impl WasmStringMeasureWtf8 {
    pub const FUNCTION: Builtin = builtin::WasmStringMeasureWtf8;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringEncodeWtf8 {
    pub _empty: u8,
}

impl WasmStringEncodeWtf8 {
    pub const FUNCTION: Builtin = builtin::WasmStringEncodeWtf8;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringEncodeWtf16 {
    pub _empty: u8,
}

impl WasmStringEncodeWtf16 {
    pub const FUNCTION: Builtin = builtin::WasmStringEncodeWtf16;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringIsUSVSequence {
    pub _empty: u8,
}

impl WasmStringIsUSVSequence {
    pub const FUNCTION: Builtin = builtin::WasmStringIsUSVSequence;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf8Advance {
    pub _empty: u8,
}

impl WasmStringViewWtf8Advance {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf8Advance;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf8Encode {
    pub _empty: u8,
}

impl WasmStringViewWtf8Encode {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf8Encode;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf16Encode {
    pub _empty: u8,
}

impl WasmStringViewWtf16Encode {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf16Encode;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf16GetCodeUnit {
    pub _empty: u8,
}

impl WasmStringViewWtf16GetCodeUnit {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf16GetCodeUnit;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringCodePointAt {
    pub _empty: u8,
}

impl WasmStringCodePointAt {
    pub const FUNCTION: Builtin = builtin::WasmStringCodePointAt;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAsIter {
    pub _empty: u8,
}

impl WasmStringAsIter {
    pub const FUNCTION: Builtin = builtin::WasmStringAsIter;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 96 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewIterNext {
    pub _empty: u8,
}

impl WasmStringViewIterNext {
    pub const FUNCTION: Builtin = builtin::WasmStringViewIterNext;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 23 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewIterAdvance {
    pub _empty: u8,
}

impl WasmStringViewIterAdvance {
    pub const FUNCTION: Builtin = builtin::WasmStringViewIterAdvance;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 23 },
        consumes: EffectDimensions { bits: 109 },
        bits: 6,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewIterRewind {
    pub _empty: u8,
}

impl WasmStringViewIterRewind {
    pub const FUNCTION: Builtin = builtin::WasmStringViewIterRewind;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 23 },
        consumes: EffectDimensions { bits: 109 },
        bits: 6,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewIterSlice {
    pub _empty: u8,
}

impl WasmStringViewIterSlice {
    pub const FUNCTION: Builtin = builtin::WasmStringViewIterSlice;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringHash {
    pub _empty: u8,
}

impl WasmStringHash {
    pub const FUNCTION: Builtin = builtin::WasmStringHash;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowDataViewDetachedError {
    pub _empty: u8,
}

impl ThrowDataViewDetachedError {
    pub const FUNCTION: Builtin = builtin::ThrowDataViewDetachedError;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowDataViewOutOfBounds {
    pub _empty: u8,
}

impl ThrowDataViewOutOfBounds {
    pub const FUNCTION: Builtin = builtin::ThrowDataViewOutOfBounds;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowDataViewTypeError {
    pub _empty: u8,
}

impl ThrowDataViewTypeError {
    pub const FUNCTION: Builtin = builtin::ThrowDataViewTypeError;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowIndexOfCalledOnNull {
    pub _empty: u8,
}

impl ThrowIndexOfCalledOnNull {
    pub const FUNCTION: Builtin = builtin::ThrowIndexOfCalledOnNull;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoWrite as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowToLowerCaseCalledOnNull {
    pub _empty: u8,
}

impl ThrowToLowerCaseCalledOnNull {
    pub const FUNCTION: Builtin = builtin::ThrowToLowerCaseCalledOnNull;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoWrite as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFastApiCallTypeCheckAndUpdateIC {
    pub _empty: u8,
}

impl WasmFastApiCallTypeCheckAndUpdateIC {
    pub const FUNCTION: Builtin = builtin::WasmFastApiCallTypeCheckAndUpdateIC;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoWrite as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmPropagateException {
    pub _empty: u8,
}

impl WasmPropagateException {
    pub const FUNCTION: Builtin = builtin::WasmPropagateException;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFXResume {
    pub _empty: u8,
}

impl WasmFXResume {
    pub const FUNCTION: Builtin = builtin::WasmFXResume;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFXResumeThrow {
    pub _empty: u8,
}

impl WasmFXResumeThrow {
    pub const FUNCTION: Builtin = builtin::WasmFXResumeThrow;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFXResumeThrowRef {
    pub _empty: u8,
}

impl WasmFXResumeThrowRef {
    pub const FUNCTION: Builtin = builtin::WasmFXResumeThrowRef;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFXSuspend {
    pub _empty: u8,
}

impl WasmFXSuspend {
    pub const FUNCTION: Builtin = builtin::WasmFXSuspend;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFXSwitch {
    pub _empty: u8,
}

impl WasmFXSwitch {
    pub const FUNCTION: Builtin = builtin::WasmFXSwitch;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

pub trait HasProperties: Sized {
    unsafe fn value() -> Flags<OperatorProperty, u8>;
}

rt::forward!(WasmStringAddNoMapCheck as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringAddNoMapCheck as HasEffects_3: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringAddNoMapCheckShared as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringAddNoMapCheckShared as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmJSStringEqual as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringCompare as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringCompare as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringIndexOf as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringIndexOf as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringToLowerCaseIntl as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringToLowerCaseIntl as HasEffects_3: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringAsWtf8 as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringAsWtf8 as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringAsWtf16 as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmAllocateDescriptorStruct as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmAllocateDescriptorStruct as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmGetOwnProperty as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmGetOwnProperty as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmRethrow as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmRethrow as turboshaft_graph_interface::HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmThrowRef as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmThrowRef as turboshaft_graph_interface::HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmMemoryGrow as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmMemoryGrow as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringFromCodePoint as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringFromCodePoint as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringNewWtf8Array as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringNewWtf8Array as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringNewWtf16Array as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringNewWtf16Array as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringViewWtf8Slice as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringViewWtf8Slice as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringViewWtf16Slice as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringViewWtf16Slice as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringSliceShared as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringSliceShared as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringEncodeWtf8Array as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringEncodeWtf8Array as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringToUtf8Array as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringToUtf8Array as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringEncodeWtf16Array as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringEncodeWtf16Array as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmFloat64ToString as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmFloat64ToString as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmIntToString as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmIntToString as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringToDouble as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringToDouble as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmAllocateFixedArray as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmAllocateFixedArray as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmThrow as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmThrow as turboshaft_graph_interface::HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmI32AtomicWait as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmI32AtomicWait as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmI64AtomicWait as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmI64AtomicWait as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmManagedObjectWait32 as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmManagedObjectWait32 as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmManagedObjectWait64 as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmManagedObjectWait64 as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmManagedObjectWaitRef as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmManagedObjectWaitRef as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmWaitqueueNew as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmWaitqueueNew as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmFunctionTableGet as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmFunctionTableGet as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmTableSetFuncRef as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmTableSetFuncRef as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmTableSet as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmTableSet as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmTableInit as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmTableInit as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmTableCopy as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmTableCopy as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmTableGrow as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmTableGrow as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmTableFill as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmTableFill as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmArrayNewSegment as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmArrayNewSegment as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmArrayInitSegment as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmArrayInitSegment as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringNewWtf8 as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringNewWtf8 as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringNewWtf16 as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringNewWtf16 as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringFromDataSegment as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringFromDataSegment as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringConst as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringConst as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringMeasureUtf8 as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringMeasureUtf8 as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringMeasureWtf8 as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringMeasureWtf8 as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringEncodeWtf8 as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringEncodeWtf8 as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringEncodeWtf16 as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringEncodeWtf16 as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringIsUSVSequence as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringIsUSVSequence as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringViewWtf8Advance as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringViewWtf8Advance as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringViewWtf8Encode as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringViewWtf8Encode as turboshaft_graph_interface::HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringViewWtf16Encode as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringViewWtf16Encode as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringViewWtf16GetCodeUnit as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringViewWtf16GetCodeUnit as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringCodePointAt as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringCodePointAt as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringAsIter as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringAsIter as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringViewIterNext as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringViewIterNext as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringViewIterAdvance as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringViewIterAdvance as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringViewIterRewind as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringViewIterRewind as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringViewIterSlice as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringViewIterSlice as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmStringHash as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmStringHash as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(ThrowDataViewDetachedError as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowDataViewDetachedError as turboshaft_graph_interface::HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(ThrowDataViewOutOfBounds as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowDataViewOutOfBounds as turboshaft_graph_interface::HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(ThrowDataViewTypeError as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowDataViewTypeError as turboshaft_graph_interface::HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(ThrowIndexOfCalledOnNull as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowIndexOfCalledOnNull as turboshaft_graph_interface::HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(ThrowToLowerCaseCalledOnNull as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowToLowerCaseCalledOnNull as turboshaft_graph_interface::HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmFastApiCallTypeCheckAndUpdateIC as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmFastApiCallTypeCheckAndUpdateIC as HasEffects_3: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmPropagateException as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmPropagateException as turboshaft_graph_interface::HasEffects_2: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmFXResume as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmFXResume as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmFXResumeThrow as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmFXResumeThrow as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmFXResumeThrowRef as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmFXResumeThrowRef as turboshaft_graph_interface::HasEffects: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmFXSuspend as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmFXSuspend as HasEffects_3: value() -> OpEffects = const Self::EFFECTS);
rt::forward!(WasmFXSwitch as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmFXSwitch as HasEffects_3: value() -> OpEffects = const Self::EFFECTS);
