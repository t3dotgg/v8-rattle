// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/processed-feedback.h

use crate::src::common::globals::{
    CallFeedbackContent, KeyedAccessLoadMode, KeyedAccessStoreMode, SpeculationMode, TypeOfFeedback_Result_,
};
use crate::src::compiler::heap_refs::{
    AccessMode, AllocationSiteRef, FunctionTemplateInfoRef, HeapObjectRef, JSArrayRef, JSObjectRef, MapRef, NameRef,
    ObjectRef, OptionalRef, RegExpBoilerplateDescriptionRef, WeakHomomorphicFixedArrayRef,
};
use crate::src::objects::feedback_vector::FeedbackSlotKind;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint, ForInHint};
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessedFeedback {
    pub kind_: ProcessedFeedback_Kind,
    pub slot_kind_: FeedbackSlotKind,
}

pub type ProcessedFeedback_Kind = u32;
impl ProcessedFeedback {
    pub const kInsufficient: ProcessedFeedback_Kind = 0;
    pub const kBinaryOperation: ProcessedFeedback_Kind = 1;
    pub const kCall: ProcessedFeedback_Kind = 2;
    pub const kCompareOperation: ProcessedFeedback_Kind = 3;
    pub const kElementAccess: ProcessedFeedback_Kind = 4;
    pub const kForIn: ProcessedFeedback_Kind = 5;
    pub const kGlobalAccess: ProcessedFeedback_Kind = 6;
    pub const kInstanceOf: ProcessedFeedback_Kind = 7;
    pub const kJumpLoop: ProcessedFeedback_Kind = 8;
    pub const kTypeOf: ProcessedFeedback_Kind = 9;
    pub const kLiteral: ProcessedFeedback_Kind = 10;
    pub const kHomomorphicPropertyAccess: ProcessedFeedback_Kind = 11;
    pub const kMegaDOMPropertyAccess: ProcessedFeedback_Kind = 12;
    pub const kNamedAccess: ProcessedFeedback_Kind = 13;
    pub const kProxy: ProcessedFeedback_Kind = 14;
    pub const kRegExpLiteral: ProcessedFeedback_Kind = 15;
    pub const kTemplateObject: ProcessedFeedback_Kind = 16;

    #[inline]
    pub unsafe fn kind(self) -> ProcessedFeedback_Kind { self.kind_ }

    #[inline]
    pub unsafe fn slot_kind(self) -> FeedbackSlotKind { self.slot_kind_ }

    #[inline]
    pub unsafe fn IsInsufficient(self) -> bool { self.kind() == Self::kInsufficient }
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
    pub cell_or_context_: OptionalRef<ObjectRef>,
    pub index_and_immutable_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedAccessMode {
    pub access_mode_: AccessMode,
    /// If IsLoad().
    pub load_mode_: KeyedAccessLoadMode,
    pub string_keys_: bool,
}

impl KeyedAccessMode {
    /// If IsStore().
    #[inline(always)]
    pub unsafe fn store_mode_(&self) -> *mut KeyedAccessStoreMode {
        (&raw const *self as *mut u8).add(1) as *mut KeyedAccessStoreMode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessFeedback {
    pub kind_: ProcessedFeedback_Kind,
    pub slot_kind_: FeedbackSlotKind,
    pub keyed_mode_: KeyedAccessMode,
    pub transition_groups_: ZoneVector<ZoneVector<MapRef>>,
}

impl ElementAccessFeedback {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut ProcessedFeedback) = *(p1 as *const ProcessedFeedback);
        (*this).keyed_mode_ = (*p1).keyed_mode_;
        ZoneVector::<ZoneVector<MapRef>>::ctor_ZoneVector_ZoneVector_MapRef_ref(
            &raw mut (*this).transition_groups_,
            &raw const (*p1).transition_groups_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedAccessFeedback {
    pub base: ProcessedFeedback,
    /// The unpacked name of the property. If the name recorded in the feedback
    /// was a ThinString, this is the actual underlying string.
    pub name_: NameRef,
    pub maps_: ZoneVector<MapRef>,
    pub handlers_: ZoneVector<OptionalRef<ObjectRef>>,
    pub has_deprecated_map_without_migration_target_: bool,
}

impl NamedAccessFeedback {
    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name_ }

    #[inline]
    pub unsafe fn maps(this: *const Self) -> *const ZoneVector<MapRef> { &raw const (*this).maps_ }

    #[inline]
    pub unsafe fn handlers(this: *const Self) -> *const ZoneVector<OptionalRef<ObjectRef>> {
        &raw const (*this).handlers_
    }

    #[inline]
    pub unsafe fn has_deprecated_map_without_migration_target(this: *const Self) -> bool {
        (*this).has_deprecated_map_without_migration_target_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HomomorphicPropertyAccessFeedback {
    pub base: ProcessedFeedback,
    pub name_: NameRef,
    pub homomorphic_array_: WeakHomomorphicFixedArrayRef,
    pub handler_: Tagged_Smi,
}

impl HomomorphicPropertyAccessFeedback {
    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name_ }

    #[inline]
    pub unsafe fn homomorphic_array(this: *const Self) -> WeakHomomorphicFixedArrayRef { (*this).homomorphic_array_ }

    #[inline]
    pub unsafe fn handler(this: *const Self) -> Tagged_Smi { (*this).handler_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MegaDOMPropertyAccessFeedback {
    pub base: ProcessedFeedback,
    pub info_: FunctionTemplateInfoRef,
}

impl MegaDOMPropertyAccessFeedback {
    #[inline]
    pub unsafe fn info(self) -> FunctionTemplateInfoRef { self.info_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFeedback {
    pub base: ProcessedFeedback,
    pub target_: OptionalRef<HeapObjectRef>,
    pub frequency_: f32,
    pub mode_: SpeculationMode,
    pub content_: CallFeedbackContent,
}

impl CallFeedback {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target: OptionalRef<HeapObjectRef>,
        frequency: f32,
        mode: SpeculationMode,
        call_feedback_content: CallFeedbackContent,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, ProcessedFeedback::kCall, slot_kind);
        (*this).target_ = target;
        (*this).frequency_ = frequency;
        (*this).mode_ = mode;
        (*this).content_ = call_feedback_content;
    }

    #[inline]
    pub unsafe fn target(this: *const Self) -> OptionalRef<HeapObjectRef> { (*this).target_ }

    #[inline]
    pub unsafe fn frequency(this: *const Self) -> f32 { (*this).frequency_ }

    #[inline]
    pub unsafe fn speculation_mode(this: *const Self) -> SpeculationMode { (*this).mode_ }

    #[inline]
    pub unsafe fn call_feedback_content(this: *const Self) -> CallFeedbackContent { (*this).content_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyFeedback {
    pub base: ProcessedFeedback,
    pub name_: NameRef,
    pub receiver_map_: MapRef,
    pub target_map_: MapRef,
    pub handler_map_: MapRef,
    pub trap_method_: ObjectRef,
    pub handler_smi_: i32,
    pub frequency_: f32,
}

impl ProxyFeedback {
    #[inline]
    pub unsafe fn ctor(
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
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, ProcessedFeedback::kProxy, slot_kind);
        (*this).name_ = name;
        (*this).receiver_map_ = receiver_map;
        (*this).target_map_ = target_map;
        (*this).handler_map_ = handler_map;
        (*this).trap_method_ = trap_method;
        (*this).handler_smi_ = handler_smi;
        (*this).frequency_ = frequency;
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name_ }

    #[inline]
    pub unsafe fn receiver_map(this: *const Self) -> MapRef { (*this).receiver_map_ }

    #[inline]
    pub unsafe fn target_map(this: *const Self) -> MapRef { (*this).target_map_ }

    #[inline]
    pub unsafe fn handler_map(this: *const Self) -> MapRef { (*this).handler_map_ }

    #[inline]
    pub unsafe fn trap_method(this: *const Self) -> ObjectRef { (*this).trap_method_ }

    #[inline]
    pub unsafe fn frequency(this: *const Self) -> f32 { (*this).frequency_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compiler_SingleValueFeedback_e38bb<const K: u32> {
    pub kind_: ProcessedFeedback_Kind,
    pub slot_kind_: FeedbackSlotKind,
    pub value_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compiler_SingleValueFeedback_da373<T, const K: u32> {
    pub base: ProcessedFeedback,
    pub value_: T,
}

pub type SingleValueFeedback_OptionalJSObjectRef_7 = compiler_SingleValueFeedback_da373<OptionalRef<JSObjectRef>, 7>;

impl<const K: u32> compiler_SingleValueFeedback_e38bb<K> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: u8, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, K, slot_kind);
        (*this).value_ = value;
    }

    #[inline]
    pub unsafe fn value(self) -> u8 { self.value_ }
}

impl<T: Copy, const K: u32> compiler_SingleValueFeedback_da373<T, K> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: T, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, K, slot_kind);
        (*this).value_ = value;
    }

    #[inline]
    pub unsafe fn value(self) -> T { self.value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOfFeedback {
    pub base: SingleValueFeedback_OptionalJSObjectRef_7,
}

impl InstanceOfFeedback {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: OptionalRef<JSObjectRef>, p2: FeedbackSlotKind) {
        SingleValueFeedback_OptionalJSObjectRef_7::ctor(this as *mut SingleValueFeedback_OptionalJSObjectRef_7, p1, p2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeOfOpFeedback {
    pub base: compiler_SingleValueFeedback_da373<TypeOfFeedback_Result_, 9>,
}

impl TypeOfOpFeedback {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: TypeOfFeedback_Result_, p2: FeedbackSlotKind) {
        compiler_SingleValueFeedback_da373::<TypeOfFeedback_Result_, 9>::ctor(
            this as *mut compiler_SingleValueFeedback_da373<TypeOfFeedback_Result_, 9>,
            p1,
            p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralFeedback {
    pub base: compiler_SingleValueFeedback_da373<AllocationSiteRef, 10>,
}

impl LiteralFeedback {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: AllocationSiteRef, p2: FeedbackSlotKind) {
        compiler_SingleValueFeedback_da373::<AllocationSiteRef, 10>::ctor(
            this as *mut compiler_SingleValueFeedback_da373<AllocationSiteRef, 10>,
            p1,
            p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpLiteralFeedback {
    pub base: compiler_SingleValueFeedback_da373<RegExpBoilerplateDescriptionRef, 15>,
}

impl RegExpLiteralFeedback {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: RegExpBoilerplateDescriptionRef, p2: FeedbackSlotKind) {
        compiler_SingleValueFeedback_da373::<RegExpBoilerplateDescriptionRef, 15>::ctor(
            this as *mut compiler_SingleValueFeedback_da373<RegExpBoilerplateDescriptionRef, 15>,
            p1,
            p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateObjectFeedback {
    pub base: compiler_SingleValueFeedback_da373<JSArrayRef, 16>,
}

impl TemplateObjectFeedback {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: JSArrayRef, p2: FeedbackSlotKind) {
        compiler_SingleValueFeedback_da373::<JSArrayRef, 16>::ctor(
            this as *mut compiler_SingleValueFeedback_da373<JSArrayRef, 16>,
            p1,
            p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationFeedback {
    pub base: compiler_SingleValueFeedback_e38bb<1>,
}

impl BinaryOperationFeedback {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: BinaryOperationHint, p2: FeedbackSlotKind) {
        compiler_SingleValueFeedback_e38bb::<1>::ctor(this as *mut compiler_SingleValueFeedback_e38bb<1>, p1, p2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperationFeedback {
    pub base: compiler_SingleValueFeedback_e38bb<3>,
}

impl CompareOperationFeedback {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: CompareOperationHint, p2: FeedbackSlotKind) {
        compiler_SingleValueFeedback_e38bb::<3>::ctor(this as *mut compiler_SingleValueFeedback_e38bb<3>, p1, p2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInFeedback {
    pub base: compiler_SingleValueFeedback_e38bb<5>,
}

impl ForInFeedback {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: ForInHint, p2: FeedbackSlotKind) {
        compiler_SingleValueFeedback_e38bb::<5>::ctor(this as *mut compiler_SingleValueFeedback_e38bb<5>, p1, p2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpLoopFeedback {
    pub base: compiler_SingleValueFeedback_da373<SpeculationMode, 8>,
}

impl JumpLoopFeedback {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: SpeculationMode, p2: FeedbackSlotKind) {
        compiler_SingleValueFeedback_da373::<SpeculationMode, 8>::ctor(
            this as *mut compiler_SingleValueFeedback_da373<SpeculationMode, 8>,
            p1,
            p2,
        );
    }
}
