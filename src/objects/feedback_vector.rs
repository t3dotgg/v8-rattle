// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/feedback-vector-inl.h, src/objects/feedback-vector.cc, src/objects/feedback-vector.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::functional::function_3;
use crate::lib::optional::{OptionalMoveBaseMaybeObjectHandle, OptionalStorageBaseMaybeObjectHandle, optional, optional_2};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::utility::{PairMaybeObject, make_pair, pair};
use crate::src::api::api;
use crate::src::ast::ast_value_factory;
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_3, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3,
    BIT_FIELD_SHIFT_30, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_6, BitField, BitSetComputer,
};
use crate::src::base::logging::{
    check, check_3, check_ge, check_gt_4, check_lt_2, cmp_eq_impl_i32_2, cmp_le_impl_i32, unreachable, v8_fatal,
};
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::base::platform::mutex::{MutexGuard, MutexGuardIf};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::code_stub_assembler::OffsetOfDataStart;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationType, BinaryOperationFeedbackType, CallFeedbackContent,
    CompareOperationFeedbackType, DONT_ADAPT, ForInFeedback, HeapObjectReferenceType, INT32_SIZE, IcCheckType,
    InlineCacheState, KeyedAccessLoadMode, KeyedAccessStoreMode, LANGUAGE_MODE_SIZE, LanguageMode, MAX_INT,
    OBJECT_ALIGNMENT, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag, RelaxedStoreTag, SpeculationMode,
    TAGGED_SIZE, TypeOfFeedback, TypeOfFeedbackResult, TypeofMode, UINT16_SIZE, generalize_keyed_access_load_mode,
    is_strict, object_pointer_align, store_mode_is_in_bounds,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::copies::base::bits::count_population_u32;
use crate::src::copies::base::logging::{
    cmp_eq_impl_code_kind, cmp_eq_impl_feedback_iterator_state, cmp_eq_impl_maybe_object,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::maybe_handles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSmallVector, DirectHandleVector, Handle, MapHandles, direct_handle_tagged, handle,
    handle_local_heap,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, MaybeObjectHandle};
use crate::src::heap::factory_base;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{AllocateRaw, FactoryBase, RootsTable};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::ic::handler_configuration::{LoadHandler, LoadHandlerKind, StoreHandler};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::dictionary::SimpleNameDictionary;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::{
    ArrayList, DEFAULT_MODE, FixedArray, Objects, TaggedArrayBase, WeakFixedArray, WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_allocation_site_heap_object, is_code_heap_object, is_data_handler_heap_object,
    is_feedback_cell_heap_object, is_js_bound_function_heap_object, is_js_function_heap_object, is_map_heap_object,
    is_name_heap_object, is_store_handler, is_string_heap_object, is_symbol_heap_object,
    is_weak_fixed_array_heap_object, is_weak_homomorphic_fixed_array_heap_object,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::instance_type::is_any_wasm_object_map;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::maybe_object::{CLEARED_WEAK_VALUE, cleared_value};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{is_smi, is_smi_object};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{
    ClearedWeakValue, Tagged, TaggedClearedWeakValue, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion,
    TaggedWeak, Weak, make_weak, make_weak_heap_object, make_weak_heap_object_reference,
};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint, ForInHint};
use crate::src::objects::union::{HeapObjectReference, MaybeObject, Union, Union3};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, get_read_only_roots};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UpdateFeedbackMode {
    OptionalFeedback,
    GuaranteedFeedback,
    NoFeedback,
}

impl UpdateFeedbackMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::OptionalFeedback as i32 || number > Self::NoFeedback as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Which feedback slots to clear in Clear().
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClearBehavior {
    Default,
    /// .. also for_in, CompareOp, BinaryOp.
    ClearAll,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FeedbackSlotKind {
    /// This kind means that the slot points to the middle of other slot
    /// which occupies more than one feedback vector element.
    /// There must be no such slots in the system.
    Invalid,
    /// Sloppy kinds come first, for easy language mode testing.
    StoreGlobalSloppy,
    SetNamedSloppy,
    SetKeyedSloppy,
    /// Strict and language mode unaware kinds.
    Call,
    LoadProperty,
    LoadGlobalNotInsideTypeof,
    LoadGlobalInsideTypeof,
    LoadKeyed,
    HasKeyed,
    StoreGlobalStrict,
    SetNamedStrict,
    DefineNamedOwn,
    DefineKeyedOwn,
    SetKeyedStrict,
    StoreInArrayLiteral,
    BinaryOp,
    CompareOp,
    DefineKeyedOwnPropertyInLiteral,
    Literal,
    ForIn,
    InstanceOf,
    TypeOf,
    CloneObject,
    StringAddAndInternalize,
    JumpLoop,
}

impl FeedbackSlotKind {
    pub const LAST_SLOPPY_KIND: Self = Self::SetKeyedSloppy;

    /// Always update this if the list above changes.
    pub const LAST: Self = Self::JumpLoop;
}

impl FeedbackSlotKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LAST as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapsAndHandlers {
    pub maps: MapHandles,
    pub handlers: DirectHandleSmallVector<Object, 4>,
    pub handlers_reference_types: SmallVector<HeapObjectReferenceType, 4>,
}

impl MapsAndHandlers {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<HeapObjectReferenceType, 4>>::destroy(&raw mut (*this).handlers_reference_types);
        DirectHandleSmallVector::<Object, 4>::destroy(&raw mut (*this).handlers);
        MapHandles::destroy(&raw mut (*this).maps);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapsAndHandlersIterator {
    pub container: *const MapsAndHandlers,
    pub index: usize,
}

impl MapsAndHandlersIterator {
    #[inline]
    pub unsafe fn ne(this: *mut Self, other: Self) -> bool { (*this).index != other.index }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).index = (*this).index.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn deref(self) -> pair<DirectHandle<Map>, MaybeObjectDirectHandle> {
        MapsAndHandlers::index(self.container, self.index)
    }

    #[inline]
    pub unsafe fn new(container: *const MapsAndHandlers, i: usize) -> Self { Self { container, index: i } }
}

impl MapsAndHandlers {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        MapHandles::construct::<Isolate, { INLINE_SIZE_4 }>(&raw mut (*this).maps, isolate);
        DirectHandleSmallVector::<Object, 4>::construct::<Isolate, { INLINE_SIZE_4 }>(
            &raw mut (*this).handlers,
            isolate,
        );
        <SmallVector<HeapObjectReferenceType, 4>>::construct::<{ INLINE_SIZE_4 }>(
            &raw mut (*this).handlers_reference_types,
        );
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { MapHandles::empty(&raw const (*this).maps) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { MapHandles::size(&raw const (*this).maps) }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, capacity: usize) {
        MapHandles::reserve(&raw mut (*this).maps, capacity);
        DirectHandleSmallVector::<Object, 4>::reserve(&raw mut (*this).handlers, capacity);
    }

    #[inline]
    pub unsafe fn index(this: *const Self, i: usize) -> pair<DirectHandle<Map>, MaybeObjectDirectHandle> {
        let handler: MaybeObjectDirectHandle =
            match *<SmallVector<HeapObjectReferenceType, 4>>::index(&raw const (*this).handlers_reference_types, i) {
                HeapObjectReferenceType::STRONG => {
                    MaybeObjectDirectHandle::with_object(*DirectHandleSmallVector::<Object, 4>::index(
                        &raw const (*this).handlers,
                        i,
                    ))
                }
                HeapObjectReferenceType::WEAK => MaybeObjectDirectHandle::weak(
                    *DirectHandleSmallVector::<Object, 4>::index(&raw const (*this).handlers, i),
                ),
            };
        pair::with_u1(*MapHandles::index(&raw const (*this).maps, i), handler)
    }

    #[inline]
    pub unsafe fn set_map(this: *mut Self, i: usize, map: DirectHandle<Map>) {
        *MapHandles::index_mut(&raw mut (*this).maps, i) = map;
    }

    #[inline]
    pub unsafe fn set_handler(this: *mut Self, i: usize, handler: MaybeObjectDirectHandle) {
        *DirectHandleSmallVector::<Object, 4>::index_mut(&raw mut (*this).handlers, i) =
            if handler.is_null() { DirectHandle::<Object>::new() } else { handler.object() };
        *<SmallVector<HeapObjectReferenceType, 4>>::index_mut(&raw mut (*this).handlers_reference_types, i) =
            handler.reference_type();
    }

    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, map: DirectHandle<Map>, handler: MaybeObjectDirectHandle) {
        MapHandles::push_back(&raw mut (*this).maps, map);
        DirectHandleSmallVector::<Object, 4>::push_back(
            &raw mut (*this).handlers,
            if handler.is_null() { DirectHandle::<Object>::new() } else { handler.object() },
        );
        <SmallVector<HeapObjectReferenceType, 4>>::push_back(
            &raw mut (*this).handlers_reference_types,
            handler.reference_type(),
        );
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> MapsAndHandlersIterator { MapsAndHandlersIterator::new(this, 0) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> MapsAndHandlersIterator {
        MapsAndHandlersIterator::new(this, Self::size(this))
    }

    #[inline]
    pub unsafe fn maps(this: *mut Self) -> Vector<DirectHandle<Map>> {
        vector_of::<MapHandles, DirectHandle<Map>>(&raw mut (*this).maps)
    }
}

impl rt::Destroy for MapsAndHandlers {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapsAndHandlers) { MapsAndHandlers::destroy(this) }
}

#[inline]
pub unsafe fn is_load_ic_kind(kind: FeedbackSlotKind) -> bool { matches!(kind, FeedbackSlotKind::LoadProperty) }

#[inline]
pub unsafe fn is_load_global_ic_kind(kind: FeedbackSlotKind) -> bool {
    matches!(kind, FeedbackSlotKind::LoadGlobalNotInsideTypeof | FeedbackSlotKind::LoadGlobalInsideTypeof)
}

#[inline]
pub unsafe fn is_keyed_load_ic_kind(kind: FeedbackSlotKind) -> bool { matches!(kind, FeedbackSlotKind::LoadKeyed) }

#[inline]
pub unsafe fn is_keyed_has_ic_kind(kind: FeedbackSlotKind) -> bool { matches!(kind, FeedbackSlotKind::HasKeyed) }

#[inline]
pub unsafe fn is_store_global_ic_kind(kind: FeedbackSlotKind) -> bool {
    matches!(kind, FeedbackSlotKind::StoreGlobalSloppy | FeedbackSlotKind::StoreGlobalStrict)
}

#[inline]
pub unsafe fn is_define_named_own_ic_kind(kind: FeedbackSlotKind) -> bool {
    matches!(kind, FeedbackSlotKind::DefineNamedOwn)
}

#[inline]
pub unsafe fn is_define_keyed_own_ic_kind(kind: FeedbackSlotKind) -> bool {
    matches!(kind, FeedbackSlotKind::DefineKeyedOwn)
}

#[inline]
pub unsafe fn is_define_keyed_own_property_in_literal_kind(kind: FeedbackSlotKind) -> bool {
    matches!(kind, FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral)
}

#[inline]
pub unsafe fn is_keyed_store_ic_kind(kind: FeedbackSlotKind) -> bool {
    matches!(kind, FeedbackSlotKind::SetKeyedSloppy | FeedbackSlotKind::SetKeyedStrict)
}

#[inline]
pub unsafe fn is_store_in_array_literal_ic_kind(kind: FeedbackSlotKind) -> bool {
    matches!(kind, FeedbackSlotKind::StoreInArrayLiteral)
}

#[inline]
pub unsafe fn get_language_mode_from_slot_kind(kind: FeedbackSlotKind) -> LanguageMode {
    const { assert!(FeedbackSlotKind::StoreGlobalSloppy as u8 <= FeedbackSlotKind::LAST_SLOPPY_KIND as u8) };
    const { assert!(FeedbackSlotKind::SetKeyedSloppy as u8 <= FeedbackSlotKind::LAST_SLOPPY_KIND as u8) };
    const { assert!(FeedbackSlotKind::SetNamedSloppy as u8 <= FeedbackSlotKind::LAST_SLOPPY_KIND as u8) };
    if kind as u8 <= FeedbackSlotKind::LAST_SLOPPY_KIND as u8 { LanguageMode::Sloppy } else { LanguageMode::Strict }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClosureFeedbackCellArray {
    pub base: TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
    pub flexible_array_member_data: [TaggedMember<FeedbackCell>; 0],
}

impl ClosureFeedbackCellArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ClosureFeedbackCellArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(this: *const Self) -> *const [TaggedMember<FeedbackCell>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects_mut(this: *mut Self) -> *mut [TaggedMember<FeedbackCell>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

rt::forward!(ClosureFeedbackCellArray as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);
rt::forward!(ClosureFeedbackCellArray as Objects<FeedbackCell, MainCage>: objects(this: *const Self) -> *const [TaggedMember<FeedbackCell>; 0] = Self::objects);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVector {
    pub base: HeapObject,
    pub length: i32,
    pub invocation_count: atomic<i32, AtomicBaseTrue<i32>>,
    pub invocation_count_before_stable: atomic<u8, AtomicBaseTrue<u8>>,
    pub osr_state: OsrState,
    pub flags: FeedbackVectorFlags,
    pub shared_function_info: TaggedMember<SharedFunctionInfo>,
    pub closure_feedback_cell_array: TaggedMember<ClosureFeedbackCellArray>,
    pub parent_feedback_cell: TaggedMember<FeedbackCell>,
    pub flexible_array_member_data: [TaggedMember<MaybeObject>; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsrState {
    pub base: BitFieldGroup<OsrState, u8>,
}

impl OsrState {
    #[inline]
    pub unsafe fn osr_urgency(self) -> u32 {
        self.base.get::<u32, 0, 3, 0, 0, { BitField::<u32, 0, 3, u8>::MASK_U32 }, 0>()
    }

    #[inline]
    pub unsafe fn with_osr_urgency(self, value: u32) -> Self {
        self.base
            .with::<u32, 0, 3, 0, 0, { BitField::<u32, 0, 3, u8>::MASK_U32 }, { BitField::<u32, 0, 3, u8>::MAX }, 0>(
                value,
            )
    }

    #[inline]
    pub unsafe fn maybe_has_turbofan_osr_code(self) -> bool {
        self.base.get::<bool, 3, 1, 0, 0, { BitField::<bool, 3, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn with_maybe_has_turbofan_osr_code(self, value: bool) -> Self {
        self.base.with::<bool, 3, 1, 0, { BIT_FIELD_SHIFT_3 }, { BitField::<bool, 3, 1, u8>::MASK_BOOL }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn maybe_has_maglev_osr_code(self) -> bool {
        self.base.get::<bool, 4, 1, 0, 0, { BitField::<bool, 4, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn with_maybe_has_maglev_osr_code(self, value: bool) -> Self {
        self.base.with::<bool, 4, 1, 0, { BIT_FIELD_SHIFT_4 }, { BitField::<bool, 4, 1, u8>::MASK_BOOL }, 0, 0>(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorFlags {
    pub base: BitFieldGroup<FeedbackVectorFlags, u16>,
}

impl FeedbackVectorFlags {
    #[inline]
    pub unsafe fn tiering_in_progress(self) -> bool {
        self.base.get::<bool, 0, 1, 0, 0, 0, { BitField::<bool, 0, 1, u16>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn with_tiering_in_progress(self, value: bool) -> Self {
        self.base.with::<bool, 0, 1, 0, { BIT_FIELD_SHIFT_0 }, 0, 0, { BitField::<bool, 0, 1, u16>::MASK_BOOL }>(value)
    }

    #[inline]
    pub unsafe fn osr_tiering_in_progress(self) -> bool {
        self.base.get::<bool, 1, 1, 0, 0, 0, { BitField::<bool, 1, 1, u16>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn with_osr_tiering_in_progress(self, value: bool) -> Self {
        self.base.with::<bool, 1, 1, 0, { BIT_FIELD_SHIFT_1 }, 0, 0, { BitField::<bool, 1, 1, u16>::MASK_BOOL }>(value)
    }

    #[inline]
    pub unsafe fn interrupt_budget_reset_by_ic_change(self) -> bool {
        self.base.get::<bool, 2, 1, 0, 0, 0, { BitField::<bool, 2, 1, u16>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn with_interrupt_budget_reset_by_ic_change(self, value: bool) -> Self {
        self.base.with::<bool, 2, 1, 0, { BIT_FIELD_SHIFT_2 }, 0, 0, { BitField::<bool, 2, 1, u16>::MASK_BOOL }>(value)
    }
}

impl OsrState {
    #[inline]
    pub unsafe fn from_u8(p1: u8) -> Self { Self { base: BitFieldGroup::<Self, u8>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u8>::new() } }
}

impl FeedbackVectorFlags {
    #[inline]
    pub unsafe fn from_u16(p1: u16) -> Self { Self { base: BitFieldGroup::<Self, u16>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u16>::new() } }
}

impl FeedbackVector {
    /// The [osr_urgency] controls when OSR is attempted, and is incremented as
    /// the function becomes hotter. When the current loop depth is less than the
    /// osr_urgency, JumpLoop calls into runtime to attempt OSR optimization.
    pub const MAX_OSR_URGENCY: i32 = 6;

    /// Conversion from a slot to an integer index to the underlying array.
    #[inline]
    pub unsafe fn get_index(slot: FeedbackSlot) -> i32 { slot.to_int() }

    /// Clears the vector slots. Return true if feedback has changed.
    #[inline]
    pub unsafe fn clear_slots(this: *mut Self, isolate: *mut Isolate) -> bool {
        Self::clear_slots_with_behavior(this, isolate, ClearBehavior::Default)
    }

    /// As above, but clears *all* slots - even those that we usually keep (e.g.:
    /// BinaryOp feedback).
    #[inline]
    pub unsafe fn clear_all_slots_for_testing(this: *mut Self, isolate: *mut Isolate) -> bool {
        Self::clear_slots_with_behavior(this, isolate, ClearBehavior::ClearAll)
    }

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn raw_feedback_slots(this: *const Self) -> *const [TaggedMember<MaybeObject>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn raw_feedback_slots_mut(this: *mut Self) -> *mut [TaggedMember<MaybeObject>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

rt::forward!(OsrState as New<u8>: new(p1: u8) -> Self = Self::from_u8);
rt::forward!(FeedbackVectorFlags as New<u16>: new(p1: u16) -> Self = Self::from_u16);

impl FeedbackVector {
    pub const HEADER_SIZE: i32 = offset_of!(Self, flexible_array_member_data) as i32;
}

pub static HEADER_SIZE_STATIC: rt::Const<i32> = rt::Const::new(FeedbackVector::HEADER_SIZE);

impl FeedbackVector {
    pub const RAW_FEEDBACK_SLOTS_OFFSET: i32 = offset_of!(Self, flexible_array_member_data) as i32;

    pub const MAX_LENGTH: i32 = (MAX_INT - Self::HEADER_SIZE) / TAGGED_SIZE;

    #[inline]
    pub unsafe fn size_for(length: i32) -> i32 {
        check_ge!(length, 0, c"length >= 0");
        let _cmp = cmp_le_impl_i32(length, Self::MAX_LENGTH);
        rt::check!(_cmp, v8_fatal, c"length <= kMaxLength");
        Self::offset_of_data_start().wrapping_add(length.wrapping_mul(TAGGED_SIZE))
    }

    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32 {
        Self::offset_of_data_start().wrapping_add(index.wrapping_mul(TAGGED_SIZE))
    }
}

const _: () =
    assert!(FeedbackVector::HEADER_SIZE as isize % OBJECT_ALIGNMENT == 0, "Header must be padded for alignment");

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorSpec {
    pub slot_kinds: ZoneVector<FeedbackSlotKind>,
    /// A vector containing the parameter count for every create closure slot.
    pub create_closure_parameter_counts: ZoneVector<u16>,
}
const _: () = assert!(size_of::<FeedbackSlotKind>() == size_of::<u8>());

impl FeedbackVectorSpec {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).slot_kinds = ZoneVector::<FeedbackSlotKind>::new(zone);
        (*this).create_closure_parameter_counts = ZoneVector::<u16>::new(zone);
        ZoneVector::<FeedbackSlotKind>::reserve_4(&raw mut (*this).slot_kinds, 16);
    }

    #[inline]
    pub unsafe fn slot_count(this: *const Self) -> i32 {
        ZoneVector::<FeedbackSlotKind>::size(&raw const (*this).slot_kinds) as i32
    }

    #[inline]
    pub unsafe fn create_closure_slot_count(this: *const Self) -> i32 {
        ZoneVector::<u16>::size(&raw const (*this).create_closure_parameter_counts) as i32
    }

    #[inline]
    pub unsafe fn add_create_closure_parameter_count(this: *mut Self, parameter_count: u16) -> i32 {
        ZoneVector::<u16>::push_back_copy(&raw mut (*this).create_closure_parameter_counts, &raw const parameter_count);
        Self::create_closure_slot_count(this).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn get_create_closure_parameter_count(this: *const Self, index: i32) -> u16 {
        *ZoneVector::<u16>::at(&raw const (*this).create_closure_parameter_counts, index as usize)
    }

    #[inline]
    pub unsafe fn get_kind(this: *const Self, slot: FeedbackSlot) -> FeedbackSlotKind {
        *ZoneVector::<FeedbackSlotKind>::at(&raw const (*this).slot_kinds, slot.to_int() as usize)
    }

    #[inline]
    pub unsafe fn add_call_ic_slot(this: *mut Self) -> FeedbackSlot { Self::add_slot(this, FeedbackSlotKind::Call) }

    #[inline]
    pub unsafe fn add_load_ic_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::LoadProperty)
    }

    #[inline]
    pub unsafe fn add_load_global_ic_slot(this: *mut Self, typeof_mode: TypeofMode) -> FeedbackSlot {
        Self::add_slot(
            this,
            if matches!(typeof_mode, TypeofMode::Inside) {
                FeedbackSlotKind::LoadGlobalInsideTypeof
            } else {
                FeedbackSlotKind::LoadGlobalNotInsideTypeof
            },
        )
    }

    #[inline]
    pub unsafe fn add_keyed_load_ic_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::LoadKeyed)
    }

    #[inline]
    pub unsafe fn add_keyed_has_ic_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::HasKeyed)
    }

    #[inline]
    pub unsafe fn get_store_ic_slot(this: *mut Self, language_mode: LanguageMode) -> FeedbackSlotKind {
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        if is_strict(language_mode) { FeedbackSlotKind::SetNamedStrict } else { FeedbackSlotKind::SetNamedSloppy }
    }

    #[inline]
    pub unsafe fn add_store_ic_slot(this: *mut Self, language_mode: LanguageMode) -> FeedbackSlot {
        Self::add_slot(this, Self::get_store_ic_slot(this, language_mode))
    }

    #[inline]
    pub unsafe fn add_define_named_own_ic_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::DefineNamedOwn)
    }

    /// Similar to DefinedNamedOwn, but will throw if a private field already
    /// exists.
    #[inline]
    pub unsafe fn add_define_keyed_own_ic_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::DefineKeyedOwn)
    }

    #[inline]
    pub unsafe fn add_store_global_ic_slot(this: *mut Self, language_mode: LanguageMode) -> FeedbackSlot {
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        Self::add_slot(
            this,
            if is_strict(language_mode) {
                FeedbackSlotKind::StoreGlobalStrict
            } else {
                FeedbackSlotKind::StoreGlobalSloppy
            },
        )
    }

    #[inline]
    pub unsafe fn get_keyed_store_ic_slot_kind(this: *mut Self, language_mode: LanguageMode) -> FeedbackSlotKind {
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        if is_strict(language_mode) { FeedbackSlotKind::SetKeyedStrict } else { FeedbackSlotKind::SetKeyedSloppy }
    }

    #[inline]
    pub unsafe fn add_keyed_store_ic_slot(this: *mut Self, language_mode: LanguageMode) -> FeedbackSlot {
        Self::add_slot(this, Self::get_keyed_store_ic_slot_kind(this, language_mode))
    }

    #[inline]
    pub unsafe fn add_store_in_array_literal_ic_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::StoreInArrayLiteral)
    }

    #[inline]
    pub unsafe fn add_binary_op_ic_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::BinaryOp)
    }

    #[inline]
    pub unsafe fn add_compare_ic_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::CompareOp)
    }

    #[inline]
    pub unsafe fn add_for_in_slot(this: *mut Self) -> FeedbackSlot { Self::add_slot(this, FeedbackSlotKind::ForIn) }

    #[inline]
    pub unsafe fn add_instance_of_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::InstanceOf)
    }

    #[inline]
    pub unsafe fn add_type_of_slot(this: *mut Self) -> FeedbackSlot { Self::add_slot(this, FeedbackSlotKind::TypeOf) }

    #[inline]
    pub unsafe fn add_literal_slot(this: *mut Self) -> FeedbackSlot { Self::add_slot(this, FeedbackSlotKind::Literal) }

    #[inline]
    pub unsafe fn add_define_keyed_own_property_in_literal_ic_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral)
    }

    #[inline]
    pub unsafe fn add_clone_object_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::CloneObject)
    }

    #[inline]
    pub unsafe fn add_jump_loop_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::JumpLoop)
    }

    #[inline]
    pub unsafe fn add_string_add_and_internalize_ic_slot(this: *mut Self) -> FeedbackSlot {
        Self::add_slot(this, FeedbackSlotKind::StringAddAndInternalize)
    }

    #[inline]
    pub unsafe fn append(this: *mut Self, kind: FeedbackSlotKind) {
        ZoneVector::<FeedbackSlotKind>::push_back_copy_3(&raw mut (*this).slot_kinds, &raw const kind);
    }
}

/// Helper class that creates a feedback slot on-demand.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFeedbackSlot {
    pub kind: FeedbackSlotKind,
    pub slot: FeedbackSlot,
    pub spec_: *mut FeedbackVectorSpec,
}

impl SharedFeedbackSlot {
    /// FeedbackSlot default constructor constructs an invalid slot.
    #[inline]
    pub unsafe fn new(spec_: *mut FeedbackVectorSpec, kind: FeedbackSlotKind) -> Self {
        Self { kind, slot: FeedbackSlot::new(), spec_ }
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> FeedbackSlot {
        if (*this).slot.is_invalid() {
            (*this).slot = FeedbackVectorSpec::add_slot((*this).spec_, (*this).kind);
        }
        (*this).slot
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackMetadata {
    pub base: HeapObject,
    pub slot_count: i32,
    pub create_closure_slot_count: i32,
}

impl FeedbackMetadata {
    /// The number of slots that this metadata contains. Stored as an int32.
    #[inline]
    pub unsafe fn slot_count(this: *const Self) -> i32 { (*this).slot_count }

    /// The number of feedback cells required for create closures. Stored as an
    /// int32.
    /// TODO(mythria): Consider using 16 bits for this and slot_count so that we
    /// can save 4 bytes.
    #[inline]
    pub unsafe fn create_closure_slot_count(this: *const Self) -> i32 { (*this).create_closure_slot_count }

    #[inline]
    pub unsafe fn size_for(slot_count: i32, create_closure_slot_count: i32) -> i32 {
        object_pointer_align!(
            Self::HEADER_SIZE
                .wrapping_add(Self::word_count_with_slot_count(slot_count).wrapping_mul(INT32_SIZE))
                .wrapping_add(create_closure_slot_count.wrapping_mul(UINT16_SIZE))
        )
    }

    /// The number of int32 data fields needed to store {slot_count} slots.
    /// Does not include any extra padding for pointer size alignment.
    #[inline]
    pub unsafe fn word_count_with_slot_count(slot_count: i32) -> i32 {
        BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::word_count::<
            { BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::ITEMS_PER_WORD },
        >(slot_count)
    }

    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

// Verify that an empty hash field looks like a tagged object, but can't
// possibly be confused with a pointer.
const _: () = assert!((Name::EMPTY_HASH_FIELD & HEAP_OBJECT_TAG) == HEAP_OBJECT_TAG);

const _: () = assert!(Name::EMPTY_HASH_FIELD == 3);

// Verify that a set hash field will not look like a tagged object.
const _: () = assert!(Name::HASH_NOT_COMPUTED_MASK == HEAP_OBJECT_TAG);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackMetadataIterator {
    /// The reason for having a handle and a raw pointer to the meta data is
    /// to have a single iterator implementation for both "handlified" and raw
    /// pointer use cases.
    pub metadata_handle: Handle<FeedbackMetadata>,
    pub metadata: Tagged<FeedbackMetadata>,
    pub cur_slot: FeedbackSlot,
    pub next_slot: FeedbackSlot,
    pub slot_kind: FeedbackSlotKind,
}

impl FeedbackMetadataIterator {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(metadata: Handle<FeedbackMetadata>) -> Self {
        Self {
            metadata_handle: metadata,
            metadata: <Tagged<FeedbackMetadata>>::new(),
            cur_slot: FeedbackSlot::new(),
            next_slot: FeedbackSlot::with_id(0),
            slot_kind: FeedbackSlotKind::Invalid,
        }
    }

    #[inline]
    pub unsafe fn new_tagged(metadata: Tagged<FeedbackMetadata>, no_gc: DisallowGarbageCollection) -> Self {
        Self {
            metadata_handle: Handle::<FeedbackMetadata>::new(),
            metadata,
            cur_slot: FeedbackSlot::new(),
            next_slot: FeedbackSlot::with_id(0),
            slot_kind: FeedbackSlotKind::Invalid,
        }
    }

    /// Returns slot kind of the last slot returned by Next().
    #[inline]
    pub unsafe fn kind(this: *const Self) -> FeedbackSlotKind { (*this).slot_kind }

    #[inline]
    pub unsafe fn metadata(this: *const Self) -> Tagged<FeedbackMetadata> {
        if !(*this).metadata_handle.base.is_null() { (*this).metadata_handle.deref() } else { (*this).metadata }
    }
}

/// NexusConfig adapts the FeedbackNexus to be used on the main thread
/// or a background thread. It controls the actual read and writes of
/// the underlying feedback vector, manages the creation of handles, and
/// expresses capabilities available in the very different contexts of
/// main and background thread. Here are the differences:
///
/// Capability:      MainThread           BackgroundThread
/// Write to vector  Allowed              Not allowed
/// Handle creation  Via Isolate          Via LocalHeap
/// Reads of vector  "Live"               Cached after initial read
/// Thread safety    Exclusive write,     Shared read only
///                  shared read
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NexusConfig {
    pub isolate: *mut Isolate,
    pub local_heap: *mut LocalHeap,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NexusConfigMode {
    MainThread,
    BackgroundThread,
}

impl NexusConfig {
    #[inline]
    pub unsafe fn from_main_thread(isolate: *mut Isolate) -> Self { Self::new(isolate) }

    #[inline]
    pub unsafe fn from_background_thread(isolate: *mut Isolate, local_heap: *mut LocalHeap) -> Self {
        Self::with_local_heap(isolate, local_heap)
    }

    #[inline]
    pub unsafe fn mode(self) -> NexusConfigMode {
        if self.local_heap.is_null() { NexusConfigMode::MainThread } else { NexusConfigMode::BackgroundThread }
    }

    #[inline]
    pub unsafe fn isolate(self) -> *mut Isolate { self.isolate }

    #[inline]
    pub unsafe fn can_write(self) -> bool { matches!(self.mode(), NexusConfigMode::MainThread) }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate, local_heap: std::ptr::null_mut::<LocalHeap>() } }

    #[inline]
    pub unsafe fn with_local_heap(isolate: *mut Isolate, local_heap: *mut LocalHeap) -> Self {
        Self { isolate, local_heap }
    }
}

/// A FeedbackNexus is the combination of a FeedbackVector and a slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackNexus {
    /// The reason for having a vector handle and a raw pointer is that we can and
    /// should use handles during IC miss, but not during GC when we clear ICs. If
    /// you have a handle to the vector that is better because more operations can
    /// be done, like allocation.
    pub vector_handle: Handle<FeedbackVector>,
    pub vector: Tagged<FeedbackVector>,
    pub slot: FeedbackSlot,
    pub kind: FeedbackSlotKind,
    /// When using the background-thread configuration, a cache is used to
    /// guarantee a consistent view of the feedback to FeedbackNexus methods.
    pub feedback_cache: optional_2<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>,
    pub config: NexusConfig,
}

impl FeedbackNexus {
    #[inline]
    pub unsafe fn config(this: *const Self) -> *const NexusConfig { &raw const (*this).config }

    #[inline]
    pub unsafe fn vector(this: *const Self) -> Tagged<FeedbackVector> {
        if (*this).vector_handle.base.is_null() { (*this).vector } else { (*this).vector_handle.deref() }
    }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> FeedbackSlot { (*this).slot }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> FeedbackSlotKind { (*this).kind }

    #[inline]
    pub unsafe fn is_uninitialized(this: *const Self) -> bool {
        matches!(Self::ic_state(this), InlineCacheState::UNINITIALIZED)
    }

    #[inline]
    pub unsafe fn is_megamorphic(this: *const Self) -> bool {
        matches!(Self::ic_state(this), InlineCacheState::MEGAMORPHIC)
    }

    #[inline]
    pub unsafe fn is_cleared(this: *const Self) -> bool {
        let state = Self::ic_state(this);
        !V8_FLAGS.use_ic.to_bool() || matches!(state, InlineCacheState::UNINITIALIZED)
    }

    /// For clone_object ICs
    pub const CLONE_OBJECT_POLYMORPHIC_ENTRY_SIZE: u32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackIterator {
    pub polymorphic_feedback: DirectHandle<WeakFixedArray>,
    pub map: Tagged<Map>,
    pub handler: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    pub done: bool,
    pub index: i32,
    pub state: FeedbackIteratorState,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FeedbackIteratorState {
    Monomorphic,
    Polymorphic,
    Other,
}

impl FeedbackIterator {
    #[inline]
    pub unsafe fn done(this: *mut Self) -> bool { (*this).done }

    #[inline]
    pub unsafe fn map(this: *mut Self) -> Tagged<Map> { (*this).map }

    #[inline]
    pub unsafe fn handler(
        this: *mut Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        (*this).handler
    }

    pub const ENTRY_SIZE: i32 = 2;

    pub const HANDLER_OFFSET: i32 = 1;
}

impl FeedbackMetadata {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        slot_count: i32,
        create_closure_slot_count: i32,
    ) {
        HeapObject::construct(this as *mut HeapObject, AllocationWitness::roots(witness).feedback_metadata_map());
        (*this).slot_count = slot_count;
        (*this).create_closure_slot_count = create_closure_slot_count;
        // Initialize the data section to 0.
        let size = Self::size_for(slot_count, create_closure_slot_count);
        let data_size = size.wrapping_sub(Self::HEADER_SIZE);
        let data_start = HeapObject::address(this as *const HeapObject).wrapping_add(Self::HEADER_SIZE as usize);
        rt::memset(data_start as *mut u8 as *mut rt::c_void, 0i32, data_size as usize);
    }

    /// Get slot_count using an acquire load.
    #[inline]
    pub unsafe fn slot_count_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        AsAtomic32::acquire_load_i32(&raw const (*this).slot_count)
    }

    /// Get create_closure_slot_count using an acquire load.
    #[inline]
    pub unsafe fn create_closure_slot_count_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        AsAtomic32::acquire_load_i32(&raw const (*this).create_closure_slot_count)
    }

    /// Raw accessors to the encoded slot data.
    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> i32 {
        check_lt_2!(
            index as u32,
            Self::word_count(this) as u32,
            c"static_cast<unsigned>(index) < static_cast<unsigned>(word_count())"
        );
        let offset = Self::HEADER_SIZE.wrapping_add(index.wrapping_mul(INT32_SIZE));
        read_unaligned_value::<i32>((this as usize).wrapping_add(offset as usize))
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: i32) {
        let offset = Self::HEADER_SIZE.wrapping_add(index.wrapping_mul(INT32_SIZE));
        write_unaligned_value::<i32>((this as usize).wrapping_add(offset as usize), value);
    }

    /// Garbage collection support.
    /// This includes any necessary padding at the end of the object for pointer
    /// size alignment.
    #[inline]
    pub unsafe fn allocated_size(this: *mut Self) -> i32 {
        Self::size_for(
            Self::slot_count_with_acquire_load_tag(this, ACQUIRE_LOAD),
            Self::create_closure_slot_count_with_acquire_load_tag(this, ACQUIRE_LOAD),
        )
    }

    #[inline]
    pub unsafe fn word_count(this: *const Self) -> i32 { Self::word_count_with_slot_count(Self::slot_count(this)) }

    /// Returns number of feedback vector elements used by given slot kind.
    #[inline]
    pub unsafe fn get_slot_size(kind: FeedbackSlotKind) -> i32 {
        match kind {
            FeedbackSlotKind::ForIn
            | FeedbackSlotKind::InstanceOf
            | FeedbackSlotKind::TypeOf
            | FeedbackSlotKind::CompareOp
            | FeedbackSlotKind::BinaryOp
            | FeedbackSlotKind::Literal => 1,
            FeedbackSlotKind::Call
            | FeedbackSlotKind::CloneObject
            | FeedbackSlotKind::JumpLoop
            | FeedbackSlotKind::LoadProperty
            | FeedbackSlotKind::LoadGlobalInsideTypeof
            | FeedbackSlotKind::LoadGlobalNotInsideTypeof
            | FeedbackSlotKind::LoadKeyed
            | FeedbackSlotKind::HasKeyed
            | FeedbackSlotKind::SetNamedSloppy
            | FeedbackSlotKind::SetNamedStrict
            | FeedbackSlotKind::DefineNamedOwn
            | FeedbackSlotKind::DefineKeyedOwn
            | FeedbackSlotKind::StoreGlobalSloppy
            | FeedbackSlotKind::StoreGlobalStrict
            | FeedbackSlotKind::SetKeyedSloppy
            | FeedbackSlotKind::SetKeyedStrict
            | FeedbackSlotKind::StoreInArrayLiteral
            | FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral
            | FeedbackSlotKind::StringAddAndInternalize => 2,
            FeedbackSlotKind::Invalid => unreachable!(),
        }
    }
}

impl FeedbackVector {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        length: i32,
        shared_function_info: Tagged<SharedFunctionInfo>,
        closure_feedback_cell_array: Tagged<ClosureFeedbackCellArray>,
        parent_feedback_cell: Tagged<FeedbackCell>,
    ) {
        HeapObject::construct(this as *mut HeapObject, AllocationWitness::roots(witness).feedback_vector_map());
        (*this).length = length;
        (*this).invocation_count = atomic::<i32, AtomicBaseTrue<i32>>::from_d(0);
        (*this).invocation_count_before_stable = atomic::<u8, AtomicBaseTrue<u8>>::from_d(0);
        (*this).osr_state = OsrState::new();
        (*this).flags = FeedbackVectorFlags::new();
        <TaggedMember<SharedFunctionInfo>>::construct_with_witness::<Tagged<SharedFunctionInfo>>(
            &raw mut (*this).shared_function_info,
            witness,
            shared_function_info,
        );
        <TaggedMember<ClosureFeedbackCellArray>>::construct_with_witness::<Tagged<ClosureFeedbackCellArray>>(
            &raw mut (*this).closure_feedback_cell_array,
            witness,
            closure_feedback_cell_array,
        );
        <TaggedMember<FeedbackCell>>::construct_with_witness::<Tagged<FeedbackCell>>(
            &raw mut (*this).parent_feedback_cell,
            witness,
            parent_feedback_cell,
        );
        // TODO(leszeks): Initialize based on the feedback metadata.
        memset_tagged_slot_base::<CompressedMaybeObjectSlot>(Self::slots_start(this).base, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_read_only::<Undefined>(AllocationWitness::roots(witness).undefined_value()), length as usize);
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { *SafeHeapObjectSize::value_move(&mut Self::length(this)) == 0 }

    #[inline]
    pub unsafe fn metadata(this: *const Self) -> Tagged<FeedbackMetadata> {
        SharedFunctionInfo::feedback_metadata(Self::shared_function_info(this).arrow())
    }

    #[inline]
    pub unsafe fn metadata_with_tag(this: *const Self, tag: AcquireLoadTag) -> Tagged<FeedbackMetadata> {
        SharedFunctionInfo::feedback_metadata_with_acquire_load_tag(
            Self::shared_function_info(this).arrow(),
            ACQUIRE_LOAD,
        )
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> SafeHeapObjectSize { SafeHeapObjectSize::new((*this).length as u32) }

    #[inline]
    pub unsafe fn invocation_count(this: *const Self) -> i32 {
        __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
            &raw const (*this).invocation_count.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn invocation_count_with_relaxed_load_tag(this: *const Self, p1: RelaxedLoadTag) -> i32 {
        __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
            &raw const (*this).invocation_count.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_invocation_count(this: *mut Self, value: i32, p2: RelaxedStoreTag) {
        __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::store(
            &raw mut (*this).invocation_count.base.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn clear_invocation_count(this: *mut Self, tag: RelaxedStoreTag) {
        Self::set_invocation_count(this, 0, tag);
    }

    #[inline]
    pub unsafe fn invocation_count_before_stable(this: *const Self) -> u8 {
        __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(
            &raw const (*this).invocation_count_before_stable.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn invocation_count_before_stable_with_relaxed_load_tag(this: *const Self, p1: RelaxedLoadTag) -> u8 {
        __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(
            &raw const (*this).invocation_count_before_stable.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_invocation_count_before_stable(this: *mut Self, value: u8, p2: RelaxedStoreTag) {
        __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::store(
            &raw mut (*this).invocation_count_before_stable.base.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn osr_state(this: *const Self) -> OsrState { (*this).osr_state }

    #[inline]
    pub unsafe fn set_osr_state(this: *mut Self, value: OsrState) { (*this).osr_state = value; }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> FeedbackVectorFlags { (*this).flags }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: FeedbackVectorFlags) { (*this).flags = value; }

    #[inline]
    pub unsafe fn shared_function_info(this: *const Self) -> Tagged<SharedFunctionInfo> {
        (*this).shared_function_info.load()
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array(this: *const Self) -> Tagged<ClosureFeedbackCellArray> {
        (*this).closure_feedback_cell_array.load()
    }

    #[inline]
    pub unsafe fn parent_feedback_cell(this: *const Self) -> Tagged<FeedbackCell> {
        (*this).parent_feedback_cell.load()
    }

    /// Relaxed tail access, used internally by Get/SynchronizedGet/Set.
    #[inline]
    pub unsafe fn raw_feedback_slots_with_i(
        this: *const Self,
        i: i32,
        p2: RelaxedLoadTag,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        <TaggedMember<MaybeObject>>::relaxed_load::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >((Self::raw_feedback_slots(this) as *const TaggedMember<MaybeObject>).offset(i as isize))
    }

    #[inline]
    pub unsafe fn set_raw_feedback_slots(
        this: *mut Self,
        i: i32,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        p3: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<MaybeObject>>::relaxed_store::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(
            (Self::raw_feedback_slots_mut(this) as *mut TaggedMember<MaybeObject>).offset(i as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn osr_urgency(this: *const Self) -> i32 { Self::osr_state(this).osr_urgency() as i32 }

    #[inline]
    pub unsafe fn set_osr_urgency(this: *mut Self, urgency: i32) {
        const { assert!(Self::MAX_OSR_URGENCY <= BitField::<u32, 0, 3, u8>::MAX as i32) };
        Self::set_osr_state(this, Self::osr_state(this).with_osr_urgency(urgency as u32));
    }

    #[inline]
    pub unsafe fn reset_osr_urgency(this: *mut Self) { Self::set_osr_urgency(this, 0); }

    #[inline]
    pub unsafe fn maybe_has_optimized_osr_code(this: *const Self) -> bool {
        Self::maybe_has_maglev_osr_code(this) || Self::maybe_has_turbofan_osr_code(this)
    }

    /// Whether this vector may contain cached optimized osr code for *any* slot.
    /// May diverge from the state of the world; the invariant is that if
    /// `maybe_has(maglev|turbofan)_osr_code` is false, no optimized osr code
    /// exists.
    #[inline]
    pub unsafe fn maybe_has_maglev_osr_code(this: *const Self) -> bool {
        Self::osr_state(this).maybe_has_maglev_osr_code()
    }

    #[inline]
    pub unsafe fn maybe_has_turbofan_osr_code(this: *const Self) -> bool {
        Self::osr_state(this).maybe_has_turbofan_osr_code()
    }

    #[inline]
    pub unsafe fn set_maybe_has_optimized_osr_code(this: *mut Self, value: bool, code_kind: CodeKind) {
        if matches!(code_kind, CodeKind::MAGLEV) {
            check_3!(V8_FLAGS.maglev_osr, c"v8_flags.maglev_osr");
            Self::set_osr_state(this, Self::osr_state(this).with_maybe_has_maglev_osr_code(value));
        } else {
            let _cmp = cmp_eq_impl_code_kind(code_kind, CodeKind::TURBOFAN_JS);
            rt::check!(_cmp, v8_fatal, c"code_kind == CodeKind::TURBOFAN_JS");
            Self::set_osr_state(this, Self::osr_state(this).with_maybe_has_turbofan_osr_code(value));
        }
    }

    #[inline]
    pub unsafe fn interrupt_budget_reset_by_ic_change(this: *const Self) -> bool {
        Self::flags(this).interrupt_budget_reset_by_ic_change()
    }

    #[inline]
    pub unsafe fn set_interrupt_budget_reset_by_ic_change(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).with_interrupt_budget_reset_by_ic_change(value));
    }

    #[inline]
    pub unsafe fn tiering_in_progress(this: *const Self) -> bool { Self::flags(this).tiering_in_progress() }

    /// Optimized OSR'd code is cached in JumpLoop feedback vector slots. The
    /// slots either contain a Code object or the cleared_value.
    ///
    /// These all run on the main thread only, which is the sole writer of feedback
    /// slots, so reading a slot needs no synchronization. Writing one does:
    /// background compilation threads read JumpLoop slots as a pair under
    /// feedback_vector_access (NexusConfig::get_feedback_pair), so every write has
    /// to hold that mutex. Note that get_optimized_osr_code writes too: it clears the
    /// slot if the cached code was deoptimized.
    #[inline]
    pub unsafe fn get_optimized_osr_code(
        this: *mut Self,
        isolate: *mut Isolate,
        bytecode: Handle<BytecodeArray>,
        slot: FeedbackSlot,
    ) -> optional<Tagged<Code>> {
        // Since this is only called in the main thread, we don't need to take the
        // mutex for reading.
        let maybe_code = Self::get(this, slot);
        if maybe_code.base.is_cleared_weak() {
            return optional::new();
        }
        let code = CodeWrapper::code(
            cast::<TaggedHeapObject, Tagged<CodeWrapper>, CodeWrapper, HeapObject>(
                maybe_code.base.get_heap_object_weak(),
            )
            .arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        );
        if !Code::marked_for_deoptimization(code.arrow()) {
            return optional::from_v(code);
        }
        {
            // Clear the cached Code object if deoptimized.
            // TODO(jgruber): Add tracing.
            let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::feedback_vector_access(isolate)));
            Self::set(this, slot, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(cleared_value()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        // recompute_optimized_osr_code_flags can take the mutex again, so it has to run
        // after releasing it above.
        if !bytecode.base.is_null() {
            Self::recompute_optimized_osr_code_flags(this, isolate, bytecode);
        }
        optional::new()
    }

    /// Acquires feedback_vector_access whenever it has to clear a slot, so it must
    /// not be called while holding it.
    #[inline]
    pub unsafe fn recompute_optimized_osr_code_flags(
        this: *mut Self,
        isolate: *mut Isolate,
        bytecode_array: Handle<BytecodeArray>,
    ) {
        let mut turbofan = false;
        let mut maglev = false;
        rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
        while !BytecodeArrayIterator::done(it) {
            'next: {
                if !matches!(BytecodeArrayIterator::current_bytecode(it), Bytecode::JumpLoop) {
                    break 'next;
                }
                let mut code = Self::get_optimized_osr_code(
                    this,
                    isolate,
                    Handle::<BytecodeArray>::new(),
                    BytecodeArrayIterator::get_slot_operand(it, 2),
                );
                if code.to_bool() {
                    turbofan |= Code::is_turbofanned((*optional::<Tagged<Code>>::deref_mut(&raw mut code)).arrow());
                    maglev |= Code::is_maglevved((*optional::<Tagged<Code>>::deref_mut(&raw mut code)).arrow());
                }
            }
            BytecodeArrayIterator::advance(it);
        }
        if !maglev && Self::maybe_has_maglev_osr_code(this) {
            Self::set_maybe_has_optimized_osr_code(this, false, CodeKind::MAGLEV);
        }
        if !turbofan && Self::maybe_has_turbofan_osr_code(this) {
            Self::set_maybe_has_optimized_osr_code(this, false, CodeKind::TURBOFAN_JS);
        }
    }

    /// Conversion from an integer index to the underlying array to a slot.
    /// Conversion from an integer index to either a slot or an ic slot.
    #[inline]
    pub unsafe fn to_slot(index: isize) -> FeedbackSlot {
        if index == FeedbackSlot::invalid().to_int() as isize {
            return FeedbackSlot::new();
        }
        FeedbackSlot::with_id(index as i32)
    }

    #[inline]
    pub unsafe fn get(
        this: *const Self,
        slot: FeedbackSlot,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let value = Self::raw_feedback_slots_with_i(this, Self::get_index(slot), RELAXED_LOAD);
        value
    }

    #[inline]
    pub unsafe fn closure_feedback_cell(this: *const Self, index: i32) -> Tagged<FeedbackCell> {
        <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::get_2(
            Self::closure_feedback_cell_array(this).arrow()
                as *const TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
            index as u32,
        )
    }

    /// Use only for 1-sized slots. For longer slots, use FeedbackNexus helpers.
    #[inline]
    pub unsafe fn synchronized_get(
        this: *const Self,
        slot: FeedbackSlot,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let i = slot.to_int();
        // See comment in synchronized_set.
        let value = <TaggedMember<MaybeObject>>::acquire_load::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >((Self::raw_feedback_slots(this) as *const TaggedMember<MaybeObject>).offset(i as isize));
        value
    }

    #[inline]
    pub unsafe fn synchronized_set(
        this: *mut Self,
        slot: FeedbackSlot,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        let i = slot.to_int();
        // Release-acquire semantics are only used for C++ accesses to slots of size
        // 1. Longer slots are read as a group under the feedback_vector_access mutex
        // (NexusConfig::get_feedback_pair), so C++ writes must hold that mutex.
        //
        // Generated code is an exception and accesses slots without the mutex or
        // release-acquire; its safety has to be checked case-by-case.
        //
        // Note that only the first slot of a group has a kind; accessing any of the
        // following ones returns FeedbackSlotKind::kInvalid and fails the DCHECK_NE
        // below.
        <TaggedMember<MaybeObject>>::release_store::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(
            (Self::raw_feedback_slots_mut(this) as *mut TaggedMember<MaybeObject>).offset(i as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// Private for initializing stores in FeedbackVector::New().
    #[inline]
    pub unsafe fn set(
        this: *mut Self,
        slot: FeedbackSlot,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        Self::set_raw_feedback_slots(this, Self::get_index(slot), value, RELAXED_STORE, mode);
    }

    /// Gives access to raw memory which stores the array's data.
    #[inline]
    pub unsafe fn slots_start(this: *mut Self) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new(Self::raw_feedback_slots_mut(this) as *mut TaggedMember<MaybeObject> as usize)
    }
}

/// Helper function to transform the feedback to BinaryOperationHint.
#[inline]
pub unsafe fn binary_operation_hint_from_feedback(type_feedback: i32) -> BinaryOperationHint {
    match BinaryOperationFeedbackType::try_from_raw(type_feedback as u32) {
        Some(BinaryOperationFeedbackType::None) => BinaryOperationHint::None,
        Some(BinaryOperationFeedbackType::SignedSmall) => BinaryOperationHint::SignedSmall,
        Some(BinaryOperationFeedbackType::SignedSmallInputs) => BinaryOperationHint::SignedSmallInputs,
        Some(BinaryOperationFeedbackType::AdditiveSafeInteger) => BinaryOperationHint::AdditiveSafeInteger,
        Some(BinaryOperationFeedbackType::Number) => BinaryOperationHint::Number,
        Some(BinaryOperationFeedbackType::NumberOrOddball) => BinaryOperationHint::NumberOrOddball,
        Some(BinaryOperationFeedbackType::String) => BinaryOperationHint::String,
        Some(BinaryOperationFeedbackType::StringOrStringWrapper) => BinaryOperationHint::StringOrStringWrapper,
        Some(BinaryOperationFeedbackType::BigInt) => BinaryOperationHint::BigInt,
        Some(BinaryOperationFeedbackType::BigInt64) => BinaryOperationHint::BigInt64,
        _ => BinaryOperationHint::Any,
    }
}

/// Helper function to transform the feedback to CompareOperationHint.
pub unsafe fn is<const FEEDBACK: u32>(type_feedback: i32) -> bool { (type_feedback & !(FEEDBACK as i32)) == 0 }

#[inline]
pub unsafe fn compare_operation_hint_from_feedback(type_feedback: i32) -> CompareOperationHint {
    if is::<{ CompareOperationFeedbackType::None as u32 }>(type_feedback) {
        return CompareOperationHint::None;
    }
    if is::<{ CompareOperationFeedbackType::SignedSmall as u32 }>(type_feedback) {
        return CompareOperationHint::SignedSmall;
    } else if is::<{ CompareOperationFeedbackType::Number as u32 }>(type_feedback) {
        return CompareOperationHint::Number;
    } else if is::<{ CompareOperationFeedbackType::NumberOrBoolean as u32 }>(type_feedback) {
        return CompareOperationHint::NumberOrBoolean;
    } else if is::<{ CompareOperationFeedbackType::NumberOrOddball as u32 }>(type_feedback) {
        return CompareOperationHint::NumberOrOddball;
    }
    if is::<{ CompareOperationFeedbackType::InternalizedString as u32 }>(type_feedback) {
        return CompareOperationHint::InternalizedString;
    } else if is::<{ CompareOperationFeedbackType::String as u32 }>(type_feedback) {
        return CompareOperationHint::String;
    } else if is::<{ CompareOperationFeedbackType::StringOrOddball as u32 }>(type_feedback)
        && !is::<{ CompareOperationFeedbackType::Oddball as u32 }>(type_feedback)
    {
        // Don't return the string_or_oddball feedback for pure oddball comparisons,
        // that would be too confusing.
        return CompareOperationHint::StringOrOddball;
    }
    if is::<{ CompareOperationFeedbackType::Receiver as u32 }>(type_feedback) {
        return CompareOperationHint::Receiver;
    } else if is::<{ CompareOperationFeedbackType::ReceiverOrNullOrUndefined as u32 }>(type_feedback) {
        return CompareOperationHint::ReceiverOrNullOrUndefined;
    }
    if is::<{ CompareOperationFeedbackType::BigInt64 as u32 }>(type_feedback) {
        return CompareOperationHint::BigInt64;
    } else if is::<{ CompareOperationFeedbackType::BigInt as u32 }>(type_feedback) {
        return CompareOperationHint::BigInt;
    }
    if is::<{ CompareOperationFeedbackType::Symbol as u32 }>(type_feedback) {
        return CompareOperationHint::Symbol;
    }
    CompareOperationHint::Any
}

/// Helper function to transform the feedback to ForInHint.
#[inline]
pub unsafe fn for_in_hint_from_feedback(type_feedback: ForInFeedback) -> ForInHint {
    match type_feedback {
        ForInFeedback::None => ForInHint::None,
        ForInFeedback::EnumCacheKeys => ForInHint::EnumCacheKeys,
        ForInFeedback::EnumCacheKeysAndIndices => ForInHint::EnumCacheKeysAndIndices,
        ForInFeedback::EnumeratorHolder | ForInFeedback::Any => ForInHint::Any,
    }
}

impl FeedbackVector {
    /// The object that indicates an uninitialized cache.
    #[inline]
    pub unsafe fn uninitialized_sentinel(isolate: *mut Isolate) -> DirectHandle<Symbol> {
        DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::uninitialized_symbol::<Isolate>(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>))
    }

    /// The object that indicates a megamorphic state.
    #[inline]
    pub unsafe fn megamorphic_sentinel(isolate: *mut Isolate) -> Handle<Symbol> {
        FactoryBase::<Factory>::megamorphic_symbol::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
    }

    /// The object that indicates a MegaDOM state.
    #[inline]
    pub unsafe fn mega_dom_sentinel(isolate: *mut Isolate) -> DirectHandle<Symbol> {
        DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::mega_dom_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    }

    /// A raw version of the uninitialized sentinel that's safe to read during
    /// garbage collection (e.g., for patching the cache).
    #[inline]
    pub unsafe fn raw_uninitialized_sentinel(isolate: *mut Isolate) -> Tagged<Symbol> {
        <Tagged<Symbol>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).uninitialized_symbol())
    }
}

impl FeedbackMetadataIterator {
    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool {
        (*this).next_slot.to_int() < FeedbackMetadata::slot_count(Self::metadata(this).arrow())
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> FeedbackSlot {
        (*this).cur_slot = (*this).next_slot;
        (*this).slot_kind = FeedbackMetadata::get_kind(Self::metadata(this).arrow(), (*this).cur_slot);
        (*this).next_slot = FeedbackSlot::with_id((*this).next_slot.to_int().wrapping_add(Self::entry_size(this)));
        (*this).cur_slot
    }

    /// Returns entry size of the last slot returned by Next().
    #[inline]
    pub unsafe fn entry_size(this: *const Self) -> i32 { FeedbackMetadata::get_slot_size(Self::kind(this)) }
}

impl NexusConfig {
    pub unsafe fn new_handle<T: Copy>(self, object: Tagged<T>) -> Handle<T> {
        if matches!(self.mode(), NexusConfigMode::MainThread) {
            return handle::<Tagged<T>, T>(object, self.isolate);
        }
        handle_local_heap::<Tagged<T>, T>(object, self.local_heap)
    }

    #[inline]
    pub unsafe fn get_feedback(
        self,
        vector: Tagged<FeedbackVector>,
        slot: FeedbackSlot,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        FeedbackVector::synchronized_get(vector.arrow(), slot)
    }

    #[inline]
    pub unsafe fn set_feedback(
        self,
        vector: Tagged<FeedbackVector>,
        slot: FeedbackSlot,
        feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        FeedbackVector::synchronized_set(vector.arrow(), slot, feedback, mode);
    }
}

impl FeedbackNexus {
    #[inline]
    pub unsafe fn uninitialized_sentinel(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged::<Symbol>(
            FeedbackVector::uninitialized_sentinel((*Self::config(this)).isolate()).deref(),
        )
    }

    #[inline]
    pub unsafe fn megamorphic_sentinel(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged::<Symbol>(
            FeedbackVector::megamorphic_sentinel((*Self::config(this)).isolate()).deref(),
        )
    }

    #[inline]
    pub unsafe fn mega_dom_sentinel(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged::<Symbol>(
            FeedbackVector::mega_dom_sentinel((*Self::config(this)).isolate()).deref(),
        )
    }

    /// Helpers to maintain feedback_cache.
    #[inline]
    pub unsafe fn from_handle(
        this: *const Self,
        slot: MaybeObjectDirectHandle,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        if slot.is_null() {
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(cleared_value())
        } else {
            slot.deref()
        }
    }

    #[inline]
    pub unsafe fn to_handle(
        this: *const Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> MaybeObjectHandle {
        if value.base.is_cleared_weak() {
            MaybeObjectHandle::new()
        } else {
            NexusConfig::new_handle_maybe_object(Self::config(this), value)
        }
    }

    #[inline]
    pub unsafe fn get_feedback(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let pair = Self::get_feedback_pair(this);
        pair.first
    }

    #[inline]
    pub unsafe fn get_feedback_extra(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let pair = Self::get_feedback_pair(this);
        pair.second
    }

    #[inline]
    pub unsafe fn get_feedback_pair(this: *const Self) -> PairMaybeObject {
        if matches!((*Self::config(this)).mode(), NexusConfigMode::BackgroundThread)
            && OptionalStorageBaseMaybeObjectHandle::has_value_2(
                &raw const (*(this as *mut Self)).feedback_cache.base.base.base.base.base,
            )
        {
            return make_pair::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(Self::from_handle(this, MaybeObjectDirectHandle::from_maybe_object_handle((*optional_2::<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>::arrow_mut(&raw mut (*(this as *mut Self)).feedback_cache)).first)), Self::from_handle(this, MaybeObjectDirectHandle::from_maybe_object_handle((*optional_2::<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>::arrow_mut(&raw mut (*(this as *mut Self)).feedback_cache)).second)));
        }
        let pair: PairMaybeObject = if FeedbackMetadata::get_slot_size(Self::kind(this)) == 2 {
            NexusConfig::get_feedback_pair(Self::config(this), Self::vector(this), Self::slot(this))
        } else {
            make_pair::<
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            >(
                (*Self::config(this)).get_feedback(Self::vector(this), Self::slot(this)),
                TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::new(),
            )
        };
        if matches!((*Self::config(this)).mode(), NexusConfigMode::BackgroundThread)
            && !OptionalStorageBaseMaybeObjectHandle::has_value_2(
                &raw const (*(this as *mut Self)).feedback_cache.base.base.base.base.base,
            )
        {
            optional_2::<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>::assign_v_maybe_object_handle(&raw mut (*(this as *mut Self)).feedback_cache, &mut make_pair::<MaybeObjectHandle, MaybeObjectHandle>(Self::to_handle(this, pair.first), Self::to_handle(this, pair.second)));
        }
        pair
    }

    #[inline]
    pub unsafe fn set_feedback_smi(this: *mut Self, feedback: TaggedSmi, mode: WriteBarrierMode) {
        (*Self::config(this)).set_feedback(
            Self::vector(this),
            Self::slot(this),
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                feedback,
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_feedback_maybe_object(
        this: *mut Self,
        feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        (*Self::config(this)).set_feedback(Self::vector(this), Self::slot(this), feedback, mode);
    }

    #[inline]
    pub unsafe fn set_feedback_with_feedback_extra<T: Copy, U: Copy, FeedbackType: Copy, FeedbackExtraType: Copy>(
        this: *mut Self,
        feedback: T,
        mode: WriteBarrierMode,
        feedback_extra: U,
        mode_extra: WriteBarrierMode,
    ) where
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>:
            api::New<T, FeedbackType> + api::New<U, FeedbackExtraType>,
    {
        NexusConfig::set_feedback_pair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            <TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as api::New<
                T,
                FeedbackType,
            >>::new(feedback),
            mode,
            <TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as api::New<
                U,
                FeedbackExtraType,
            >>::new(feedback_extra),
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn set_feedback_with_feedback_extra_maybe_object<T: Copy, FeedbackType: Copy>(
        this: *mut Self,
        feedback: T,
        mode: WriteBarrierMode,
        feedback_extra: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode_extra: WriteBarrierMode,
    ) where
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>:
            api::New<T, FeedbackType>,
    {
        NexusConfig::set_feedback_pair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            <TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as api::New<
                T,
                FeedbackType,
            >>::new(feedback),
            mode,
            feedback_extra,
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn set_feedback_with_feedback_extra_maybe_object_2<T: Copy, FeedbackExtraType: Copy>(
        this: *mut Self,
        feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
        feedback_extra: T,
        mode_extra: WriteBarrierMode,
    ) where
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>:
            api::New<T, FeedbackExtraType>,
    {
        NexusConfig::set_feedback_pair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            feedback,
            mode,
            <TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as api::New<
                T,
                FeedbackExtraType,
            >>::new(feedback_extra),
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn set_feedback_extra<T: Copy, FeedbackExtraType: Copy>(
        this: *mut Self,
        feedback_extra: T,
        mode_extra: WriteBarrierMode,
    ) where
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>:
            api::New<T, FeedbackExtraType>,
    {
        NexusConfig::set_feedback_extra(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            <TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as api::New<
                T,
                FeedbackExtraType,
            >>::new(feedback_extra),
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn set_feedback_with_feedback_extra_maybe_object_maybe_object(
        this: *mut Self,
        feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
        feedback_extra: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::set_feedback_pair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            feedback,
            mode,
            feedback_extra,
            mode_extra,
        );
    }

    /// Used to obtain maps and handlers. This is used by compilers to get all the
    /// feedback stored in the vector.
    pub unsafe fn iterate_maps_with_uncleared_handler(
        this: *const Self,
        function: impl Fn(DirectHandle<Map>, MaybeObjectDirectHandle) + Copy,
    ) {
        // We don't need DisallowGarbageCollection here: accessing it.map() and
        // it.handle() is safe between it.Advance() and a potential GC call in
        // function(). The it itself is not invalidated, since it holds the
        // polymorphic array by handle.
        // TODO(370727490): Make the FeedbackIterator GC safe (e.g. look up
        // map/handler in the feedback array on-demand).
        {
            rt::local!(it = FeedbackIterator::construct(this));
            while !FeedbackIterator::done(it) {
                let map = DirectHandle::<Map>::from_handle(
                    (*Self::config(this)).new_handle::<Map>(FeedbackIterator::map(it)),
                );
                let handler_obj = FeedbackIterator::handler(it);
                if !handler_obj.base.is_cleared_weak() {
                    function(
                        map,
                        MaybeObjectDirectHandle::from_maybe_object_handle(NexusConfig::new_handle_maybe_object(
                            Self::config(this),
                            handler_obj,
                        )),
                    );
                }
                FeedbackIterator::advance(it);
            }
        }
    }

    #[inline]
    pub unsafe fn get_load_ic_handler_for_storage_offset(
        storage_offset: i32,
        is_inobject: bool,
        is_double: bool,
    ) -> Builtin {
        if is_double {
            return builtin::LoadICDoubleFieldBaseline;
        }
        if is_inobject {
            let in_object_index = storage_offset.wrapping_sub(JSObject::HEADER_SIZE / TAGGED_SIZE) as u32;
            // Currently we have eight handlers that support loading in-object field
            // with fixed index 0~7.
            let max_index: u32 = 7;
            if in_object_index > max_index {
                return builtin::LoadICInObjectNonDoubleFieldBaseline;
            }
            const {
                assert!(
                    builtin::LoadICInObjectNonDoubleFieldBaseline as isize + 1 + 0
                        == builtin::LoadICInObjectNonDoubleField0Baseline as isize
                )
            };
            const {
                assert!(
                    builtin::LoadICInObjectNonDoubleFieldBaseline as isize + 2
                        == builtin::LoadICInObjectNonDoubleField1Baseline as isize
                )
            };
            const {
                assert!(
                    builtin::LoadICInObjectNonDoubleFieldBaseline as isize + 1 + 2
                        == builtin::LoadICInObjectNonDoubleField2Baseline as isize
                )
            };
            const {
                assert!(
                    builtin::LoadICInObjectNonDoubleFieldBaseline as isize + 1 + 3
                        == builtin::LoadICInObjectNonDoubleField3Baseline as isize
                )
            };
            const {
                assert!(
                    builtin::LoadICInObjectNonDoubleFieldBaseline as isize + 1 + 4
                        == builtin::LoadICInObjectNonDoubleField4Baseline as isize
                )
            };
            const {
                assert!(
                    builtin::LoadICInObjectNonDoubleFieldBaseline as isize + 1 + 5
                        == builtin::LoadICInObjectNonDoubleField5Baseline as isize
                )
            };
            const {
                assert!(
                    builtin::LoadICInObjectNonDoubleFieldBaseline as isize + 1 + 6
                        == builtin::LoadICInObjectNonDoubleField6Baseline as isize
                )
            };
            const {
                assert!(
                    builtin::LoadICInObjectNonDoubleFieldBaseline as isize + 1 + 7
                        == builtin::LoadICInObjectNonDoubleField7Baseline as isize
                )
            };
            let builtin_id =
                builtin::LoadICInObjectNonDoubleFieldBaseline.wrapping_add(in_object_index as i32).wrapping_add(1);
            builtin_id
        } else {
            let out_of_object_index =
                storage_offset.wrapping_sub(FixedArray::offset_of_data_start_fixed_array() / TAGGED_SIZE) as u32;
            // Currently we have four handlers that support loading out-of-object
            // field with fixed index 0~3.
            let max_index: u32 = 3;
            if out_of_object_index > max_index {
                return builtin::LoadICOutOfObjectNonDoubleFieldBaseline;
            }
            const {
                assert!(
                    builtin::LoadICOutOfObjectNonDoubleFieldBaseline as isize + 1 + 0
                        == builtin::LoadICOutOfObjectNonDoubleField0Baseline as isize
                )
            };
            const {
                assert!(
                    builtin::LoadICOutOfObjectNonDoubleFieldBaseline as isize + 2
                        == builtin::LoadICOutOfObjectNonDoubleField1Baseline as isize
                )
            };
            const {
                assert!(
                    builtin::LoadICOutOfObjectNonDoubleFieldBaseline as isize + 1 + 2
                        == builtin::LoadICOutOfObjectNonDoubleField2Baseline as isize
                )
            };
            const {
                assert!(
                    builtin::LoadICOutOfObjectNonDoubleFieldBaseline as isize + 1 + 3
                        == builtin::LoadICOutOfObjectNonDoubleField3Baseline as isize
                )
            };
            let builtin_id = builtin::LoadICOutOfObjectNonDoubleFieldBaseline
                .wrapping_add(out_of_object_index as i32)
                .wrapping_add(1);
            builtin_id
        }
    }
}

impl FeedbackVectorSpec {
    pub unsafe fn add_slot(this: *mut Self, kind: FeedbackSlotKind) -> FeedbackSlot {
        let slot = Self::slot_count(this);
        let entries_per_slot = FeedbackMetadata::get_slot_size(kind);
        Self::append(this, kind);
        for _ in 1..entries_per_slot {
            Self::append(this, FeedbackSlotKind::Invalid);
        }
        FeedbackSlot::with_id(slot)
    }
}

pub unsafe fn is_property_name_feedback(
    feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    let mut heap_object = TaggedHeapObject::new();
    if !feedback.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) {
        return false;
    }
    if is_string_heap_object(heap_object) {
        return true;
    }
    if !is_symbol_heap_object(heap_object) {
        return false;
    }
    let symbol = cast::<TaggedHeapObject, Tagged<Symbol>, Symbol, HeapObject>(heap_object);
    let roots = get_read_only_roots();
    symbol.base.base.ne(roots.uninitialized_symbol().base.base.base)
        && symbol.base.base.ne(roots.mega_dom_symbol().base.base.base)
        && symbol.base.base.ne(roots.megamorphic_symbol().base.base.base)
}

pub unsafe fn print_feedback_slot_kind(os: *mut ostream, kind: FeedbackSlotKind) -> *mut ostream {
    print_str(os, FeedbackMetadata::kind2_string(kind))
}

impl FeedbackMetadata {
    pub unsafe fn get_kind(this: *const Self, slot: FeedbackSlot) -> FeedbackSlotKind {
        let index = BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::index::<
            { BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::ITEMS_PER_WORD },
        >(0, slot.to_int());
        let data = Self::get(this, index);
        BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::decode(data as u32, slot.to_int())
    }

    pub unsafe fn set_kind(this: *mut Self, slot: FeedbackSlot, kind: FeedbackSlotKind) {
        let index = BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::index::<
            { BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::ITEMS_PER_WORD },
        >(0, slot.to_int());
        let data = Self::get(this, index);
        let new_data = BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::encode(data as u32, slot.to_int(), kind) as i32;
        Self::set(this, index, new_data);
    }

    pub unsafe fn get_create_closure_parameter_count(this: *const Self, index: i32) -> u16 {
        let offset = Self::HEADER_SIZE
            .wrapping_add(Self::word_count(this).wrapping_mul(INT32_SIZE))
            .wrapping_add(index.wrapping_mul(UINT16_SIZE));
        HeapObject::read_field::<u16>(this as *const HeapObject, offset as usize)
    }

    pub unsafe fn set_create_closure_parameter_count(this: *mut Self, index: i32, parameter_count: u16) {
        let offset = Self::HEADER_SIZE
            .wrapping_add(Self::word_count(this).wrapping_mul(INT32_SIZE))
            .wrapping_add(index.wrapping_mul(UINT16_SIZE));
        HeapObject::write_field::<u16>(this as *const HeapObject, offset as usize, parameter_count);
    }

    /// If {spec} is null, then it is considered empty.
    pub unsafe fn make<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        spec_: *const FeedbackVectorSpec,
    ) -> Handle<Self>
    where
        IsolateT: ast_value_factory::Factory<T> + RootsTable,
        FactoryBase<T>: factory_base::Isolate<IsolateT> + factory_base::ReadOnlyRoots,
        T: AllocateRaw,
        *const Self: factory_base::Handle<IsolateT, Self>,
    {
        let factory = <IsolateT as ast_value_factory::Factory<T>>::factory(isolate);
        let slot_count = FeedbackVectorSpec::slot_count(spec_);
        let create_closure_slot_count = FeedbackVectorSpec::create_closure_slot_count(spec_);
        if slot_count == 0 && create_closure_slot_count == 0 {
            return FactoryBase::<T>::empty_feedback_metadata::<IsolateT>(factory as *mut FactoryBase<T>);
        }
        let metadata = FactoryBase::<T>::new_feedback_metadata::<IsolateT>(
            factory as *mut FactoryBase<T>,
            slot_count,
            create_closure_slot_count,
            AllocationType::Old,
        );
        // Initialize the slots. The raw data section has already been pre-zeroed in
        // new_feedback_metadata.
        for i in 0..slot_count {
            let slot = FeedbackSlot::with_id(i);
            let kind = FeedbackVectorSpec::get_kind(spec_, slot);
            Self::set_kind(metadata.arrow().arrow(), slot, kind);
        }
        for i in 0..create_closure_slot_count {
            let parameter_count = FeedbackVectorSpec::get_create_closure_parameter_count(spec_, i);
            Self::set_create_closure_parameter_count(metadata.arrow().arrow(), i, parameter_count);
        }
        metadata
    }

    pub unsafe fn spec_differs_from(this: *const Self, other_spec: *const FeedbackVectorSpec) -> bool {
        if FeedbackVectorSpec::slot_count(other_spec) != Self::slot_count(this) {
            return true;
        }
        let slots = Self::slot_count(this);
        let mut i: i32 = 0;
        while i < slots {
            let slot = FeedbackSlot::with_id(i);
            let kind = Self::get_kind(this, slot);
            let entry_size = Self::get_slot_size(kind);
            if kind != FeedbackVectorSpec::get_kind(other_spec, slot) {
                return true;
            }
            i = i.wrapping_add(entry_size);
        }
        false
    }

    pub unsafe fn kind2_string(kind: FeedbackSlotKind) -> *const i8 {
        match kind {
            FeedbackSlotKind::Invalid => c"Invalid".as_ptr(),
            FeedbackSlotKind::Call => c"Call".as_ptr(),
            FeedbackSlotKind::LoadProperty => c"LoadProperty".as_ptr(),
            FeedbackSlotKind::LoadGlobalInsideTypeof => c"LoadGlobalInsideTypeof".as_ptr(),
            FeedbackSlotKind::LoadGlobalNotInsideTypeof => c"LoadGlobalNotInsideTypeof".as_ptr(),
            FeedbackSlotKind::LoadKeyed => c"LoadKeyed".as_ptr(),
            FeedbackSlotKind::HasKeyed => c"HasKeyed".as_ptr(),
            FeedbackSlotKind::SetNamedSloppy => c"SetNamedSloppy".as_ptr(),
            FeedbackSlotKind::SetNamedStrict => c"SetNamedStrict".as_ptr(),
            FeedbackSlotKind::DefineNamedOwn => c"DefineNamedOwn".as_ptr(),
            FeedbackSlotKind::DefineKeyedOwn => c"DefineKeyedOwn".as_ptr(),
            FeedbackSlotKind::StoreGlobalSloppy => c"StoreGlobalSloppy".as_ptr(),
            FeedbackSlotKind::StoreGlobalStrict => c"StoreGlobalStrict".as_ptr(),
            FeedbackSlotKind::SetKeyedSloppy => c"StoreKeyedSloppy".as_ptr(),
            FeedbackSlotKind::SetKeyedStrict => c"StoreKeyedStrict".as_ptr(),
            FeedbackSlotKind::StoreInArrayLiteral => c"StoreInArrayLiteral".as_ptr(),
            FeedbackSlotKind::BinaryOp => c"BinaryOp".as_ptr(),
            FeedbackSlotKind::CompareOp => c"CompareOp".as_ptr(),
            FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral => c"DefineKeyedOwnPropertyInLiteral".as_ptr(),
            FeedbackSlotKind::Literal => c"Literal".as_ptr(),
            FeedbackSlotKind::ForIn => c"ForIn".as_ptr(),
            FeedbackSlotKind::InstanceOf => c"InstanceOf".as_ptr(),
            FeedbackSlotKind::TypeOf => c"TypeOf".as_ptr(),
            FeedbackSlotKind::CloneObject => c"CloneObject".as_ptr(),
            FeedbackSlotKind::JumpLoop => c"JumpLoop".as_ptr(),
            FeedbackSlotKind::StringAddAndInternalize => c"StringAddAndInternalize".as_ptr(),
        }
    }
}

impl FeedbackVector {
    pub unsafe fn get_kind(this: *const Self, slot: FeedbackSlot) -> FeedbackSlotKind {
        FeedbackMetadata::get_kind(Self::metadata(this).arrow(), slot)
    }

    pub unsafe fn get_kind_with_tag(this: *const Self, slot: FeedbackSlot, tag: AcquireLoadTag) -> FeedbackSlotKind {
        FeedbackMetadata::get_kind(Self::metadata_with_tag(this, tag).arrow(), slot)
    }
}

impl ClosureFeedbackCellArray {
    pub unsafe fn make(
        isolate: *mut Isolate,
        shared: DirectHandle<SharedFunctionInfo>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let int_length = FeedbackMetadata::create_closure_slot_count(
            SharedFunctionInfo::feedback_metadata(shared.arrow().arrow().arrow()).arrow(),
        );
        if int_length == 0 {
            return DirectHandle::from_handle(FactoryBase::<Factory>::empty_closure_feedback_cell_array::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let length = int_length as u32;
        // Pre-allocate the cells s.t. we can initialize `result` without further
        // allocation.
        rt::scoped!(DirectHandleVector<FeedbackCell>, cells = DirectHandleVector::<FeedbackCell>::new(isolate));
        DirectHandleVector::<FeedbackCell>::reserve(&raw mut cells, length as usize);
        for i in 0..length {
            let cell = Factory::new_no_closures_cell(Isolate::factory(isolate));
            let parameter_count = FeedbackMetadata::get_create_closure_parameter_count(
                SharedFunctionInfo::feedback_metadata(shared.arrow().arrow().arrow()).arrow(),
                i as i32,
            );
            let initial_code = Builtins::code_handle(Isolate::builtins(isolate), builtin::CompileLazy);
            HeapObject::allocate_and_install_js_dispatch_handle::<FeedbackCell>(
                cell,
                offset_of!(FeedbackCell, dispatch_handle),
                isolate,
                parameter_count,
                DirectHandle::<Code>::from_handle(initial_code),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            DirectHandleVector::<FeedbackCell>::push_back(&raw mut cells, cell);
        }
        let mut no_gc = optional::<DisallowGarbageCollection>::new();
        let result = <TaggedArrayBase<Self, FeedbackCell>>::allocate::<{ Self::MAP_ROOT_INDEX as u16 }>(
            isolate,
            length,
            &raw mut no_gc,
            allocation,
            AllocationHint::new(),
        );
        for i in 0..length {
            <TaggedArrayBase<Self, FeedbackCell>>::set_value(
                result.arrow().arrow() as *mut TaggedArrayBase<Self, FeedbackCell>,
                i,
                (*DirectHandleVector::<FeedbackCell>::index_mut(&raw mut cells, i as usize)).deref(),
                DEFAULT_MODE,
            );
        }
        DirectHandle::from_handle(result)
    }
}

impl FeedbackVector {
    pub unsafe fn make(
        isolate: *mut Isolate,
        shared: DirectHandle<SharedFunctionInfo>,
        closure_feedback_cell_array: DirectHandle<ClosureFeedbackCellArray>,
        parent_feedback_cell: DirectHandle<FeedbackCell>,
        is_compiled_scope: *mut IsCompiledScope,
    ) -> Handle<Self> {
        let factory = Isolate::factory(isolate);
        let feedback_metadata = DirectHandle::<FeedbackMetadata>::with_object(
            SharedFunctionInfo::feedback_metadata(shared.arrow().arrow().arrow()),
            isolate,
        );
        let slot_count = FeedbackMetadata::slot_count(feedback_metadata.arrow().arrow().arrow());
        let vector = Factory::new_feedback_vector(factory, shared, closure_feedback_cell_array, parent_feedback_cell);
        // Ensure we can skip the write barrier
        let uninitialized_sentinel = Self::uninitialized_sentinel(isolate);
        let mut i: i32 = 0;
        while i < slot_count {
            let slot = FeedbackSlot::with_id(i);
            let kind = FeedbackMetadata::get_kind(feedback_metadata.arrow().arrow().arrow(), slot);
            let entry_size = FeedbackMetadata::get_slot_size(kind);
            let mut extra_value =
                TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged::<
                    Symbol,
                >(uninitialized_sentinel.deref());
            match kind {
                FeedbackSlotKind::LoadGlobalInsideTypeof
                | FeedbackSlotKind::LoadGlobalNotInsideTypeof
                | FeedbackSlotKind::StoreGlobalSloppy
                | FeedbackSlotKind::StoreGlobalStrict => {
                    Self::set(vector.arrow().arrow(), slot, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE), WriteBarrierMode::SKIP_WRITE_BARRIER);
                }
                FeedbackSlotKind::JumpLoop => {
                    Self::set(vector.arrow().arrow(), slot, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE), WriteBarrierMode::SKIP_WRITE_BARRIER);
                    TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::assign::<
                        TaggedSmi,
                        Smi,
                    >(&raw mut extra_value, Smi::zero());
                }
                FeedbackSlotKind::ForIn
                | FeedbackSlotKind::CompareOp
                | FeedbackSlotKind::BinaryOp
                | FeedbackSlotKind::TypeOf => {
                    Self::set(vector.arrow().arrow(), slot, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(Smi::zero()), WriteBarrierMode::SKIP_WRITE_BARRIER);
                }
                FeedbackSlotKind::Literal => {
                    Self::set(vector.arrow().arrow(), slot, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(Smi::zero()), WriteBarrierMode::SKIP_WRITE_BARRIER);
                }
                FeedbackSlotKind::Call => {
                    Self::set(vector.arrow().arrow(), slot, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged::<Symbol>(uninitialized_sentinel.deref()), WriteBarrierMode::SKIP_WRITE_BARRIER);
                    TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::assign::<
                        TaggedSmi,
                        Smi,
                    >(&raw mut extra_value, Smi::zero());
                }
                FeedbackSlotKind::CloneObject
                | FeedbackSlotKind::LoadProperty
                | FeedbackSlotKind::LoadKeyed
                | FeedbackSlotKind::HasKeyed
                | FeedbackSlotKind::SetNamedSloppy
                | FeedbackSlotKind::SetNamedStrict
                | FeedbackSlotKind::DefineNamedOwn
                | FeedbackSlotKind::DefineKeyedOwn
                | FeedbackSlotKind::SetKeyedSloppy
                | FeedbackSlotKind::SetKeyedStrict
                | FeedbackSlotKind::StoreInArrayLiteral
                | FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral
                | FeedbackSlotKind::InstanceOf => {
                    Self::set(vector.arrow().arrow(), slot, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged::<Symbol>(uninitialized_sentinel.deref()), WriteBarrierMode::SKIP_WRITE_BARRIER);
                }
                FeedbackSlotKind::StringAddAndInternalize => {
                    Self::set(vector.arrow().arrow(), slot, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(Smi::zero()), WriteBarrierMode::SKIP_WRITE_BARRIER);
                }
                FeedbackSlotKind::Invalid => {
                    unreachable!();
                }
            }
            for j in 1..entry_size {
                Self::set(
                    vector.arrow().arrow(),
                    slot.with_offset(j),
                    extra_value,
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            i = i.wrapping_add(entry_size);
        }
        if !Isolate::is_best_effort_code_coverage(isolate) {
            Self::add_to_vectors_for_profiling_tools(isolate, DirectHandle::<Self>::from_handle(vector));
        }
        FeedbackCell::set_value_release_store_tag(
            parent_feedback_cell.arrow().arrow().arrow(),
            <TaggedUnion<Union3<Undefined, Self, ClosureFeedbackCellArray>>>::from_tagged::<Self>(vector.deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        vector
    }

    pub unsafe fn new_for_testing(isolate: *mut Isolate, spec_: *const FeedbackVectorSpec) -> Handle<Self> {
        let metadata =
            DirectHandle::<FeedbackMetadata>::from_handle(FeedbackMetadata::make::<Isolate, Factory>(isolate, spec_));
        let shared = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
            Isolate::factory(isolate),
            MaybeDirectHandle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            builtin::Illegal,
            0,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        // Set the raw feedback metadata to circumvent checks that we are not
        // overwriting existing metadata.
        SharedFunctionInfo::set_raw_outer_scope_info_or_feedback_metadata(
            shared.arrow().arrow().arrow(),
            <TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::from_tagged::<FeedbackMetadata>(
                metadata.deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let closure_feedback_cell_array = ClosureFeedbackCellArray::make(isolate, shared, AllocationType::Young);
        let parent_cell = Factory::new_no_closures_cell(Isolate::factory(isolate));
        let mut is_compiled_scope =
            SharedFunctionInfo::is_compiled_scope_isolate(shared.arrow().arrow().arrow(), isolate);
        Self::make(isolate, shared, closure_feedback_cell_array, parent_cell, &raw mut is_compiled_scope)
    }

    pub unsafe fn new_with_one_binary_slot_for_testing(zone: *mut Zone, isolate: *mut Isolate) -> Handle<Self> {
        rt::local!(one_slot = FeedbackVectorSpec::construct(zone));
        FeedbackVectorSpec::add_binary_op_ic_slot(one_slot);
        Self::new_for_testing(isolate, one_slot)
    }

    pub unsafe fn new_with_one_compare_slot_for_testing(zone: *mut Zone, isolate: *mut Isolate) -> Handle<Self> {
        rt::local!(one_slot = FeedbackVectorSpec::construct(zone));
        FeedbackVectorSpec::add_compare_ic_slot(one_slot);
        Self::new_for_testing(isolate, one_slot)
    }

    pub unsafe fn add_to_vectors_for_profiling_tools(isolate: *mut Isolate, vector: DirectHandle<Self>) {
        if !SharedFunctionInfo::is_subject_to_debugging(
            Self::shared_function_info(vector.arrow().arrow().arrow()).arrow(),
        ) {
            return;
        }
        let mut list =
            DirectHandle::<ArrayList>::from_handle(cast::<Handle<Object>, Handle<ArrayList>, ArrayList, Object>(
                Factory::feedback_vectors_for_profiling_tools(Isolate::factory(isolate)),
            ));
        list = ArrayList::add_object(
            isolate,
            list,
            DirectHandle::<Object>::from_direct_handle_feedback_vector(vector),
            AllocationType::Young,
        );
        Isolate::set_feedback_vectors_for_profiling_tools(
            isolate,
            TaggedObject::from_tagged_impl(list.deref().base.base),
        );
    }

    pub unsafe fn set_tiering_in_progress(this: *mut Self, in_progress: bool) {
        Self::set_flags(this, Self::flags(this).with_tiering_in_progress(in_progress));
    }

    pub unsafe fn set_optimized_osr_code(
        this: *mut Self,
        isolate: *mut Isolate,
        slot: FeedbackSlot,
        code: Tagged<Code>,
    ) {
        // The synchronization mechanism to use here depends on the slot size:
        let mut current = Self::get_optimized_osr_code(this, isolate, Handle::<BytecodeArray>::new(), slot);
        if current.to_bool()
            && Code::kind((*optional::<Tagged<Code>>::value_mut(&raw mut current)).arrow()) as u8
                > Code::kind(code.arrow()) as u8
        {
            return;
        }
        let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::feedback_vector_access(isolate)));
        Self::set(
            this,
            slot,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                CodeWrapper,
            >(make_weak::<CodeWrapper>(Code::wrapper(code.arrow()))),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_maybe_has_optimized_osr_code(this, true, Code::kind(code.arrow()));
    }

    pub unsafe fn osr_tiering_in_progress(this: *mut Self) -> bool { Self::flags(this).osr_tiering_in_progress() }

    pub unsafe fn set_osr_tiering_in_progress(this: *mut Self, osr_in_progress: bool) {
        Self::set_flags(this, Self::flags(this).with_osr_tiering_in_progress(osr_in_progress));
    }

    pub unsafe fn clear_slots_with_behavior(this: *mut Self, isolate: *mut Isolate, behavior: ClearBehavior) -> bool {
        if !SharedFunctionInfo::has_feedback_metadata(Self::shared_function_info(this).arrow()) {
            return false;
        }
        let uninitialized_sentinel = TaggedUnion::<
            MaybeObject,
            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
        >::from_tagged::<Symbol>(Self::raw_uninitialized_sentinel(isolate));
        let mut feedback_updated = false;
        let no_gc = DisallowGarbageCollection::new();
        let mut iter = FeedbackMetadataIterator::new_tagged(Self::metadata(this), no_gc);
        while FeedbackMetadataIterator::has_next(&raw const iter) {
            let slot = FeedbackMetadataIterator::next(&raw mut iter);
            let obj = Self::get(this, slot);
            if obj.base.ne(uninitialized_sentinel.base) {
                rt::local!(nexus = FeedbackNexus::construct_tagged(isolate, <Tagged<Self>>::from_ptr(this), slot));
                feedback_updated |= FeedbackNexus::clear(nexus, behavior);
            }
        }
        feedback_updated
    }
}

impl NexusConfig {
    pub unsafe fn new_handle_maybe_object(
        this: *const Self,
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> MaybeObjectHandle {
        if matches!((*this).mode(), NexusConfigMode::MainThread) {
            return maybe_handles::handle(object, (*this).isolate);
        }
        maybe_handles::handle_local_heap(object, (*this).local_heap)
    }

    pub unsafe fn set_feedback_pair(
        this: *const Self,
        vector: Tagged<FeedbackVector>,
        start_slot: FeedbackSlot,
        feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
        feedback_extra: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode_extra: WriteBarrierMode,
    ) {
        check!((*this).can_write(), c"can_write()");
        check_gt_4!(
            *SafeHeapObjectSize::value_move(&mut FeedbackVector::length(vector.arrow())),
            start_slot.with_offset(1).to_int(),
            c"vector->length().value() > start_slot.WithOffset(1).ToInt()"
        );
        // This function (and locking the feedback_vector_access mutex) only makes
        // sense for slots longer than 1.
        let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::feedback_vector_access((*this).isolate())));
        FeedbackVector::set(vector.arrow(), start_slot, feedback, mode);
        FeedbackVector::set(vector.arrow(), start_slot.with_offset(1), feedback_extra, mode_extra);
    }

    /// Writes only the extra slot, leaving the main slot as it is. Like
    /// set_feedback_pair, this takes the feedback_vector_access mutex, which is what
    /// readers of the slot group rely on.
    pub unsafe fn set_feedback_extra(
        this: *const Self,
        vector: Tagged<FeedbackVector>,
        start_slot: FeedbackSlot,
        feedback_extra: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode_extra: WriteBarrierMode,
    ) {
        check!((*this).can_write(), c"can_write()");
        check_gt_4!(
            *SafeHeapObjectSize::value_move(&mut FeedbackVector::length(vector.arrow())),
            start_slot.with_offset(1).to_int(),
            c"vector->length().value() > start_slot.WithOffset(1).ToInt()"
        );
        // This function (and locking the feedback_vector_access mutex) only makes
        // sense for slots longer than 1.
        let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::feedback_vector_access((*this).isolate())));
        FeedbackVector::set(vector.arrow(), start_slot.with_offset(1), feedback_extra, mode_extra);
    }

    pub unsafe fn get_feedback_pair(
        this: *const Self,
        vector: Tagged<FeedbackVector>,
        slot: FeedbackSlot,
    ) -> PairMaybeObject {
        // This function (and locking the feedback_vector_access mutex) only makes
        // sense for slots longer than 1.
        rt::object!(
            guard = MutexGuardIf::construct(
                Isolate::feedback_vector_access((*this).isolate()),
                matches!((*this).mode(), NexusConfigMode::BackgroundThread)
            )
        );
        let feedback = FeedbackVector::get(vector.arrow(), slot);
        let feedback_extra = FeedbackVector::get(vector.arrow(), slot.with_offset(1));
        make_pair::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(feedback, feedback_extra)
    }
}

impl FeedbackNexus {
    /// For use on the main thread. A null {vector} is accepted as well.
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
    ) {
        (*this).vector_handle = vector;
        (*this).vector = <Tagged<FeedbackVector>>::new();
        (*this).slot = slot;
        (*this).feedback_cache =
            optional_2::<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>::new();
        (*this).config = NexusConfig::from_main_thread(isolate);
        (*this).kind = if vector.base.is_null() {
            FeedbackSlotKind::Invalid
        } else {
            FeedbackVector::get_kind(vector.arrow().arrow(), slot)
        };
    }

    pub unsafe fn construct_tagged(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Tagged<FeedbackVector>,
        slot: FeedbackSlot,
    ) {
        (*this).vector_handle = Handle::<FeedbackVector>::new();
        (*this).vector = vector;
        (*this).slot = slot;
        (*this).feedback_cache =
            optional_2::<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>::new();
        (*this).config = NexusConfig::from_main_thread(isolate);
        (*this).kind = if vector.base.is_null() {
            FeedbackSlotKind::Invalid
        } else {
            FeedbackVector::get_kind(vector.arrow(), slot)
        };
    }

    /// For use on the main or background thread as configured by {config}.
    /// {vector} must be valid.
    pub unsafe fn construct_with_vector(
        this: *mut Self,
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        config: *const NexusConfig,
    ) {
        (*this).vector_handle = vector;
        (*this).vector = <Tagged<FeedbackVector>>::new();
        (*this).slot = slot;
        (*this).kind = FeedbackVector::get_kind_with_tag(vector.arrow().arrow(), slot, ACQUIRE_LOAD);
        (*this).feedback_cache =
            optional_2::<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>::new();
        (*this).config = *config;
    }

    /// Create an array. The caller must install it in a feedback vector slot.
    pub unsafe fn create_array_of_size(this: *mut Self, length: u32) -> DirectHandle<WeakFixedArray> {
        let array = DirectHandle::<WeakFixedArray>::from_handle(FactoryBase::<Factory>::new_weak_fixed_array(
            Isolate::factory((*Self::config(this)).isolate()) as *mut FactoryBase<Factory>,
            length,
            AllocationType::Young,
        ));
        array
    }

    pub unsafe fn configure_uninitialized(this: *mut Self) {
        match Self::kind(this) {
            FeedbackSlotKind::StoreGlobalSloppy
            | FeedbackSlotKind::StoreGlobalStrict
            | FeedbackSlotKind::LoadGlobalNotInsideTypeof
            | FeedbackSlotKind::LoadGlobalInsideTypeof => {
                Self::set_feedback_with_feedback_extra_maybe_object::<TaggedClearedWeakValue, ClearedWeakValue>(
                    this,
                    CLEARED_WEAK_VALUE,
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                    Self::uninitialized_sentinel(this),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            FeedbackSlotKind::CloneObject | FeedbackSlotKind::Call => {
                Self::set_feedback_with_feedback_extra_maybe_object_2::<TaggedSmi, Smi>(
                    this,
                    Self::uninitialized_sentinel(this),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                    Smi::zero(),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            FeedbackSlotKind::InstanceOf => {
                Self::set_feedback_maybe_object(
                    this,
                    Self::uninitialized_sentinel(this),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            FeedbackSlotKind::SetNamedSloppy
            | FeedbackSlotKind::SetNamedStrict
            | FeedbackSlotKind::SetKeyedSloppy
            | FeedbackSlotKind::SetKeyedStrict
            | FeedbackSlotKind::StoreInArrayLiteral
            | FeedbackSlotKind::DefineNamedOwn
            | FeedbackSlotKind::DefineKeyedOwn
            | FeedbackSlotKind::LoadProperty
            | FeedbackSlotKind::LoadKeyed
            | FeedbackSlotKind::HasKeyed
            | FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral => {
                Self::set_feedback_with_feedback_extra_maybe_object_maybe_object(
                    this,
                    Self::uninitialized_sentinel(this),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                    Self::uninitialized_sentinel(this),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            FeedbackSlotKind::JumpLoop => {
                Self::set_feedback_with_feedback_extra::<TaggedClearedWeakValue, TaggedSmi, ClearedWeakValue, Smi>(
                    this,
                    CLEARED_WEAK_VALUE,
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                    Smi::zero(),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    /// Clear() returns true if the state of the underlying vector was changed.
    pub unsafe fn clear(this: *mut Self, behavior: ClearBehavior) -> bool {
        let mut feedback_updated = false;
        match Self::kind(this) {
            FeedbackSlotKind::CompareOp
            | FeedbackSlotKind::ForIn
            | FeedbackSlotKind::BinaryOp
            | FeedbackSlotKind::TypeOf => {
                if matches!(behavior, ClearBehavior::Default) {
                    // We don't clear these, either.
                } else if !Self::is_cleared(this) {
                    Self::set_feedback_smi(this, Smi::zero(), WriteBarrierMode::SKIP_WRITE_BARRIER);
                    feedback_updated = true;
                }
            }
            FeedbackSlotKind::Literal => {
                if !Self::is_cleared(this) {
                    Self::set_feedback_smi(this, Smi::zero(), WriteBarrierMode::SKIP_WRITE_BARRIER);
                    feedback_updated = true;
                }
            }
            FeedbackSlotKind::SetNamedSloppy
            | FeedbackSlotKind::SetNamedStrict
            | FeedbackSlotKind::SetKeyedSloppy
            | FeedbackSlotKind::SetKeyedStrict
            | FeedbackSlotKind::StoreInArrayLiteral
            | FeedbackSlotKind::DefineNamedOwn
            | FeedbackSlotKind::DefineKeyedOwn
            | FeedbackSlotKind::LoadProperty
            | FeedbackSlotKind::LoadKeyed
            | FeedbackSlotKind::HasKeyed
            | FeedbackSlotKind::StoreGlobalSloppy
            | FeedbackSlotKind::StoreGlobalStrict
            | FeedbackSlotKind::LoadGlobalNotInsideTypeof
            | FeedbackSlotKind::LoadGlobalInsideTypeof
            | FeedbackSlotKind::Call
            | FeedbackSlotKind::InstanceOf
            | FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral
            | FeedbackSlotKind::CloneObject
            | FeedbackSlotKind::JumpLoop => {
                if !Self::is_cleared(this) {
                    Self::configure_uninitialized(this);
                    feedback_updated = true;
                }
            }
            FeedbackSlotKind::StringAddAndInternalize => {
                if matches!(behavior, ClearBehavior::Default) {
                    // We don't clear these, either.
                } else if !Self::is_cleared(this) {
                    Self::set_feedback_with_feedback_extra_maybe_object::<TaggedSmi, Smi>(
                        this,
                        Smi::zero(),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                        Self::uninitialized_sentinel(this),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                    feedback_updated = true;
                }
            }
            FeedbackSlotKind::Invalid => {
                unreachable!();
            }
        }
        feedback_updated
    }

    /// configure_megamorphic() returns true if the state of the underlying vector
    /// was changed. Extra feedback is cleared if the 0 parameter version is used.
    pub unsafe fn configure_megamorphic(this: *mut Self) -> bool {
        let sentinel = Self::megamorphic_sentinel(this);
        if Self::get_feedback(this).base.ne(sentinel.base) {
            Self::set_feedback_with_feedback_extra_maybe_object_2::<TaggedClearedWeakValue, ClearedWeakValue>(
                this,
                sentinel,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
                CLEARED_WEAK_VALUE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return true;
        }
        false
    }

    pub unsafe fn configure_homomorphic(
        this: *mut Self,
        maps: DirectHandle<WeakHomomorphicFixedArray>,
        handler: *const MaybeObjectDirectHandle,
    ) {
        Self::set_feedback_with_feedback_extra_maybe_object::<
            Tagged<WeakHomomorphicFixedArray>,
            WeakHomomorphicFixedArray,
        >(
            this,
            maps.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            (*handler).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn configure_mega_dom(this: *mut Self, handler: *const MaybeObjectDirectHandle) {
        let sentinel = Self::mega_dom_sentinel(this);
        Self::set_feedback_with_feedback_extra_maybe_object_maybe_object(
            this,
            sentinel,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            (*handler).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn configure_megamorphic_with_property_type(this: *mut Self, property_type: IcCheckType) -> bool {
        let sentinel = Self::megamorphic_sentinel(this);
        let maybe_extra =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Smi::from_int(property_type as i32),
            );
        let feedback = Self::get_feedback_pair(this);
        let update_required = feedback.first.base.ne(sentinel.base) || feedback.second.base.ne(maybe_extra.base);
        if update_required {
            Self::set_feedback_with_feedback_extra_maybe_object_maybe_object(
                this,
                sentinel,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
                maybe_extra,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        update_required
    }

    /// For map-based ICs (load, keyed-load, store, keyed-store).
    pub unsafe fn get_first_map(this: *const Self) -> Tagged<Map> {
        rt::local!(it = FeedbackIterator::construct(this));
        if !FeedbackIterator::done(it) {
            return FeedbackIterator::map(it);
        }
        <Tagged<Map>>::new()
    }

    pub unsafe fn ic_state(this: *const Self) -> InlineCacheState {
        let PairMaybeObject { first: feedback, second: extra } = Self::get_feedback_pair(this);
        match Self::kind(this) {
            FeedbackSlotKind::Literal => {
                if is_smi(feedback.base) {
                    return InlineCacheState::UNINITIALIZED;
                }
                InlineCacheState::MONOMORPHIC
            }
            FeedbackSlotKind::StoreGlobalSloppy
            | FeedbackSlotKind::StoreGlobalStrict
            | FeedbackSlotKind::LoadGlobalNotInsideTypeof
            | FeedbackSlotKind::LoadGlobalInsideTypeof
            | FeedbackSlotKind::JumpLoop => {
                if is_smi(feedback.base) {
                    return InlineCacheState::MONOMORPHIC;
                }
                if !feedback.base.is_cleared_weak() || extra.base.ne(Self::uninitialized_sentinel(this).base) {
                    return InlineCacheState::MONOMORPHIC;
                }
                InlineCacheState::UNINITIALIZED
            }
            FeedbackSlotKind::SetNamedSloppy
            | FeedbackSlotKind::SetNamedStrict
            | FeedbackSlotKind::SetKeyedSloppy
            | FeedbackSlotKind::SetKeyedStrict
            | FeedbackSlotKind::StoreInArrayLiteral
            | FeedbackSlotKind::DefineNamedOwn
            | FeedbackSlotKind::DefineKeyedOwn
            | FeedbackSlotKind::LoadProperty
            | FeedbackSlotKind::LoadKeyed
            | FeedbackSlotKind::HasKeyed => {
                if feedback.base.eq(Self::uninitialized_sentinel(this).base) {
                    return InlineCacheState::UNINITIALIZED;
                }
                if feedback.base.eq(Self::megamorphic_sentinel(this).base) {
                    return InlineCacheState::MEGAMORPHIC;
                }
                if feedback.base.eq(Self::mega_dom_sentinel(this).base) {
                    return InlineCacheState::MEGADOM;
                }
                if feedback.base.is_weak_or_cleared_weak() {
                    // Don't check if the map is cleared.
                    return InlineCacheState::MONOMORPHIC;
                }
                let mut heap_object = TaggedHeapObject::new();
                if feedback.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) {
                    if is_weak_fixed_array_heap_object(heap_object) {
                        // Determine state purely by our structure, don't check if the maps
                        // are cleared.
                        return InlineCacheState::POLYMORPHIC;
                    }
                    if is_weak_homomorphic_fixed_array_heap_object(heap_object) {
                        return InlineCacheState::HOMOMORPHIC;
                    }
                    if is_name_heap_object(heap_object) {
                        let extra_object = TaggedObject::from_tagged_impl(extra.base.get_heap_object_assume_strong().base);
                        let extra_array = cast::<TaggedObject, Tagged<WeakFixedArray>, WeakFixedArray, Object>(extra_object);
                        return if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(extra_array.arrow() as *const FixedArrayBase)) > 2 { InlineCacheState::POLYMORPHIC } else { InlineCacheState::MONOMORPHIC };
                    }
                }
                // TODO(1393773): Remove once the issue is solved.
                let vector_ptr = Self::vector(this).base.base.ptr();
                // Include part of the feedback vector containing the slot.
                Isolate::push_params_and_die(
                    (*this).config.isolate(),
                    c"unexpected feedback vector IC state".as_ptr(),
                    feedback.base.ptr() as *mut rt::c_void,
                    extra.base.ptr() as *mut rt::c_void,
                    vector_ptr as *mut rt::c_void,
                    (*this).slot.to_int() as usize as *mut rt::c_void,
                    Self::kind(this) as usize as *mut rt::c_void,
                    vector_ptr.wrapping_add(FeedbackVector::offset_of_element_at((*this).slot.to_int()) as usize)
                        as *mut rt::c_void,
                )
            }
            FeedbackSlotKind::Call => {
                let mut heap_object = TaggedHeapObject::new();
                if feedback.base.eq(Self::megamorphic_sentinel(this).base) {
                    return InlineCacheState::GENERIC;
                } else if feedback.base.is_weak_or_cleared_weak() {
                    if feedback.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                        if is_feedback_cell_heap_object(heap_object) {
                            return InlineCacheState::POLYMORPHIC;
                        }
                        check!(
                            is_js_function_heap_object(heap_object) || is_js_bound_function_heap_object(heap_object),
                            c"IsJSFunction(heap_object) || IsJSBoundFunction(heap_object)"
                        );
                    }
                    return InlineCacheState::MONOMORPHIC;
                } else if feedback.base.get_heap_object_if_strong::<{
                    TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK
                }>(&raw mut heap_object)
                    && is_allocation_site_heap_object(heap_object)
                {
                    return InlineCacheState::MONOMORPHIC;
                }
                let _cmp = cmp_eq_impl_maybe_object(feedback, Self::uninitialized_sentinel(this));
                rt::check!(_cmp, v8_fatal, c"feedback == UninitializedSentinel()");
                InlineCacheState::UNINITIALIZED
            }
            FeedbackSlotKind::BinaryOp | FeedbackSlotKind::StringAddAndInternalize => {
                let hint = Self::get_binary_operation_feedback(this);
                if matches!(hint, BinaryOperationHint::None) {
                    return InlineCacheState::UNINITIALIZED;
                } else if matches!(hint, BinaryOperationHint::Any) {
                    return InlineCacheState::GENERIC;
                }
                InlineCacheState::MONOMORPHIC
            }
            FeedbackSlotKind::CompareOp => {
                let hint = Self::get_compare_operation_feedback(this);
                if matches!(hint, CompareOperationHint::None) {
                    return InlineCacheState::UNINITIALIZED;
                } else if matches!(hint, CompareOperationHint::Any) {
                    return InlineCacheState::GENERIC;
                }
                InlineCacheState::MONOMORPHIC
            }
            FeedbackSlotKind::ForIn => {
                let hint = Self::get_for_in_feedback(this);
                if matches!(hint, ForInHint::None) {
                    return InlineCacheState::UNINITIALIZED;
                } else if matches!(hint, ForInHint::Any) {
                    return InlineCacheState::GENERIC;
                }
                InlineCacheState::MONOMORPHIC
            }
            FeedbackSlotKind::TypeOf => {
                if feedback.base.eq_strong(Smi::zero().base) {
                    InlineCacheState::UNINITIALIZED
                } else if feedback.base.eq_strong(Smi::from_int(TypeOfFeedback::ANY as i32).base) {
                    InlineCacheState::MEGAMORPHIC
                } else if count_population_u32(feedback.base.to_smi().value() as u32) == 1 {
                    InlineCacheState::MONOMORPHIC
                } else {
                    InlineCacheState::POLYMORPHIC
                }
            }
            FeedbackSlotKind::InstanceOf => {
                if feedback.base.eq(Self::uninitialized_sentinel(this).base) {
                    return InlineCacheState::UNINITIALIZED;
                } else if feedback.base.eq(Self::megamorphic_sentinel(this).base) {
                    return InlineCacheState::MEGAMORPHIC;
                }
                InlineCacheState::MONOMORPHIC
            }
            FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral => {
                if feedback.base.eq(Self::uninitialized_sentinel(this).base) {
                    return InlineCacheState::UNINITIALIZED;
                } else if feedback.base.is_weak_or_cleared_weak() {
                    // Don't check if the map is cleared.
                    return InlineCacheState::MONOMORPHIC;
                }
                InlineCacheState::MEGAMORPHIC
            }
            FeedbackSlotKind::CloneObject => {
                if feedback.base.eq(Self::uninitialized_sentinel(this).base) {
                    return InlineCacheState::UNINITIALIZED;
                }
                if feedback.base.eq(Self::megamorphic_sentinel(this).base) {
                    return InlineCacheState::MEGAMORPHIC;
                }
                if feedback.base.is_weak_or_cleared_weak() {
                    return InlineCacheState::MONOMORPHIC;
                }
                InlineCacheState::POLYMORPHIC
            }
            FeedbackSlotKind::Invalid => unreachable!(),
        }
    }

    pub unsafe fn ic_handler_with_feedback_extra(
        feedback_extra: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        kind: FeedbackSlotKind,
    ) -> Builtin {
        if !matches!(kind, FeedbackSlotKind::LoadProperty) {
            return builtin::Illegal;
        }
        if is_smi(feedback_extra.base) {
            let handler = feedback_extra.base.to_smi().value();
            let handler_kind = <BitField<LoadHandlerKind, 0, 4>>::decode(handler as u32);
            // load_field.
            if matches!(handler_kind, LoadHandlerKind::Field) {
                let storage_offset = BitField::<u32, 6, 11, u32>::decode::<
                    { BitField::<u32, 6, 11, u32>::MASK_U32 },
                    { BIT_FIELD_SHIFT_6 },
                >(handler as u32) as i32;
                let is_inobject =
                    <BitField<bool, 17, 1>>::decode::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>(handler as u32);
                let is_double =
                    <BitField<bool, 18, 1>>::decode::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>(handler as u32);
                return Self::get_load_ic_handler_for_storage_offset(storage_offset, is_inobject, is_double);
            }
        } else {
            let mut heap_object = TaggedHeapObject::new();
            // load_constant_from_prototype.
            if feedback_extra.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) {
                if is_data_handler_heap_object(heap_object) {
                    let handler = cast::<TaggedHeapObject, Tagged<DataHandler>, DataHandler, HeapObject>(heap_object);
                    let smi_handler = DataHandler::smi_handler(handler.arrow());
                    if is_smi_object(smi_handler.base) {
                        let value = smi_handler.base.base.to_smi().value();
                        if value as u32 == <BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::ConstantFromPrototype) {
                            return builtin::LoadICConstantFromPrototypeBaseline;
                        }
                    }
                } else if is_code_heap_object(heap_object) {
                    let handler = unchecked_cast_heap_object::<Tagged<Code>>(heap_object);
                    if Code::builtin_id(handler.arrow()) == builtin::LoadIC_StringLength {
                        return builtin::LoadICStringLengthBaseline;
                    }
                }
            }
        }
        // ICs that are not specialized for a specific handler are considered generic.
        builtin::LoadICGenericBaseline
    }

    pub unsafe fn ic_handler(this: *const Self) -> Builtin {
        Self::ic_handler_with_feedback_extra(Self::get_feedback_extra(this), Self::kind(this))
    }

    /// For Global Load and Store ICs.
    pub unsafe fn configure_property_cell_mode(this: *mut Self, cell: DirectHandle<PropertyCell>) {
        Self::set_feedback_with_feedback_extra_maybe_object::<TaggedWeak<Weak<PropertyCell>>, Weak<PropertyCell>>(
            this,
            make_weak::<PropertyCell>(cell.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            Self::uninitialized_sentinel(this),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    /// Returns false if given combination of indices is not allowed.
    pub unsafe fn configure_lexical_var_mode(
        this: *mut Self,
        script_context_index: u32,
        context_slot_index: i32,
        immutable: bool,
    ) -> bool {
        if !BitField::<u32, 0, 12, u32>::is_valid::<{ BitField::<u32, 0, 12, u32>::MAX }>(script_context_index)
            || !BitField::<u32, 12, 18, u32>::is_valid::<{ BitField::<u32, 12, 18, u32>::MAX }>(
                context_slot_index as u32,
            )
            || !<BitField<bool, 30, 1>>::is_valid(immutable)
        {
            return false;
        }
        let config =
            (BitField::<u32, 0, 12, u32>::encode::<{ BitField::<u32, 0, 12, u32>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                script_context_index,
            ) | BitField::<u32, 12, 18, u32>::encode::<{ BitField::<u32, 12, 18, u32>::MAX }, { BIT_FIELD_SHIFT_12 }>(
                context_slot_index as u32,
            ) | <BitField<bool, 30, 1>>::encode::<{ BIT_FIELD_SHIFT_30 }>(immutable)) as i32;
        Self::set_feedback_with_feedback_extra_maybe_object::<TaggedSmi, Smi>(
            this,
            Smi::from31_bit_pattern(config),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            Self::uninitialized_sentinel(this),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        true
    }

    pub unsafe fn configure_handler_mode(this: *mut Self, handler: *const MaybeObjectDirectHandle) {
        Self::set_feedback_with_feedback_extra_maybe_object::<TaggedClearedWeakValue, ClearedWeakValue>(
            this,
            CLEARED_WEAK_VALUE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            (*handler).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn configure_clone_object(
        this: *mut Self,
        source_map: DirectHandle<Map>,
        handler_handle: *const MaybeObjectHandle,
    ) {
        // TODO(olivf): Introduce a CloneHandler to deal with all the logic of this
        // state machine which is now spread between runtime_clone_object_ic_miss and
        // this method.
        let handler_handle = *handler_handle;
        let get_handler =
            move || -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
                if is_smi(handler_handle.deref().base) {
                    return handler_handle.deref();
                }
                TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object_reference(cast::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, MaybeObject>(handler_handle.deref())))
            };
        let isolate = (*Self::config(this)).isolate();
        let mut feedback = DirectHandle::<HeapObject>::new();
        let maybe_feedback = Self::get_feedback(this);
        if maybe_feedback.base.is_strong_or_weak_weak() {
            feedback = direct_handle_tagged::<TaggedHeapObject, HeapObject>(
                maybe_feedback.base.get_heap_object_weak(),
                isolate,
            );
        }
        match Self::ic_state(this) {
            InlineCacheState::UNINITIALIZED => {
                // Cache the first map seen which meets the fast case requirements.
                Self::set_feedback_with_feedback_extra_maybe_object::<TaggedWeak<Weak<Map>>, Weak<Map>>(
                    this,
                    make_weak::<Map>(source_map.deref()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    get_handler(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            InlineCacheState::MONOMORPHIC => {
                if feedback.is_null()
                    || feedback.is_identical_to_direct_handle::<Map>(source_map)
                    || Map::is_deprecated(
                        cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(feedback.deref_heap_object()).arrow(),
                    )
                {
                    Self::set_feedback_with_feedback_extra_maybe_object::<TaggedWeak<Weak<Map>>, Weak<Map>>(
                        this,
                        make_weak::<Map>(source_map.deref()),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        get_handler(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // Transition to POLYMORPHIC.
                    let mut array = Self::create_array_of_size(this, 2 * Self::CLONE_OBJECT_POLYMORPHIC_ENTRY_SIZE);
                    let raw_array = array.deref();
                    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(raw_array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, 0, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object(feedback.deref_heap_object())), DEFAULT_MODE);
                    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                        raw_array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        1,
                        Self::get_feedback_extra(this),
                        DEFAULT_MODE,
                    );
                    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(raw_array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, 2, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(source_map.deref())), DEFAULT_MODE);
                    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                        raw_array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        3,
                        get_handler(),
                        DEFAULT_MODE,
                    );
                    Self::set_feedback_with_feedback_extra::<
                        Tagged<WeakFixedArray>,
                        TaggedClearedWeakValue,
                        WeakFixedArray,
                        ClearedWeakValue,
                    >(
                        this,
                        raw_array,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        CLEARED_WEAK_VALUE,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
            InlineCacheState::POLYMORPHIC => 'switch: {
                let max_elements = (V8_FLAGS.max_valid_polymorphic_map_count.to_i32() as u32)
                    .wrapping_mul(Self::CLONE_OBJECT_POLYMORPHIC_ENTRY_SIZE);
                let mut array =
                    cast::<DirectHandle<HeapObject>, DirectHandle<WeakFixedArray>, WeakFixedArray, HeapObject>(
                        feedback,
                    );
                let array_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    array.arrow().arrow().arrow() as *const FixedArrayBase,
                ));
                let mut i: u32 = 0;
                while i < array_len {
                    let feedback_map = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                        array.arrow().arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        i,
                    );
                    if feedback_map.base.is_cleared_weak() {
                        break;
                    }
                    let cached_map = DirectHandle::<Map>::with_object(
                        cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(
                            feedback_map.base.get_heap_object_weak(),
                        ),
                        isolate,
                    );
                    if cached_map.is_identical_to_direct_handle::<Map>(source_map)
                        || Map::is_deprecated(cached_map.arrow().arrow().arrow())
                    {
                        break;
                    }
                    i = i.wrapping_add(Self::CLONE_OBJECT_POLYMORPHIC_ENTRY_SIZE);
                }
                if i >= array_len {
                    if i == max_elements {
                        // Transition to MEGAMORPHIC.
                        let sentinel = Self::megamorphic_sentinel(this);
                        Self::set_feedback_with_feedback_extra_maybe_object_2::<TaggedClearedWeakValue, ClearedWeakValue>(
                            this,
                            sentinel,
                            WriteBarrierMode::SKIP_WRITE_BARRIER,
                            CLEARED_WEAK_VALUE,
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                        break 'switch;
                    }
                    // Grow polymorphic feedback array.
                    let new_array = Self::create_array_of_size(
                        this,
                        array_len.wrapping_add(Self::CLONE_OBJECT_POLYMORPHIC_ENTRY_SIZE),
                    );
                    for j in 0..array_len {
                        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                            new_array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                            j,
                            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                                array.arrow().arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                                j,
                            ),
                            DEFAULT_MODE,
                        );
                    }
                    Self::set_feedback_with_feedback_extra::<
                        Tagged<WeakFixedArray>,
                        TaggedClearedWeakValue,
                        WeakFixedArray,
                        ClearedWeakValue,
                    >(
                        this,
                        new_array.deref(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        CLEARED_WEAK_VALUE,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    array = new_array;
                }
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, i, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(source_map.deref())), DEFAULT_MODE);
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                    array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    i.wrapping_add(1),
                    get_handler(),
                    DEFAULT_MODE,
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    /// For StringAddAndInternalize ICs.
    pub unsafe fn configure_string_add_internalize_cache(this: *mut Self, cache: Tagged<SimpleNameDictionary>) {
        // The cache is stored in the extra slot; the binary operation hint in the
        // main slot is left as it is.
        Self::set_feedback_extra::<Tagged<SimpleNameDictionary>, SimpleNameDictionary>(
            this,
            cache,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// For Call ICs.
    pub unsafe fn get_call_count(this: *mut Self) -> i32 {
        let call_count = cast::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            TaggedObject,
            Object,
            MaybeObject,
        >(Self::get_feedback_extra(this));
        check!(is_smi_object(call_count), c"IsSmi(call_count)");
        let value = Smi::to_int(call_count) as u32;
        BitField::<u32, 3, 29, u32>::decode::<{ BIT_FIELD_MASK_3 }, { BIT_FIELD_SHIFT_3 }>(value) as i32
    }

    pub unsafe fn set_speculation_mode(this: *mut Self, mode: SpeculationMode) {
        let call_count = cast::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            TaggedObject,
            Object,
            MaybeObject,
        >(Self::get_feedback_extra(this));
        check!(is_smi_object(call_count), c"IsSmi(call_count)");
        let mut count = Smi::to_int(call_count) as u32;
        count = <BitField<SpeculationMode, 0, 2>>::update::<
            { <BitField<SpeculationMode, 0, 2>>::MASK_SPECULATION_MODE },
            { BIT_FIELD_SHIFT_0 },
            0,
        >(count, mode);
        Self::set_feedback_extra::<TaggedSmi, Smi>(
            this,
            Smi::from_int(count as i32),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    pub unsafe fn next_speculation_mode(this: *mut Self, mode: SpeculationMode) {
        let cur = Self::get_speculation_mode(this);
        if matches!(cur, SpeculationMode::AllowSpeculation) {
            Self::set_speculation_mode(this, mode);
        } else {
            Self::set_speculation_mode(this, SpeculationMode::DisallowSpeculation);
        }
    }

    pub unsafe fn get_speculation_mode(this: *mut Self) -> SpeculationMode {
        let call_count = cast::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            TaggedObject,
            Object,
            MaybeObject,
        >(Self::get_feedback_extra(this));
        check!(is_smi_object(call_count), c"IsSmi(call_count)");
        let value = Smi::to_int(call_count) as u32;
        <BitField<SpeculationMode, 0, 2>>::decode::<
            { <BitField<SpeculationMode, 0, 2>>::MASK_SPECULATION_MODE },
            { BIT_FIELD_SHIFT_0 },
        >(value)
    }

    /// For JumpLoop.
    pub unsafe fn get_optimized_osr_code(this: *const Self, isolate: IsolateForSandbox) -> optional<Tagged<Code>> {
        let maybe_code = Self::get_feedback(this);
        let mut heap_object = TaggedHeapObject::new();
        if maybe_code.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
            let code_wrapper = cast::<TaggedHeapObject, Tagged<CodeWrapper>, CodeWrapper, HeapObject>(heap_object);
            let code = CodeWrapper::code_with_tag(code_wrapper.arrow(), isolate, ACQUIRE_LOAD);
            if !Code::marked_for_deoptimization(code.arrow()) {
                return optional::from_v(code);
            }
        }
        optional::new()
    }

    pub unsafe fn get_call_feedback_content(this: *mut Self) -> CallFeedbackContent {
        let call_count = cast::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            TaggedObject,
            Object,
            MaybeObject,
        >(Self::get_feedback_extra(this));
        check!(is_smi_object(call_count), c"IsSmi(call_count)");
        let value = Smi::to_int(call_count) as u32;
        <BitField<CallFeedbackContent, 2, 1>>::decode(value)
    }

    /// Compute the call frequency based on the call count and the invocation
    /// count (taken from the type feedback vector).
    pub unsafe fn compute_call_frequency(this: *mut Self) -> f32 {
        let invocation_count =
            FeedbackVector::invocation_count_with_relaxed_load_tag(Self::vector(this).arrow(), RELAXED_LOAD) as f64;
        let call_count = Self::get_call_count(this) as f64;
        if invocation_count == 0.0 {
            // Prevent division by 0.
            return 0.0;
        }
        (call_count / invocation_count) as f32
    }

    pub unsafe fn configure_monomorphic(
        this: *mut Self,
        name: DirectHandle<Name>,
        receiver_map: DirectHandle<Map>,
        handler: *const MaybeObjectDirectHandle,
    ) {
        if matches!(Self::kind(this), FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral) {
            Self::set_feedback_with_feedback_extra::<TaggedWeak<Weak<Map>>, Tagged<Name>, Weak<Map>, Name>(
                this,
                make_weak::<Map>(receiver_map.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                name.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if name.is_null() {
            Self::set_feedback_with_feedback_extra_maybe_object::<TaggedWeak<Weak<Map>>, Weak<Map>>(
                this,
                make_weak::<Map>(receiver_map.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                (*handler).deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            let array = Self::create_array_of_size(this, 2);
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, 0, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(receiver_map.deref())), DEFAULT_MODE);
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                1,
                (*handler).deref(),
                DEFAULT_MODE,
            );
            Self::set_feedback_with_feedback_extra::<Tagged<Name>, Tagged<WeakFixedArray>, Name, WeakFixedArray>(
                this,
                name.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                array.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn configure_polymorphic(
        this: *mut Self,
        name: DirectHandle<Name>,
        maps_and_handlers: *const MapsAndHandlers,
    ) {
        let receiver_count = MapsAndHandlers::size(maps_and_handlers) as u32;
        let array = Self::create_array_of_size(this, receiver_count.wrapping_mul(2));
        let mut insert_at_idx: u32 = 0;
        for current in 0..receiver_count {
            let pair { first: map, second: handler } = MapsAndHandlers::index(maps_and_handlers, current as usize);
            if Map::is_deprecated(map.arrow().arrow().arrow()) {
                continue;
            }
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, insert_at_idx, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(map.deref())), DEFAULT_MODE);
            insert_at_idx = insert_at_idx.wrapping_add(1);
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                insert_at_idx,
                handler.deref(),
                DEFAULT_MODE,
            );
            insert_at_idx = insert_at_idx.wrapping_add(1);
        }
        for current in 0..receiver_count {
            let pair { first: map, second: handler } = MapsAndHandlers::index(maps_and_handlers, current as usize);
            if !Map::is_deprecated(map.arrow().arrow().arrow()) {
                continue;
            }
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, insert_at_idx, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(map.deref())), DEFAULT_MODE);
            insert_at_idx = insert_at_idx.wrapping_add(1);
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                insert_at_idx,
                handler.deref(),
                DEFAULT_MODE,
            );
            insert_at_idx = insert_at_idx.wrapping_add(1);
        }
        if name.is_null() {
            Self::set_feedback_with_feedback_extra_maybe_object::<Tagged<WeakFixedArray>, WeakFixedArray>(
                this,
                array.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                Self::uninitialized_sentinel(this),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            Self::set_feedback_with_feedback_extra::<Tagged<Name>, Tagged<WeakFixedArray>, Name, WeakFixedArray>(
                this,
                name.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                array.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn extract_maps(this: *const Self, maps: *mut MapHandles) -> i32 {
        let mut found: i32 = 0;
        {
            rt::local!(it = FeedbackIterator::construct(this));
            while !FeedbackIterator::done(it) {
                MapHandles::push_back(
                    maps,
                    DirectHandle::<Map>::from_handle(
                        (*Self::config(this)).new_handle::<Map>(FeedbackIterator::map(it)),
                    ),
                );
                found = found.wrapping_add(1);
                FeedbackIterator::advance(it);
            }
        }
        found
    }

    pub unsafe fn extract_mega_dom_handler(this: *mut Self) -> MaybeObjectHandle {
        let pair = Self::get_feedback_pair(this);
        let maybe_handler = pair.second;
        if !maybe_handler.base.is_cleared_weak() {
            let handler = NexusConfig::new_handle_maybe_object(Self::config(this), maybe_handler);
            return handler;
        }
        MaybeObjectHandle::new()
    }

    pub unsafe fn extract_homomorphic_handler(this: *mut Self) -> MaybeObjectDirectHandle {
        let pair = Self::get_feedback_pair(this);
        let maybe_handler = pair.second;
        if !maybe_handler.base.is_cleared_weak() {
            let handler = MaybeObjectDirectHandle::from_maybe_object_handle(NexusConfig::new_handle_maybe_object(
                Self::config(this),
                maybe_handler,
            ));
            return handler;
        }
        MaybeObjectDirectHandle::new()
    }

    pub unsafe fn extract_maps_and_handlers(
        this: *const Self,
        maps_and_handlers: *mut MapsAndHandlers,
        map_handler: *mut function_3<*mut Handle<Map>, MaybeHandle<Map>>,
    ) -> i32 {
        let mut found: i32 = 0;
        {
            rt::local!(it = FeedbackIterator::construct(this));
            while !FeedbackIterator::done(it) {
                'next: {
                    let mut map = (*Self::config(this)).new_handle::<Map>(FeedbackIterator::map(it));
                    let maybe_handler = FeedbackIterator::handler(it);
                    if !maybe_handler.base.is_cleared_weak() {
                        let handler = NexusConfig::new_handle_maybe_object(Self::config(this), maybe_handler);
                        if function_3::<*mut Handle<Map>, MaybeHandle<Map>>::to_bool(map_handler)
                            && !function_3::<*mut Handle<Map>, MaybeHandle<Map>>::call_2(map_handler, map)
                                .to_handle(&raw mut map)
                        {
                            break 'next;
                        }
                        MapsAndHandlers::emplace_back(
                            maps_and_handlers,
                            DirectHandle::<Map>::from_handle(map),
                            MaybeObjectDirectHandle::from_maybe_object_handle(handler),
                        );
                        found = found.wrapping_add(1);
                    }
                }
                FeedbackIterator::advance(it);
            }
        }
        found
    }

    pub unsafe fn find_handler_for_map(this: *const Self, map: DirectHandle<Map>) -> MaybeObjectDirectHandle {
        {
            rt::local!(it = FeedbackIterator::construct(this));
            while !FeedbackIterator::done(it) {
                if FeedbackIterator::map(it).base.base.eq(map.deref().base.base)
                    && !FeedbackIterator::handler(it).base.is_cleared_weak()
                {
                    return MaybeObjectDirectHandle::from_maybe_object_handle(NexusConfig::new_handle_maybe_object(
                        Self::config(this),
                        FeedbackIterator::handler(it),
                    ));
                }
                FeedbackIterator::advance(it);
            }
        }
        MaybeObjectDirectHandle::new()
    }

    pub unsafe fn get_name(this: *const Self) -> Tagged<Name> {
        if is_keyed_store_ic_kind(Self::kind(this))
            || is_keyed_load_ic_kind(Self::kind(this))
            || is_keyed_has_ic_kind(Self::kind(this))
            || is_define_keyed_own_ic_kind(Self::kind(this))
        {
            let feedback = Self::get_feedback(this);
            if is_property_name_feedback(feedback) {
                return cast::<TaggedHeapObject, Tagged<Name>, Name, HeapObject>(
                    feedback.base.get_heap_object_assume_strong(),
                );
            }
        }
        if is_define_keyed_own_property_in_literal_kind(Self::kind(this)) {
            let extra = Self::get_feedback_extra(this);
            if is_property_name_feedback(extra) {
                return cast::<TaggedHeapObject, Tagged<Name>, Name, HeapObject>(
                    extra.base.get_heap_object_assume_strong(),
                );
            }
        }
        <Tagged<Name>>::new()
    }

    /// For KeyedLoad ICs.
    pub unsafe fn get_keyed_access_load_mode(this: *const Self) -> KeyedAccessLoadMode {
        // TODO(victorgomes): The KeyedAccessLoadMode::InBounds is doing double duty
        // here. It shouldn't be used for property loads.
        if matches!(Self::get_key_type(this), IcCheckType::Property) {
            return KeyedAccessLoadMode::InBounds;
        }
        rt::object!(maps_and_handlers = MapsAndHandlers::construct((*Self::config(this)).isolate()));
        Self::extract_maps_and_handlers(
            this,
            maps_and_handlers,
            &mut rt::scoped(function_3::<*mut Handle<Map>, MaybeHandle<Map>>::new()).0,
        );
        let mut mode = KeyedAccessLoadMode::InBounds;
        let mut begin = MapsAndHandlers::begin(maps_and_handlers);
        let end = MapsAndHandlers::end(maps_and_handlers);
        while MapsAndHandlersIterator::ne(&raw mut begin, end) {
            let handler = begin.deref().second;
            mode = generalize_keyed_access_load_mode(mode, LoadHandler::get_keyed_access_load_mode(handler.deref()));
            MapsAndHandlersIterator::inc(&raw mut begin);
        }
        mode
    }
}

pub unsafe fn builtin_has_keyed_access_store_mode(builtin: Builtin) -> bool {
    match builtin {
        builtin::KeyedStoreIC_SloppyArguments_InBounds
        | builtin::KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW
        | builtin::KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB
        | builtin::KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW
        | builtin::StoreFastElementIC_InBounds
        | builtin::StoreFastElementIC_NoTransitionGrowAndHandleCOW
        | builtin::StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB
        | builtin::StoreFastElementIC_NoTransitionHandleCOW
        | builtin::ElementsTransitionAndStore_InBounds
        | builtin::ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW
        | builtin::ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB
        | builtin::ElementsTransitionAndStore_NoTransitionHandleCOW => true,
        _ => false,
    }
}

pub unsafe fn keyed_access_store_mode_for_builtin(builtin: Builtin) -> KeyedAccessStoreMode {
    match builtin {
        builtin::KeyedStoreIC_SloppyArguments_InBounds
        | builtin::StoreFastElementIC_InBounds
        | builtin::ElementsTransitionAndStore_InBounds => KeyedAccessStoreMode::InBounds,
        builtin::KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW
        | builtin::StoreFastElementIC_NoTransitionGrowAndHandleCOW
        | builtin::ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW => KeyedAccessStoreMode::GrowAndHandleCOW,
        builtin::KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB
        | builtin::StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB
        | builtin::ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB => {
            KeyedAccessStoreMode::IgnoreTypedArrayOOB
        }
        builtin::KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW
        | builtin::StoreFastElementIC_NoTransitionHandleCOW
        | builtin::ElementsTransitionAndStore_NoTransitionHandleCOW => KeyedAccessStoreMode::HandleCOW,
        _ => unreachable!(),
    }
}

impl FeedbackNexus {
    /// For KeyedStore ICs.
    pub unsafe fn get_keyed_access_store_mode(this: *const Self) -> KeyedAccessStoreMode {
        let mut mode = KeyedAccessStoreMode::InBounds;
        if matches!(Self::get_key_type(this), IcCheckType::Property) {
            return mode;
        }
        rt::object!(maps_and_handlers = MapsAndHandlers::construct((*Self::config(this)).isolate()));
        Self::extract_maps_and_handlers(
            this,
            maps_and_handlers,
            &mut rt::scoped(function_3::<*mut Handle<Map>, MaybeHandle<Map>>::new()).0,
        );
        let mut begin = MapsAndHandlers::begin(maps_and_handlers);
        let end = MapsAndHandlers::end(maps_and_handlers);
        'outer: while MapsAndHandlersIterator::ne(&raw mut begin, end) {
            'next: {
                let maybe_code_handler = begin.deref().second;
                // The first handler that isn't the slow handler will have the bits we need.
                let builtin_handler: Builtin = if is_store_handler(maybe_code_handler.object().deref_object()) {
                    let data_handler = cast::<DirectHandle<Object>, DirectHandle<StoreHandler>, StoreHandler, Object>(
                        maybe_code_handler.object(),
                    );
                    if is_smi_object(
                        DataHandler::smi_handler(data_handler.arrow().arrow().arrow() as *const DataHandler).base,
                    ) {
                        // Decode the KeyedAccessStoreMode information from the Handler.
                        mode = StoreHandler::get_keyed_access_store_mode(TaggedUnion::<
                            MaybeObject,
                            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
                        >::from_tagged_union::<Union<Smi, Code>>(
                            DataHandler::smi_handler(data_handler.arrow().arrow().arrow() as *const DataHandler),
                        ));
                        if !store_mode_is_in_bounds(mode) {
                            return mode;
                        }
                        break 'next;
                    } else {
                        let code = trusted_cast::<
                            TaggedUnion<Union<Smi, Code>, TaggedObject>,
                            Tagged<Code>,
                            Code,
                            Union<Smi, Code>,
                        >(DataHandler::smi_handler(
                            data_handler.arrow().arrow().arrow() as *const DataHandler,
                        ));
                        Code::builtin_id(code.arrow())
                    }
                } else if is_smi_object(maybe_code_handler.object().deref_object()) {
                    // Skip for Proxy Handlers.
                    if maybe_code_handler.object().deref_object().base.eq(StoreHandler::store_proxy().base) {
                        break 'next;
                    }
                    // Decode the KeyedAccessStoreMode information from the Handler.
                    mode = StoreHandler::get_keyed_access_store_mode(maybe_code_handler.deref());
                    if !store_mode_is_in_bounds(mode) {
                        return mode;
                    }
                    break 'next;
                } else if is_define_keyed_own_ic_kind(Self::kind(this)) {
                    mode = StoreHandler::get_keyed_access_store_mode(maybe_code_handler.deref());
                    if !store_mode_is_in_bounds(mode) {
                        return mode;
                    }
                    break 'next;
                } else {
                    // Element store without prototype chain check.
                    let code = trusted_cast::<TaggedObject, Tagged<Code>, Code, Object>(
                        maybe_code_handler.object().deref_object(),
                    );
                    Code::builtin_id(code.arrow())
                };
                if Builtins::IsBuiltinId(builtin_handler) {
                    if !builtin_has_keyed_access_store_mode(builtin_handler) {
                        break 'next;
                    }
                    mode = keyed_access_store_mode_for_builtin(builtin_handler);
                    break 'outer;
                }
            }
            MapsAndHandlersIterator::inc(&raw mut begin);
        }
        mode
    }

    pub unsafe fn is_one_map_many_names(this: *const Self) -> bool {
        // "1 map, many names" mode is currently only used for Wasm maps, and
        // {is_any_wasm_object_map} is currently only defined for Wasm-enabled builds.

        if !is_keyed_load_ic_kind(Self::kind(this)) && !is_keyed_store_ic_kind(Self::kind(this)) {
            return false;
        }
        let pair = Self::get_feedback_pair(this);
        let mut heap_object = TaggedHeapObject::new();
        if !pair.first.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
            return false;
        }
        if !is_map_heap_object(heap_object) {
            return false;
        }
        if !is_any_wasm_object_map(cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(heap_object)) {
            return false;
        }
        if !is_smi(pair.second.base) {
            return false;
        }
        let handler = pair.second.base.to_smi();
        handler.base.eq(LoadHandler::load_generic().base) || handler.base.eq(StoreHandler::store_generic().base)
    }

    /// For KeyedLoad and KeyedStore ICs.
    pub unsafe fn get_key_type(this: *const Self) -> IcCheckType {
        let mut pair = Self::get_feedback_pair(this);
        let mut feedback = pair.first;
        if feedback.base.eq(Self::megamorphic_sentinel(this).base) {
            return IcCheckType::from_raw(Smi::to_int(TaggedObject::from_tagged_impl(
                cast::<
                    TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                    TaggedSmi,
                    Smi,
                    MaybeObject,
                >(pair.second)
                .base,
            )));
        }
        if Self::is_one_map_many_names(this) {
            return IcCheckType::Property;
        }
        let maybe_name = *if is_define_keyed_own_property_in_literal_kind(Self::kind(this))
            || is_define_keyed_own_ic_kind(Self::kind(this))
        {
            &raw mut pair.second
        } else {
            &raw mut feedback
        };
        if is_property_name_feedback(maybe_name) { IcCheckType::Property } else { IcCheckType::Element }
    }

    pub unsafe fn get_binary_operation_feedback(this: *const Self) -> BinaryOperationHint {
        let feedback = Self::get_feedback(this).base.to_smi().value();
        binary_operation_hint_from_feedback(feedback)
    }

    pub unsafe fn get_compare_operation_feedback(this: *const Self) -> CompareOperationHint {
        let feedback = Self::get_feedback(this).base.to_smi().value();
        compare_operation_hint_from_feedback(feedback)
    }

    pub unsafe fn get_type_of_feedback(this: *const Self) -> TypeOfFeedbackResult {
        Self::get_feedback(this).base.to_smi().value() as TypeOfFeedbackResult
    }

    pub unsafe fn get_for_in_feedback(this: *const Self) -> ForInHint {
        let feedback = Self::get_feedback(this).base.to_smi().value();
        for_in_hint_from_feedback(ForInFeedback::from_raw(feedback as u8))
    }

    /// For instance_of ICs.
    pub unsafe fn get_constructor_feedback(this: *const Self) -> MaybeDirectHandle<JSObject> {
        let feedback = Self::get_feedback(this);
        let mut heap_object = TaggedHeapObject::new();
        if feedback.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
            return MaybeDirectHandle::from_handle::<JSObject>((*Self::config(this)).new_handle::<JSObject>(cast::<
                TaggedHeapObject,
                Tagged<JSObject>,
                JSObject,
                HeapObject,
            >(
                heap_object,
            )));
        }
        MaybeDirectHandle::new()
    }
}

impl FeedbackIterator {
    pub unsafe fn construct(this: *mut Self, nexus: *const FeedbackNexus) {
        (*this).polymorphic_feedback = DirectHandle::<WeakFixedArray>::new();
        (*this).map = <Tagged<Map>>::new();
        (*this).handler =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::new();
        (*this).done = false;
        (*this).index = -1;
        (*this).state = FeedbackIteratorState::Other;
        let pair = FeedbackNexus::get_feedback_pair(nexus);
        let feedback = pair.first;
        let is_named_feedback = is_property_name_feedback(feedback);
        let mut heap_object = TaggedHeapObject::new();
        if (feedback.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) && is_weak_fixed_array_heap_object(heap_object)) || is_named_feedback {
            (*this).index = 0;
            (*this).state = FeedbackIteratorState::Polymorphic;
            heap_object = feedback.base.get_heap_object_assume_strong();
            if is_named_feedback {
                (*this).polymorphic_feedback = DirectHandle::<WeakFixedArray>::from_handle((*FeedbackNexus::config(nexus)).new_handle::<WeakFixedArray>(cast::<TaggedHeapObject, Tagged<WeakFixedArray>, WeakFixedArray, HeapObject>(pair.second.base.get_heap_object_assume_strong())));
            } else {
                (*this).polymorphic_feedback = DirectHandle::<WeakFixedArray>::from_handle((*FeedbackNexus::config(nexus)).new_handle::<WeakFixedArray>(cast::<TaggedHeapObject, Tagged<WeakFixedArray>, WeakFixedArray, HeapObject>(heap_object)));
            }
            Self::advance_polymorphic(this);
        } else if feedback.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
            (*this).state = FeedbackIteratorState::Monomorphic;
            let handler = pair.second;
            (*this).map = cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(heap_object);
            (*this).handler = handler;
        } else {
            (*this).done = true;
        }
    }

    pub unsafe fn advance(this: *mut Self) {
        check!(!(*this).done, c"!done_");
        if matches!((*this).state, FeedbackIteratorState::Monomorphic) {
            (*this).done = true;
            return;
        }
        let _cmp = cmp_eq_impl_feedback_iterator_state((*this).state, FeedbackIteratorState::Polymorphic);
        rt::check!(_cmp, v8_fatal, c"state_ == kPolymorphic");
        Self::advance_polymorphic(this);
    }

    pub unsafe fn advance_polymorphic(this: *mut Self) {
        check!(!(*this).done, c"!done_");
        let _cmp = cmp_eq_impl_feedback_iterator_state((*this).state, FeedbackIteratorState::Polymorphic);
        rt::check!(_cmp, v8_fatal, c"state_ == kPolymorphic");
        let length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            (*this).polymorphic_feedback.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let mut heap_object = TaggedHeapObject::new();
        while ((*this).index as u32) < length {
            if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                (*this).polymorphic_feedback.arrow().arrow().arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                (*this).index as u32,
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut heap_object)
            {
                let handler = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                    (*this).polymorphic_feedback.arrow().arrow().arrow()
                        as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    (*this).index.wrapping_add(Self::HANDLER_OFFSET) as u32,
                );
                (*this).map = cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(heap_object);
                (*this).handler = handler;
                (*this).index = (*this).index.wrapping_add(Self::ENTRY_SIZE);
                return;
            }
            (*this).index = (*this).index.wrapping_add(Self::ENTRY_SIZE);
        }
        let _cmp = cmp_eq_impl_i32_2((*this).index, length);
        rt::check!(_cmp, v8_fatal, c"index_ == length");
        (*this).done = true;
    }
}
