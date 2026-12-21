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
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(InsufficientFeedback, base: ProcessedFeedback);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalAccessFeedback {
    pub base: ProcessedFeedback,
    pub cell_or_context: OptionalObjectRef,
    pub index_and_immutable: i32,
}

rt::derives!(GlobalAccessFeedback, base: ProcessedFeedback);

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
    pub unsafe fn store_mode_value(&self) -> Ptr<KeyedAccessStoreMode> {
        Ptr::new(&raw const self.load_mode as *mut KeyedAccessStoreMode)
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
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<ProcessedFeedback>().m() = *other.cast::<ProcessedFeedback>();
        self.m().keyed_mode = other.keyed_mode;
        self.transition_groups.construct_copy(other.transition_groups.p());
    }
}

rt::derives!(ElementAccessFeedback as ProcessedFeedback);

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

rt::derives!(NamedAccessFeedback, base: ProcessedFeedback);

impl NamedAccessFeedback {
    #[inline]
    pub unsafe fn name(&self) -> NameRef { self.name }

    #[inline]
    pub unsafe fn maps(&self) -> Ptr<ZoneVector<MapRef>> { self.maps.p() }

    #[inline]
    pub unsafe fn handlers(&self) -> Ptr<ZoneVector<OptionalObjectRef>> { self.handlers.p() }

    #[inline]
    pub unsafe fn has_deprecated_map_without_migration_target(&self) -> bool {
        self.has_deprecated_map_without_migration_target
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

rt::derives!(HomomorphicPropertyAccessFeedback, base: ProcessedFeedback);

impl HomomorphicPropertyAccessFeedback {
    #[inline]
    pub unsafe fn name(&self) -> NameRef { self.name }

    #[inline]
    pub unsafe fn homomorphic_array(&self) -> WeakHomomorphicFixedArrayRef { self.homomorphic_array }

    #[inline]
    pub unsafe fn handler(&self) -> TaggedSmi { self.handler }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MegaDOMPropertyAccessFeedback {
    pub base: ProcessedFeedback,
    pub info: FunctionTemplateInfoRef,
}

rt::derives!(MegaDOMPropertyAccessFeedback, base: ProcessedFeedback);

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

rt::derives!(CallFeedback, base: ProcessedFeedback);

impl CallFeedback {
    #[inline]
    pub unsafe fn construct(
        &self,
        target: OptionalHeapObjectRef,
        frequency: f32,
        mode: SpeculationMode,
        call_feedback_content: CallFeedbackContent,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::Call, slot_kind);
        self.m().target = target;
        self.m().frequency = frequency;
        self.m().mode = mode;
        self.m().content = call_feedback_content;
        // DCHECK_IMPLIES(content == CallFeedbackContent::kReceiver, target.has_value() && (target->is_js_function()
        //     || target->is_js_bound_function()));
    }

    #[inline]
    pub unsafe fn target(&self) -> OptionalHeapObjectRef { self.target }

    #[inline]
    pub unsafe fn frequency(&self) -> f32 { self.frequency }

    #[inline]
    pub unsafe fn speculation_mode(&self) -> SpeculationMode { self.mode }

    #[inline]
    pub unsafe fn call_feedback_content(&self) -> CallFeedbackContent { self.content }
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

rt::derives!(ProxyFeedback, base: ProcessedFeedback);

impl ProxyFeedback {
    #[inline]
    pub unsafe fn construct(
        &self,
        name: NameRef,
        receiver_map: MapRef,
        target_map: MapRef,
        handler_map: MapRef,
        trap_method: ObjectRef,
        handler_smi: i32,
        frequency: f32,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::Proxy, slot_kind);
        self.m().name = name;
        self.m().receiver_map = receiver_map;
        self.m().target_map = target_map;
        self.m().handler_map = handler_map;
        self.m().trap_method = trap_method;
        self.m().handler_smi = handler_smi;
        self.m().frequency = frequency;
    }

    #[inline]
    pub unsafe fn name(&self) -> NameRef { self.name }

    #[inline]
    pub unsafe fn receiver_map(&self) -> MapRef { self.receiver_map }

    #[inline]
    pub unsafe fn target_map(&self) -> MapRef { self.target_map }

    #[inline]
    pub unsafe fn handler_map(&self) -> MapRef { self.handler_map }

    #[inline]
    pub unsafe fn trap_method(&self) -> ObjectRef { self.trap_method }

    #[inline]
    pub unsafe fn frequency(&self) -> f32 { self.frequency }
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

rt::derives!([T: Copy, const K: u32] SingleValueFeedback<T, K>, base: ProcessedFeedback);

impl<T: Copy, const K: u32> SingleValueFeedback_2<T, K> {
    #[inline]
    pub unsafe fn construct(&self, value: T, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::from_raw(K), slot_kind);
        self.m().value = value;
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
    pub unsafe fn construct(&self, value: T, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::from_raw(K), slot_kind);
        self.m().value = value;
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

rt::derives!([T: Copy, const K: u32] SingleValueFeedback_2<T, K> as ProcessedFeedback);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOfFeedback {
    pub base: SingleValueFeedback<OptionalJSObjectRef, { ProcessedFeedbackKind::InstanceOf as u32 }>,
}

rt::derives!(InstanceOfFeedback, base: SingleValueFeedback<OptionalJSObjectRef, { ProcessedFeedbackKind::InstanceOf as u32 }>);

impl InstanceOfFeedback {
    #[inline]
    pub unsafe fn construct(&self, p1: OptionalJSObjectRef, p2: FeedbackSlotKind) {
        SingleValueFeedback::<OptionalJSObjectRef, { ProcessedFeedbackKind::InstanceOf as u32 }>::construct(
            self, p1, p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeOfOpFeedback {
    pub base: SingleValueFeedback<TypeOfFeedbackResult, { ProcessedFeedbackKind::TypeOf as u32 }>,
}

rt::derives!(TypeOfOpFeedback, base: SingleValueFeedback<TypeOfFeedbackResult, { ProcessedFeedbackKind::TypeOf as u32 }>);

impl TypeOfOpFeedback {
    #[inline]
    pub unsafe fn construct(&self, p1: TypeOfFeedbackResult, p2: FeedbackSlotKind) {
        SingleValueFeedback::<TypeOfFeedbackResult, { ProcessedFeedbackKind::TypeOf as u32 }>::construct(self, p1, p2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralFeedback {
    pub base: SingleValueFeedback<AllocationSiteRef, { ProcessedFeedbackKind::Literal as u32 }>,
}

rt::derives!(LiteralFeedback, base: SingleValueFeedback<AllocationSiteRef, { ProcessedFeedbackKind::Literal as u32 }>);

impl LiteralFeedback {
    #[inline]
    pub unsafe fn construct(&self, p1: AllocationSiteRef, p2: FeedbackSlotKind) {
        SingleValueFeedback::<AllocationSiteRef, { ProcessedFeedbackKind::Literal as u32 }>::construct(self, p1, p2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpLiteralFeedback {
    pub base: SingleValueFeedback<RegExpBoilerplateDescriptionRef, { ProcessedFeedbackKind::RegExpLiteral as u32 }>,
}

rt::derives!(RegExpLiteralFeedback, base: SingleValueFeedback<RegExpBoilerplateDescriptionRef, { ProcessedFeedbackKind::RegExpLiteral as u32 }>);

impl RegExpLiteralFeedback {
    #[inline]
    pub unsafe fn construct(&self, p1: RegExpBoilerplateDescriptionRef, p2: FeedbackSlotKind) {
        SingleValueFeedback::<RegExpBoilerplateDescriptionRef, { ProcessedFeedbackKind::RegExpLiteral as u32 }>::construct(self, p1, p2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateObjectFeedback {
    pub base: SingleValueFeedback<JSArrayRef, { ProcessedFeedbackKind::TemplateObject as u32 }>,
}

rt::derives!(TemplateObjectFeedback, base: SingleValueFeedback<JSArrayRef, { ProcessedFeedbackKind::TemplateObject as u32 }>);

impl TemplateObjectFeedback {
    #[inline]
    pub unsafe fn construct(&self, p1: JSArrayRef, p2: FeedbackSlotKind) {
        SingleValueFeedback::<JSArrayRef, { ProcessedFeedbackKind::TemplateObject as u32 }>::construct(self, p1, p2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationFeedback {
    pub base: SingleValueFeedback_2<BinaryOperationHint, { ProcessedFeedbackKind::BinaryOperation as u32 }>,
}

rt::derives!(BinaryOperationFeedback, base: SingleValueFeedback_2<BinaryOperationHint, { ProcessedFeedbackKind::BinaryOperation as u32 }>);

impl BinaryOperationFeedback {
    #[inline]
    pub unsafe fn construct(&self, p1: BinaryOperationHint, p2: FeedbackSlotKind) {
        SingleValueFeedback_2::<BinaryOperationHint, { ProcessedFeedbackKind::BinaryOperation as u32 }>::construct(
            self, p1, p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperationFeedback {
    pub base: SingleValueFeedback_2<CompareOperationHint, { ProcessedFeedbackKind::CompareOperation as u32 }>,
}

rt::derives!(CompareOperationFeedback, base: SingleValueFeedback_2<CompareOperationHint, { ProcessedFeedbackKind::CompareOperation as u32 }>);

impl CompareOperationFeedback {
    #[inline]
    pub unsafe fn construct(&self, p1: CompareOperationHint, p2: FeedbackSlotKind) {
        SingleValueFeedback_2::<CompareOperationHint, { ProcessedFeedbackKind::CompareOperation as u32 }>::construct(
            self, p1, p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInFeedback {
    pub base: SingleValueFeedback_2<ForInHint, { ProcessedFeedbackKind::ForIn as u32 }>,
}

rt::derives!(ForInFeedback, base: SingleValueFeedback_2<ForInHint, { ProcessedFeedbackKind::ForIn as u32 }>);

impl ForInFeedback {
    #[inline]
    pub unsafe fn construct(&self, p1: ForInHint, p2: FeedbackSlotKind) {
        SingleValueFeedback_2::<ForInHint, { ProcessedFeedbackKind::ForIn as u32 }>::construct(self, p1, p2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpLoopFeedback {
    pub base: SingleValueFeedback<SpeculationMode, { ProcessedFeedbackKind::JumpLoop as u32 }>,
}

rt::derives!(JumpLoopFeedback, base: SingleValueFeedback<SpeculationMode, { ProcessedFeedbackKind::JumpLoop as u32 }>);

impl JumpLoopFeedback {
    #[inline]
    pub unsafe fn construct(&self, p1: SpeculationMode, p2: FeedbackSlotKind) {
        SingleValueFeedback::<SpeculationMode, { ProcessedFeedbackKind::JumpLoop as u32 }>::construct(self, p1, p2);
    }
}
