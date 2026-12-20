// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/processed-feedback.h

use crate::src::common::globals::{
    CallFeedbackContent, KeyedAccessLoadMode, KeyedAccessStoreMode, SpeculationMode, TypeOfFeedbackResult,
};
use crate::src::compiler::heap_refs::{
    AccessMode, AllocationSiteRef, FunctionTemplateInfoRef, JSArrayRef, MapRef, NameRef, ObjectRef,
    OptionalHeapObjectRef, OptionalJSObjectRef, OptionalObjectRef, RegExpBoilerplateDescriptionRef,
    WeakHomomorphicFixedArrayRef,
};
use crate::src::objects::feedback_vector::FeedbackSlotKind;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint, ForInHint};
use crate::src::zone::zone::ConstructWithOptionalJsObjectRef;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessedFeedback {
    pub kind: ProcessedFeedbackKind,
    pub slot_kind: FeedbackSlotKind,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProcessedFeedbackKind {
    Insufficient,
    BinaryOperation,
    Call,
    CompareOperation,
    ElementAccess,
    ForIn,
    GlobalAccess,
    InstanceOf,
    JumpLoop,
    TypeOf,
    Literal,
    HomomorphicPropertyAccess,
    MegaDOMPropertyAccess,
    NamedAccess,
    Proxy,
    RegExpLiteral,
    TemplateObject,
}

impl ProcessedFeedbackKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::TemplateObject as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ProcessedFeedback {
    #[inline]
    pub unsafe fn kind(self) -> ProcessedFeedbackKind { self.kind }

    #[inline]
    pub unsafe fn slot_kind(self) -> FeedbackSlotKind { self.slot_kind }

    #[inline]
    pub unsafe fn is_insufficient(self) -> bool { matches!(self.kind(), ProcessedFeedbackKind::Insufficient) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsufficientFeedback {
    pub base: ProcessedFeedback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalAccessFeedback {
    pub base: ProcessedFeedback,
    pub cell_or_context: OptionalObjectRef,
    pub index_and_immutable: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedAccessMode {
    pub access_mode: AccessMode,
    /// If is_load().
    pub load_mode: KeyedAccessLoadMode,
    pub string_keys: bool,
}

impl KeyedAccessMode {
    /// If is_store().
    #[inline(always)]
    pub unsafe fn store_mode_value(&self) -> *mut KeyedAccessStoreMode {
        &raw const self.load_mode as *mut KeyedAccessStoreMode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessFeedback {
    pub kind: ProcessedFeedbackKind,
    pub slot_kind: FeedbackSlotKind,
    pub keyed_mode: KeyedAccessMode,
    pub transition_groups: ZoneVector<ZoneVector<MapRef>>,
}

impl ElementAccessFeedback {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut ProcessedFeedback) = *(other as *const ProcessedFeedback);
        (*this).keyed_mode = (*other).keyed_mode;
        ZoneVector::construct_copy(&raw mut (*this).transition_groups, &raw const (*other).transition_groups);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedAccessFeedback {
    pub base: ProcessedFeedback,
    /// The unpacked name of the property. If the name recorded in the feedback
    /// was a ThinString, this is the actual underlying string.
    pub name: NameRef,
    pub maps: ZoneVector<MapRef>,
    pub handlers: ZoneVector<OptionalObjectRef>,
    pub has_deprecated_map_without_migration_target: bool,
}

impl NamedAccessFeedback {
    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name }

    #[inline]
    pub unsafe fn maps(this: *const Self) -> *const ZoneVector<MapRef> { &raw const (*this).maps }

    #[inline]
    pub unsafe fn handlers(this: *const Self) -> *const ZoneVector<OptionalObjectRef> { &raw const (*this).handlers }

    #[inline]
    pub unsafe fn has_deprecated_map_without_migration_target(this: *const Self) -> bool {
        (*this).has_deprecated_map_without_migration_target
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HomomorphicPropertyAccessFeedback {
    pub base: ProcessedFeedback,
    pub name: NameRef,
    pub homomorphic_array: WeakHomomorphicFixedArrayRef,
    pub handler: TaggedSmi,
}

impl HomomorphicPropertyAccessFeedback {
    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name }

    #[inline]
    pub unsafe fn homomorphic_array(this: *const Self) -> WeakHomomorphicFixedArrayRef { (*this).homomorphic_array }

    #[inline]
    pub unsafe fn handler(this: *const Self) -> TaggedSmi { (*this).handler }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MegaDOMPropertyAccessFeedback {
    pub base: ProcessedFeedback,
    pub info: FunctionTemplateInfoRef,
}

impl MegaDOMPropertyAccessFeedback {
    #[inline]
    pub unsafe fn info(self) -> FunctionTemplateInfoRef { self.info }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFeedback {
    pub base: ProcessedFeedback,
    pub target: OptionalHeapObjectRef,
    pub frequency: f32,
    pub mode: SpeculationMode,
    pub content: CallFeedbackContent,
}

impl CallFeedback {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target: OptionalHeapObjectRef,
        frequency: f32,
        mode: SpeculationMode,
        call_feedback_content: CallFeedbackContent,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::Call, slot_kind);
        (*this).target = target;
        (*this).frequency = frequency;
        (*this).mode = mode;
        (*this).content = call_feedback_content;
        // DCHECK_IMPLIES(content == CallFeedbackContent::kReceiver, target.has_value() && (target->is_js_function()
        //     || target->is_js_bound_function()));
    }

    #[inline]
    pub unsafe fn target(this: *const Self) -> OptionalHeapObjectRef { (*this).target }

    #[inline]
    pub unsafe fn frequency(this: *const Self) -> f32 { (*this).frequency }

    #[inline]
    pub unsafe fn speculation_mode(this: *const Self) -> SpeculationMode { (*this).mode }

    #[inline]
    pub unsafe fn call_feedback_content(this: *const Self) -> CallFeedbackContent { (*this).content }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyFeedback {
    pub base: ProcessedFeedback,
    pub name: NameRef,
    pub receiver_map: MapRef,
    pub target_map: MapRef,
    pub handler_map: MapRef,
    pub trap_method: ObjectRef,
    pub handler_smi: i32,
    pub frequency: f32,
}

impl ProxyFeedback {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: NameRef,
        receiver_map: MapRef,
        target_map: MapRef,
        handler_map: MapRef,
        trap_method: ObjectRef,
        handler_smi: i32,
        frequency: f32,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::Proxy, slot_kind);
        (*this).name = name;
        (*this).receiver_map = receiver_map;
        (*this).target_map = target_map;
        (*this).handler_map = handler_map;
        (*this).trap_method = trap_method;
        (*this).handler_smi = handler_smi;
        (*this).frequency = frequency;
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name }

    #[inline]
    pub unsafe fn receiver_map(this: *const Self) -> MapRef { (*this).receiver_map }

    #[inline]
    pub unsafe fn target_map(this: *const Self) -> MapRef { (*this).target_map }

    #[inline]
    pub unsafe fn handler_map(this: *const Self) -> MapRef { (*this).handler_map }

    #[inline]
    pub unsafe fn trap_method(this: *const Self) -> ObjectRef { (*this).trap_method }

    #[inline]
    pub unsafe fn frequency(this: *const Self) -> f32 { (*this).frequency }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleValueFeedback_2<T, const K: u32> {
    pub kind: ProcessedFeedbackKind,
    pub slot_kind: FeedbackSlotKind,
    pub value: T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleValueFeedback<T, const K: u32> {
    pub base: ProcessedFeedback,
    pub value: T,
}

impl<T: Copy, const K: u32> SingleValueFeedback_2<T, K> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, value: T, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::from_raw(K), slot_kind);
        (*this).value = value;
        // DCHECK((K == BinaryOperation && slot_kind == FeedbackSlotKind::BinaryOp) || (K == BinaryOperation &&
        //     slot_kind == FeedbackSlotKind::StringAddAndInternalize) || (K == TypeOf && slot_kind ==
        //     FeedbackSlotKind::TypeOf) || (K == CompareOperation && slot_kind == FeedbackSlotKind::CompareOp) ||
        //     (K == ForIn && slot_kind == FeedbackSlotKind::ForIn) || (K == InstanceOf && slot_kind ==
        //     FeedbackSlotKind::InstanceOf) || (K == JumpLoop && slot_kind == FeedbackSlotKind::JumpLoop) || ((K ==
        //     kLiteral || K == RegExpLiteral || K == TemplateObject) && slot_kind == FeedbackSlotKind::kLiteral));
    }

    #[inline]
    pub unsafe fn value(self) -> T { self.value }
}

impl<T: Copy, const K: u32> SingleValueFeedback<T, K> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, value: T, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::from_raw(K), slot_kind);
        (*this).value = value;
        // DCHECK((K == BinaryOperation && slot_kind == FeedbackSlotKind::BinaryOp) || (K == BinaryOperation &&
        //     slot_kind == FeedbackSlotKind::StringAddAndInternalize) || (K == TypeOf && slot_kind ==
        //     FeedbackSlotKind::TypeOf) || (K == CompareOperation && slot_kind == FeedbackSlotKind::CompareOp) ||
        //     (K == ForIn && slot_kind == FeedbackSlotKind::ForIn) || (K == InstanceOf && slot_kind ==
        //     FeedbackSlotKind::InstanceOf) || (K == JumpLoop && slot_kind == FeedbackSlotKind::JumpLoop) || ((K ==
        //     kLiteral || K == RegExpLiteral || K == TemplateObject) && slot_kind == FeedbackSlotKind::kLiteral));
    }

    #[inline]
    pub unsafe fn value(self) -> T { self.value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOfFeedback {
    pub base: SingleValueFeedback<OptionalJSObjectRef, { ProcessedFeedbackKind::InstanceOf as u32 }>,
}

impl InstanceOfFeedback {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: OptionalJSObjectRef, p2: FeedbackSlotKind) {
        SingleValueFeedback::construct(
            this as *mut SingleValueFeedback<OptionalJSObjectRef, { ProcessedFeedbackKind::InstanceOf as u32 }>,
            p1,
            p2,
        );
    }
}

rt::forward!(InstanceOfFeedback as ConstructWithOptionalJsObjectRef<OptionalJSObjectRef>: construct(this: *mut Self, p1: OptionalJSObjectRef, p2: FeedbackSlotKind) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeOfOpFeedback {
    pub base: SingleValueFeedback<TypeOfFeedbackResult, { ProcessedFeedbackKind::TypeOf as u32 }>,
}

impl TypeOfOpFeedback {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: TypeOfFeedbackResult, p2: FeedbackSlotKind) {
        SingleValueFeedback::construct(
            this as *mut SingleValueFeedback<TypeOfFeedbackResult, { ProcessedFeedbackKind::TypeOf as u32 }>,
            p1,
            p2,
        );
    }
}

rt::forward!(TypeOfOpFeedback as ConstructWithOptionalJsObjectRef<TypeOfFeedbackResult>: construct(this: *mut Self, p1: TypeOfFeedbackResult, p2: FeedbackSlotKind) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralFeedback {
    pub base: SingleValueFeedback<AllocationSiteRef, { ProcessedFeedbackKind::Literal as u32 }>,
}

impl LiteralFeedback {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: AllocationSiteRef, p2: FeedbackSlotKind) {
        SingleValueFeedback::construct(
            this as *mut SingleValueFeedback<AllocationSiteRef, { ProcessedFeedbackKind::Literal as u32 }>,
            p1,
            p2,
        );
    }
}

rt::forward!(LiteralFeedback as ConstructWithOptionalJsObjectRef<AllocationSiteRef>: construct(this: *mut Self, p1: AllocationSiteRef, p2: FeedbackSlotKind) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpLiteralFeedback {
    pub base: SingleValueFeedback<RegExpBoilerplateDescriptionRef, { ProcessedFeedbackKind::RegExpLiteral as u32 }>,
}

impl RegExpLiteralFeedback {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: RegExpBoilerplateDescriptionRef, p2: FeedbackSlotKind) {
        SingleValueFeedback::construct(
            this as *mut SingleValueFeedback<
                RegExpBoilerplateDescriptionRef,
                { ProcessedFeedbackKind::RegExpLiteral as u32 },
            >,
            p1,
            p2,
        );
    }
}

rt::forward!(RegExpLiteralFeedback as ConstructWithOptionalJsObjectRef<RegExpBoilerplateDescriptionRef>: construct(this: *mut Self, p1: RegExpBoilerplateDescriptionRef, p2: FeedbackSlotKind) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateObjectFeedback {
    pub base: SingleValueFeedback<JSArrayRef, { ProcessedFeedbackKind::TemplateObject as u32 }>,
}

impl TemplateObjectFeedback {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: JSArrayRef, p2: FeedbackSlotKind) {
        SingleValueFeedback::construct(
            this as *mut SingleValueFeedback<JSArrayRef, { ProcessedFeedbackKind::TemplateObject as u32 }>,
            p1,
            p2,
        );
    }
}

rt::forward!(TemplateObjectFeedback as ConstructWithOptionalJsObjectRef<JSArrayRef>: construct(this: *mut Self, p1: JSArrayRef, p2: FeedbackSlotKind) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationFeedback {
    pub base: SingleValueFeedback_2<BinaryOperationHint, { ProcessedFeedbackKind::BinaryOperation as u32 }>,
}

impl BinaryOperationFeedback {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: BinaryOperationHint, p2: FeedbackSlotKind) {
        SingleValueFeedback_2::construct(
            this as *mut SingleValueFeedback_2<BinaryOperationHint, { ProcessedFeedbackKind::BinaryOperation as u32 }>,
            p1,
            p2,
        );
    }
}

rt::forward!(BinaryOperationFeedback as ConstructWithOptionalJsObjectRef<BinaryOperationHint>: construct(this: *mut Self, p1: BinaryOperationHint, p2: FeedbackSlotKind) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperationFeedback {
    pub base: SingleValueFeedback_2<CompareOperationHint, { ProcessedFeedbackKind::CompareOperation as u32 }>,
}

impl CompareOperationFeedback {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: CompareOperationHint, p2: FeedbackSlotKind) {
        SingleValueFeedback_2::construct(
            this as *mut SingleValueFeedback_2<
                CompareOperationHint,
                { ProcessedFeedbackKind::CompareOperation as u32 },
            >,
            p1,
            p2,
        );
    }
}

rt::forward!(CompareOperationFeedback as ConstructWithOptionalJsObjectRef<CompareOperationHint>: construct(this: *mut Self, p1: CompareOperationHint, p2: FeedbackSlotKind) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInFeedback {
    pub base: SingleValueFeedback_2<ForInHint, { ProcessedFeedbackKind::ForIn as u32 }>,
}

impl ForInFeedback {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: ForInHint, p2: FeedbackSlotKind) {
        SingleValueFeedback_2::construct(
            this as *mut SingleValueFeedback_2<ForInHint, { ProcessedFeedbackKind::ForIn as u32 }>,
            p1,
            p2,
        );
    }
}

rt::forward!(ForInFeedback as ConstructWithOptionalJsObjectRef<ForInHint>: construct(this: *mut Self, p1: ForInHint, p2: FeedbackSlotKind) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpLoopFeedback {
    pub base: SingleValueFeedback<SpeculationMode, { ProcessedFeedbackKind::JumpLoop as u32 }>,
}

impl JumpLoopFeedback {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: SpeculationMode, p2: FeedbackSlotKind) {
        SingleValueFeedback::construct(
            this as *mut SingleValueFeedback<SpeculationMode, { ProcessedFeedbackKind::JumpLoop as u32 }>,
            p1,
            p2,
        );
    }
}

rt::forward!(JumpLoopFeedback as ConstructWithOptionalJsObjectRef<SpeculationMode>: construct(this: *mut Self, p1: SpeculationMode, p2: FeedbackSlotKind) = Self::construct);
