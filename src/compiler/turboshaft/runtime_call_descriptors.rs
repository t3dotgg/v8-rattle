// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/runtime-call-descriptors.h

use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{HasEffects_3, HasEffects_5, HasEffects_6, HasEffects_8, HasEffects_9};
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag, IndexTag0};
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::operations::{EffectDimensions, OpEffects, TSCallDescriptor};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::Number;
use crate::src::runtime::runtime::FunctionId;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::OptionalV;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeDescriptor<Derived> {
    pub _empty: u8,
    pub _of: PhantomData<Derived>,
}

/// Default effects are can_call_anything to be as safe as possible. Individual
/// RuntimeCallDescriptor can declare their own kEffects fields with narrower
/// effects if desired.
pub const DESCRIPTOR_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 95 },
    consumes: EffectDimensions { bits: 111 },
    bits: 7,
    unused_padding_2: 0,
};

impl<Derived: Copy> RuntimeDescriptor<Derived> {
    #[inline]
    pub unsafe fn create<const N: i32, const M: bool>(
        actual_argument_count: usize,
        zone: Ptr<Zone>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> Ptr<TSCallDescriptor>
    where
        Derived: HasProperties,
    {
        // DCHECK_IMPLIES(lazy_deopt_on_throw, Derived::kCanTriggerLazyDeopt);
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            FunctionId::from_raw(N),
            actual_argument_count as i32,
            <Derived as HasProperties>::value(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if M && caller_can_deopt {
                CallDescriptorFlag::NeedsFrameState
            } else {
                CallDescriptorFlag::NoFlags
            }),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if bitand_4(<Derived as HasProperties>::value(), OperatorProperty::NoThrow).to_mask_type() != 0 {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::create(descriptor, can_throw, lazy_deopt_on_throw, zone, Ptr::null())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeAbort {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortArguments {
    pub message_or_message_id: V<Smi>,
}

impl AbortArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.message_or_message_id, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<Smi>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}

impl RuntimeAbort {
    pub const FUNCTION: FunctionId = FunctionId::Abort;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeBigIntUnaryOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntUnaryOpArguments {
    pub x: V<BigInt>,
    pub opcode: V<Smi>,
}

#[cfg(not(feature = "libv8.so"))]
impl BigIntUnaryOpArguments {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.x, args, must_be_nullopt, tag);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn collect_arguments_2(
        &self,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        self.collect_arguments_impl_smi(self.opcode, args, must_be_nullopt, tag);
    }
}

impl RuntimeBigIntUnaryOp {
    pub const FUNCTION: FunctionId = FunctionId::BigIntUnaryOp;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCurrentTime {
    pub _empty: u8,
}

impl DateCurrentTime {
    pub const FUNCTION: FunctionId = FunctionId::DateCurrentTime;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeStackGuard {
    pub _empty: u8,
}

impl RuntimeStackGuard {
    pub const FUNCTION: FunctionId = FunctionId::StackGuard;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    /// TODO(nicohartmann@): Verify this.
    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackGuardWithGap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackGuardWithGapArguments {
    pub gap: V<Smi>,
}

impl StackGuardWithGapArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.gap, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<Smi>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}

impl StackGuardWithGap {
    pub const FUNCTION: FunctionId = FunctionId::StackGuardWithGap;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    /// TODO(nicohartmann@): Verify this.
    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleNoHeapWritesInterrupts {
    pub _empty: u8,
}

impl HandleNoHeapWritesInterrupts {
    pub const FUNCTION: FunctionId = FunctionId::HandleNoHeapWritesInterrupts;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoWrite as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateException {
    pub _empty: u8,
}

impl PropagateException {
    pub const FUNCTION: FunctionId = FunctionId::PropagateException;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReThrow {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReThrowArguments {
    pub exception: V<Object>,
}

#[cfg(not(feature = "libv8.so"))]
impl ReThrowArguments {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.exception, args, must_be_nullopt, tag);
    }
}

impl ReThrow {
    pub const FUNCTION: FunctionId = FunctionId::ReThrow;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoThrow as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringCharCodeAt {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringCharCodeAtArguments {
    pub string: V<String>,
    pub index: V<Number>,
}

impl StringCharCodeAtArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<String>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
        self.collect_arguments_2(args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        &self,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        self.collect_arguments_impl_number(self.index, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_number(
        &self,
        arg: V<Number>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        args.push_back(arg.base);
    }
}

impl StringCharCodeAt {
    pub const FUNCTION: FunctionId = FunctionId::StringCharCodeAt;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToUpperCaseIntl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToUpperCaseIntlArguments {
    pub string: V<String>,
}

impl StringToUpperCaseIntlArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<String>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}

impl StringToUpperCaseIntl {
    pub const FUNCTION: FunctionId = FunctionId::StringToUpperCaseIntl;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 28, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolDescriptiveString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolDescriptiveStringArguments {
    pub symbol: V<Symbol>,
}

impl SymbolDescriptiveStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.symbol, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<Symbol>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}

impl SymbolDescriptiveString {
    pub const FUNCTION: FunctionId = FunctionId::SymbolDescriptiveString;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateExecution {
    pub _empty: u8,
}

impl TerminateExecution {
    pub const FUNCTION: FunctionId = FunctionId::TerminateExecution;

    /// Termination never resumes in JS, and Isolate::Throw does not walk frames
    /// to construct a message for termination exceptions.
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTransitionElementsKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionElementsKindArguments {
    pub object: V<HeapObject>,
    pub target_map: V<Map>,
}

impl TransitionElementsKindArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<HeapObject>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
        self.collect_arguments_2(args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        &self,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        self.collect_arguments_impl_map(self.target_map, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_map(
        &self,
        arg: V<Map>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        args.push_back(arg.base);
    }
}

impl RuntimeTransitionElementsKind {
    pub const FUNCTION: FunctionId = FunctionId::TransitionElementsKind;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMigrateInstance {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMigrateInstanceArguments {
    pub heap_object: V<HeapObject>,
}

impl TryMigrateInstanceArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.heap_object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<HeapObject>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}

impl TryMigrateInstance {
    pub const FUNCTION: FunctionId = FunctionId::TryMigrateInstance;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMigrateInstanceAndMarkMapAsMigrationTarget {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMigrateInstanceAndMarkMapAsMigrationTargetArguments {
    pub heap_object: V<HeapObject>,
}

impl TryMigrateInstanceAndMarkMapAsMigrationTargetArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.heap_object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<HeapObject>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}

impl TryMigrateInstanceAndMarkMapAsMigrationTarget {
    pub const FUNCTION: FunctionId = FunctionId::TryMigrateInstanceAndMarkMapAsMigrationTarget;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowAccessedUninitializedVariable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowAccessedUninitializedVariableArguments {
    pub object: V<Object>,
}

impl ThrowAccessedUninitializedVariableArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}

impl ThrowAccessedUninitializedVariable {
    pub const FUNCTION: FunctionId = FunctionId::ThrowAccessedUninitializedVariable;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowConstructorReturnedNonObject {
    pub _empty: u8,
}

impl ThrowConstructorReturnedNonObject {
    pub const FUNCTION: FunctionId = FunctionId::ThrowConstructorReturnedNonObject;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowNotSuperConstructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowNotSuperConstructorArguments {
    pub constructor: V<Object>,
    pub function: V<Object>,
}

impl ThrowNotSuperConstructorArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.constructor, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
        self.collect_arguments_2(args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        &self,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        self.collect_arguments_impl_2(self.function, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        &self,
        arg: V<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        args.push_back(arg.base);
    }
}

impl ThrowNotSuperConstructor {
    pub const FUNCTION: FunctionId = FunctionId::ThrowNotSuperConstructor;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSuperAlreadyCalledError {
    pub _empty: u8,
}

impl ThrowSuperAlreadyCalledError {
    pub const FUNCTION: FunctionId = FunctionId::ThrowSuperAlreadyCalledError;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSuperNotCalled {
    pub _empty: u8,
}

impl ThrowSuperNotCalled {
    pub const FUNCTION: FunctionId = FunctionId::ThrowSuperNotCalled;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowCalledNonCallable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowCalledNonCallableArguments {
    pub value: V<Object>,
}

impl ThrowCalledNonCallableArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.value, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}

impl ThrowCalledNonCallable {
    pub const FUNCTION: FunctionId = FunctionId::ThrowCalledNonCallable;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowInvalidStringLength {
    pub _empty: u8,
}

impl ThrowInvalidStringLength {
    pub const FUNCTION: FunctionId = FunctionId::ThrowInvalidStringLength;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowTypeError {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowTypeErrorArguments {
    pub template_index: V<Smi>,
    pub arg0: OptionalV<Object>,
    pub arg1: OptionalV<Object>,
    pub arg2: OptionalV<Object>,
}

#[cfg(feature = "unittests")]
impl ThrowTypeErrorArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.template_index, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        &self,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        self.collect_arguments_impl_object(self.arg0, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        &self,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        self.collect_arguments_impl_object_2(self.arg1, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_4(
        &self,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        self.collect_arguments_impl_object_3(self.arg2, args, must_be_nullopt, tag);
    }
}

impl ThrowTypeError {
    pub const FUNCTION: FunctionId = FunctionId::ThrowTypeError;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewClosureArguments {
    pub shared_function_info: V<SharedFunctionInfo>,
    pub feedback_cell: V<FeedbackCell>,
}

impl NewClosureArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.shared_function_info, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<SharedFunctionInfo>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
        self.collect_arguments_2(args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        &self,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        self.collect_arguments_impl_feedback_cell(self.feedback_cell, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_feedback_cell(
        &self,
        arg: V<FeedbackCell>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        args.push_back(arg.base);
    }
}

impl NewClosure {
    pub const FUNCTION: FunctionId = FunctionId::NewClosure;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoThrow as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeHasInPrototypeChain {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasInPrototypeChainArguments {
    pub object: V<Object>,
    pub prototype: V<Object>,
}

impl HasInPrototypeChainArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
        self.collect_arguments_2(args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        &self,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        self.collect_arguments_impl_2(self.prototype, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        &self,
        arg: V<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        args.push_back(arg.base);
    }
}

impl RuntimeHasInPrototypeChain {
    pub const FUNCTION: FunctionId = FunctionId::HasInPrototypeChain;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeMajorGCForCompilerTesting {
    pub _empty: u8,
}

impl RuntimeMajorGCForCompilerTesting {
    pub const FUNCTION: FunctionId = FunctionId::MajorGCForCompilerTesting;

    /// A GC never triggers a lazy deoptimization for the topmost optimized
    /// frame.
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Foldable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 32 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIsArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIsArrayArguments {
    pub input: V<Object>,
}

impl ArrayIsArrayArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}

impl ArrayIsArray {
    pub const FUNCTION: FunctionId = FunctionId::ArrayIsArray;

    /// TODO(dmercadier): check if this can really lazy deopt.
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExternConvertAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExternConvertAnyArguments {
    pub object: V<Object>,
}

impl WasmExternConvertAnyArguments {
    #[inline]
    pub unsafe fn collect_arguments(&self, args: Ptr<SmallVector<OpIndex, 8>>, must_be_nullopt: bool, tag: IndexTag0) {
        self.collect_arguments_impl(self.object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}

impl WasmExternConvertAny {
    pub const FUNCTION: FunctionId = FunctionId::WasmExternConvertAny;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 21 },
        consumes: EffectDimensions { bits: 101 },
        bits: 7,
        unused_padding_2: 0,
    };
}

rt::forward!(RuntimeDescriptor<RuntimeAbort> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<ArrayIsArray> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<RuntimeBigIntUnaryOp> as HasEffects_8: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<HandleNoHeapWritesInterrupts> as HasEffects_5: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<RuntimeHasInPrototypeChain> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<NewClosure> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<PropagateException> as HasEffects_9: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<ReThrow> as HasEffects_8: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<RuntimeStackGuard> as HasEffects_5: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<StringCharCodeAt> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<StringToUpperCaseIntl> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<SymbolDescriptiveString> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<TerminateExecution> as HasEffects_9: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<ThrowAccessedUninitializedVariable> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<ThrowCalledNonCallable> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<ThrowConstructorReturnedNonObject> as HasEffects_6: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<ThrowInvalidStringLength> as HasEffects_6: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<ThrowNotSuperConstructor> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<ThrowSuperAlreadyCalledError> as HasEffects_6: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<ThrowSuperNotCalled> as HasEffects_6: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<RuntimeTransitionElementsKind> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<TryMigrateInstance> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);
rt::forward!(RuntimeDescriptor<TryMigrateInstanceAndMarkMapAsMigrationTarget> as HasEffects_3: value() -> OpEffects = const DESCRIPTOR_EFFECTS);

pub trait HasProperties: Sized {
    unsafe fn value() -> Flags<OperatorProperty, u8>;
}

rt::forward!(RuntimeAbort as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(RuntimeBigIntUnaryOp as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(DateCurrentTime as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(RuntimeStackGuard as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(StackGuardWithGap as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(HandleNoHeapWritesInterrupts as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(PropagateException as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ReThrow as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(StringCharCodeAt as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(StringToUpperCaseIntl as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(SymbolDescriptiveString as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(TerminateExecution as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(RuntimeTransitionElementsKind as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(TryMigrateInstance as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(TryMigrateInstanceAndMarkMapAsMigrationTarget as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowAccessedUninitializedVariable as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowConstructorReturnedNonObject as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowNotSuperConstructor as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowSuperAlreadyCalledError as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowSuperNotCalled as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowCalledNonCallable as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowInvalidStringLength as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ThrowTypeError as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(NewClosure as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(RuntimeHasInPrototypeChain as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(RuntimeMajorGCForCompilerTesting as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(ArrayIsArray as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmExternConvertAny as HasProperties: value() -> Flags<OperatorProperty, u8> = const Self::PROPERTIES);
rt::forward!(WasmExternConvertAny as HasEffects_3: value() -> OpEffects = const Self::EFFECTS);
