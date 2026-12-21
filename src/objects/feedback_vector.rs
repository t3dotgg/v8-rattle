// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/feedback-vector-inl.h, src/objects/feedback-vector.cc, src/objects/feedback-vector.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::functional::function_2;
use crate::lib::optional::{OptionalMoveBaseMaybeObjectHandle, OptionalStorageBaseMaybeObjectHandle, optional, optional_3};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::utility::{PairMaybeObject, make_pair, pair};
use crate::src::base::small_vector;
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_3, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3,
    BIT_FIELD_SHIFT_30, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_6, BitField, BitSetComputer,
};
use crate::src::base::logging::{check, check_3, check_eq_4, check_ge, check_gt_2, check_lt, unreachable, v8_fatal};
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::base::platform::mutex::{MutexGuard, MutexGuardIf};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::code_stub_assembler::OffsetOfDataStart;
use crate::src::codegen::compiler::Make;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationType, BinaryOperationFeedbackType, CallFeedbackContent,
    CompareOperationFeedbackType, DONT_ADAPT, ForInFeedback, HeapObjectReferenceType, INT32_SIZE, IcCheckType,
    InlineCacheState, KeyedAccessLoadMode, KeyedAccessStoreMode, LANGUAGE_MODE_SIZE, LanguageMode, MAX_INT,
    OBJECT_ALIGNMENT, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag, RelaxedStoreTag, SpeculationMode,
    TAGGED_SIZE, TypeOfFeedback, TypeOfFeedbackResult, TypeofMode, UINT16_SIZE, generalize_keyed_access_load_mode,
    is_strict, object_pointer_align, store_mode_is_in_bounds,
};
use crate::src::copies::base::bits::count_population_u32;
use crate::src::copies::base::logging::cmp_eq_impl_lhs_maybe_object;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::maybe_handles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSmallVector, DirectHandleVector, Handle, Handle_2, MapHandles, direct_handle_tagged,
    handle, handle_local_heap,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, MaybeObjectHandle};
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
    ArrayList, DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakFixedArray, WeakHomomorphicFixedArray,
};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_allocation_site_heap_object, is_code_heap_object, is_data_handler_heap_object,
    is_feedback_cell_heap_object, is_js_bound_function_heap_object, is_js_function_heap_object, is_map_heap_object,
    is_name_heap_object, is_store_handler, is_string_heap_object, is_symbol_heap_object,
    is_weak_fixed_array_heap_object, is_weak_homomorphic_fixed_array_heap_object,
};
use crate::src::objects::instance_type::is_any_wasm_object_map;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::maybe_object::{CLEARED_WEAK_VALUE, cleared_value};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{is_smi, is_smi_object};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{
    ClearedWeakValue, Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, Weak, make_weak,
    make_weak_heap_object, make_weak_heap_object_reference,
};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint, ForInHint};
use crate::src::objects::union::{HeapObjectReference, MaybeObject, Union};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, get_read_only_roots};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::thread_id::ThreadId, src::objects::heap_object::is_internalized_string_heap_object};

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
    pub handlers: DirectHandleSmallVector<Object, 4, Handle<Object>>,
    pub handlers_reference_types: SmallVector<HeapObjectReferenceType, 4>,
}

impl MapsAndHandlers {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.handlers_reference_types.destroy();
        self.handlers.destroy();
        self.maps.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapsAndHandlersIterator {
    pub container: Ptr<MapsAndHandlers>,
    pub index: usize,
}

impl MapsAndHandlersIterator {
    #[inline]
    pub unsafe fn ne(&self, other: Self) -> bool { self.index != other.index }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().index = self.index.wrapping_add(1);
        self.p()
    }

    #[inline]
    // DCHECK_NOT_NULL(container);
    pub unsafe fn deref(self) -> pair<DirectHandle<Map>, MaybeObjectDirectHandle> { self.container.index(self.index) }

    #[inline]
    pub unsafe fn new(container: Ptr<MapsAndHandlers>, i: usize) -> Self { Self { container, index: i } }
}

impl MapsAndHandlers {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.maps.construct(isolate);
        self.handlers.construct(isolate);
        self.handlers_reference_types.construct();
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.maps.empty() }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.maps.size() }

    #[inline]
    pub unsafe fn reserve(&self, capacity: usize) {
        self.maps.reserve(capacity);
        self.handlers.reserve(capacity);
    }

    #[inline]
    pub unsafe fn index(&self, i: usize) -> pair<DirectHandle<Map>, MaybeObjectDirectHandle> {
        rt::dcheck!(i < self.size());
        let handler: MaybeObjectDirectHandle = match *self.handlers_reference_types.index(i) {
            HeapObjectReferenceType::STRONG => MaybeObjectDirectHandle::with_object(*self.handlers.index(i)),
            HeapObjectReferenceType::WEAK => MaybeObjectDirectHandle::weak(*self.handlers.index(i)),
        };
        pair::with_u1(*self.maps.index(i), handler)
    }

    #[inline]
    pub unsafe fn set_map(&self, i: usize, map: DirectHandle<Map>) {
        rt::dcheck!(i < self.size());
        *self.maps.index_mut(i).m() = map;
    }

    #[inline]
    pub unsafe fn set_handler(&self, i: usize, handler: MaybeObjectDirectHandle) {
        rt::dcheck!(i < self.size());
        *self.handlers.index_mut(i).m() =
            if handler.is_null() { DirectHandle::<Object, Handle<Object>>::new() } else { handler.object() };
        *self.handlers_reference_types.index_mut(i).m() = handler.reference_type();
    }

    #[inline]
    pub unsafe fn emplace_back(&self, map: DirectHandle<Map>, handler: MaybeObjectDirectHandle) {
        self.maps.push_back(map);
        self.handlers.push_back(if handler.is_null() {
            DirectHandle::<Object, Handle<Object>>::new()
        } else {
            handler.object()
        });
        self.handlers_reference_types.push_back(handler.reference_type());
    }

    #[inline]
    pub unsafe fn begin(&self) -> MapsAndHandlersIterator { MapsAndHandlersIterator::new(self.p(), 0) }

    #[inline]
    pub unsafe fn end(&self) -> MapsAndHandlersIterator { MapsAndHandlersIterator::new(self.p(), self.size()) }

    #[inline]
    pub unsafe fn maps(&self) -> Vector<DirectHandle<Map>> { vector_of(self.maps.p()) }
}

impl rt::Destroy for MapsAndHandlers {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapsAndHandlers) { MapsAndHandlers::destroy(&*this) }
}

#[inline]
pub unsafe fn is_call_ic_kind(kind: FeedbackSlotKind) -> bool { matches!(kind, FeedbackSlotKind::Call) }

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
    // DCHECK(IsSetNamedICKind(kind) || is_define_named_own_ic_kind(kind) || is_store_global_ic_kind(kind) ||
    //     is_keyed_store_ic_kind(kind) || is_define_keyed_own_ic_kind(kind));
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

rt::derives!(ClosureFeedbackCellArray, base: TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>);

impl ClosureFeedbackCellArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ClosureFeedbackCellArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<FeedbackCell>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<FeedbackCell>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(ClosureFeedbackCellArray as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVector {
    pub base: HeapObject,
    pub length: i32,
    pub invocation_count: atomic<i32, __atomic_base<i32>>,
    pub invocation_count_before_stable: atomic<u8, __atomic_base<u8>>,
    pub osr_state: OsrState,
    pub flags: FeedbackVectorFlags,
    pub osr_entry_count: atomic<u8, __atomic_base<u8>>,
    pub shared_function_info: TaggedMember<SharedFunctionInfo>,
    pub closure_feedback_cell_array: TaggedMember<ClosureFeedbackCellArray>,
    pub parent_feedback_cell: TaggedMember<FeedbackCell>,
    pub flexible_array_member_data: [TaggedMember<MaybeObject>; 0],
}

rt::derives!(FeedbackVector, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsrState {
    pub base: BitFieldGroup<OsrState, u8>,
}

rt::derives!(OsrState, base: BitFieldGroup<OsrState, u8>);

impl OsrState {
    #[inline]
    pub unsafe fn osr_urgency(self) -> u32 { self.get::<u32, 0, 3, 0, 0, { BitField::<u32, 0, 3, u8>::MASK_U32 }>() }

    #[inline]
    pub unsafe fn with_osr_urgency(self, value: u32) -> Self {
        self.with::<u32, 0, 3, 0, 0, 0, { BitField::<u32, 0, 3, u8>::MASK_U32 }, { BitField::<u32, 0, 3, u8>::MAX }>(
            value,
        )
    }

    #[inline]
    pub unsafe fn maybe_has_turbofan_osr_code(self) -> bool {
        self.get::<bool, 3, 1, 0, 0, { BitField::<bool, 3, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn with_maybe_has_turbofan_osr_code(self, value: bool) -> Self {
        self.with::<bool, 3, 1, 0, 0, { BIT_FIELD_SHIFT_3 }, { BitField::<bool, 3, 1, u8>::MASK_BOOL }, 0>(value)
    }

    #[inline]
    pub unsafe fn maybe_has_maglev_osr_code(self) -> bool {
        self.get::<bool, 4, 1, 0, 0, { BitField::<bool, 4, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn with_maybe_has_maglev_osr_code(self, value: bool) -> Self {
        self.with::<bool, 4, 1, 0, 0, { BIT_FIELD_SHIFT_4 }, { BitField::<bool, 4, 1, u8>::MASK_BOOL }, 0>(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorFlags {
    pub base: BitFieldGroup<FeedbackVectorFlags, u8>,
}

rt::derives!(FeedbackVectorFlags, base: BitFieldGroup<FeedbackVectorFlags, u8>);

impl FeedbackVectorFlags {
    #[inline]
    pub unsafe fn tiering_in_progress(self) -> bool {
        self.get::<bool, 0, 1, 0, 0, { BitField::<bool, 0, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn with_tiering_in_progress(self, value: bool) -> Self {
        self.with::<bool, 0, 1, 0, 0, { BIT_FIELD_SHIFT_0 }, { BitField::<bool, 0, 1, u8>::MASK_BOOL }, 0>(value)
    }

    #[inline]
    pub unsafe fn osr_tiering_in_progress(self) -> bool {
        self.get::<bool, 1, 1, 0, 0, { BitField::<bool, 1, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn with_osr_tiering_in_progress(self, value: bool) -> Self {
        self.with::<bool, 1, 1, 0, 0, { BIT_FIELD_SHIFT_1 }, { BitField::<bool, 1, 1, u8>::MASK_BOOL }, 0>(value)
    }

    #[inline]
    pub unsafe fn interrupt_budget_reset_by_ic_change(self) -> bool {
        self.get::<bool, 2, 1, 0, 0, { BitField::<bool, 2, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn with_interrupt_budget_reset_by_ic_change(self, value: bool) -> Self {
        self.with::<bool, 2, 1, 0, 0, { BIT_FIELD_SHIFT_2 }, { BitField::<bool, 2, 1, u8>::MASK_BOOL }, 0>(value)
    }
}

impl OsrState {
    #[inline]
    pub unsafe fn from_u8(p1: u8) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u8>::new() } }
}

impl FeedbackVectorFlags {
    #[inline]
    pub unsafe fn from_u8(p1: u8) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u8>::new() } }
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
    pub unsafe fn clear_slots(&self, isolate: Ptr<Isolate>) -> bool {
        self.clear_slots_with_behavior(isolate, ClearBehavior::Default)
    }

    /// As above, but clears *all* slots - even those that we usually keep (e.g.:
    /// BinaryOp feedback).
    #[inline]
    pub unsafe fn clear_all_slots_for_testing(&self, isolate: Ptr<Isolate>) -> bool {
        self.clear_slots_with_behavior(isolate, ClearBehavior::ClearAll)
    }

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn raw_feedback_slots(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> {
        self.flexible_array_member_data.p()
    }

    #[inline]
    pub unsafe fn raw_feedback_slots_mut(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> {
        self.flexible_array_member_data.p()
    }
}

rt::forward!(OsrState as New<u8>: new(p1: u8) -> Self = Self::from_u8);
rt::forward!(FeedbackVectorFlags as New<u8>: new(p1: u8) -> Self = Self::from_u8);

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
        let _cmp = length <= Self::MAX_LENGTH;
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
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().slot_kinds = ZoneVector::<FeedbackSlotKind>::new(zone);
        self.m().create_closure_parameter_counts = ZoneVector::<u16>::new(zone);
        self.slot_kinds.reserve(16);
    }

    #[inline]
    pub unsafe fn slot_count(&self) -> i32 { self.slot_kinds.size() as i32 }

    #[inline]
    pub unsafe fn create_closure_slot_count(&self) -> i32 { self.create_closure_parameter_counts.size() as i32 }

    #[inline]
    pub unsafe fn add_create_closure_parameter_count(&self, parameter_count: u16) -> i32 {
        self.create_closure_parameter_counts.push_back_copy(parameter_count.p());
        self.create_closure_slot_count().wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn get_create_closure_parameter_count(&self, index: i32) -> u16 {
        *self.create_closure_parameter_counts.at(index as usize)
    }

    #[inline]
    pub unsafe fn get_kind(&self, slot: FeedbackSlot) -> FeedbackSlotKind {
        *self.slot_kinds.at(slot.to_int() as usize)
    }

    #[inline]
    pub unsafe fn add_call_ic_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::Call) }

    #[inline]
    pub unsafe fn add_load_ic_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::LoadProperty) }

    #[inline]
    pub unsafe fn add_load_global_ic_slot(&self, typeof_mode: TypeofMode) -> FeedbackSlot {
        self.add_slot(if matches!(typeof_mode, TypeofMode::Inside) {
            FeedbackSlotKind::LoadGlobalInsideTypeof
        } else {
            FeedbackSlotKind::LoadGlobalNotInsideTypeof
        })
    }

    #[inline]
    pub unsafe fn add_keyed_load_ic_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::LoadKeyed) }

    #[inline]
    pub unsafe fn add_keyed_has_ic_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::HasKeyed) }

    #[inline]
    pub unsafe fn get_store_ic_slot(&self, language_mode: LanguageMode) -> FeedbackSlotKind {
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        if is_strict(language_mode) { FeedbackSlotKind::SetNamedStrict } else { FeedbackSlotKind::SetNamedSloppy }
    }

    #[inline]
    pub unsafe fn add_store_ic_slot(&self, language_mode: LanguageMode) -> FeedbackSlot {
        self.add_slot(self.get_store_ic_slot(language_mode))
    }

    #[inline]
    pub unsafe fn add_define_named_own_ic_slot(&self) -> FeedbackSlot {
        self.add_slot(FeedbackSlotKind::DefineNamedOwn)
    }

    /// Similar to DefinedNamedOwn, but will throw if a private field already
    /// exists.
    #[inline]
    pub unsafe fn add_define_keyed_own_ic_slot(&self) -> FeedbackSlot {
        self.add_slot(FeedbackSlotKind::DefineKeyedOwn)
    }

    #[inline]
    pub unsafe fn add_store_global_ic_slot(&self, language_mode: LanguageMode) -> FeedbackSlot {
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        self.add_slot(if is_strict(language_mode) {
            FeedbackSlotKind::StoreGlobalStrict
        } else {
            FeedbackSlotKind::StoreGlobalSloppy
        })
    }

    #[inline]
    pub unsafe fn get_keyed_store_ic_slot_kind(&self, language_mode: LanguageMode) -> FeedbackSlotKind {
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        if is_strict(language_mode) { FeedbackSlotKind::SetKeyedStrict } else { FeedbackSlotKind::SetKeyedSloppy }
    }

    #[inline]
    pub unsafe fn add_keyed_store_ic_slot(&self, language_mode: LanguageMode) -> FeedbackSlot {
        self.add_slot(self.get_keyed_store_ic_slot_kind(language_mode))
    }

    #[inline]
    pub unsafe fn add_store_in_array_literal_ic_slot(&self) -> FeedbackSlot {
        self.add_slot(FeedbackSlotKind::StoreInArrayLiteral)
    }

    #[inline]
    pub unsafe fn add_binary_op_ic_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::BinaryOp) }

    #[inline]
    pub unsafe fn add_compare_ic_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::CompareOp) }

    #[inline]
    pub unsafe fn add_for_in_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::ForIn) }

    #[inline]
    pub unsafe fn add_instance_of_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::InstanceOf) }

    #[inline]
    pub unsafe fn add_type_of_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::TypeOf) }

    #[inline]
    pub unsafe fn add_literal_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::Literal) }

    #[inline]
    pub unsafe fn add_define_keyed_own_property_in_literal_ic_slot(&self) -> FeedbackSlot {
        self.add_slot(FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral)
    }

    #[inline]
    pub unsafe fn add_clone_object_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::CloneObject) }

    #[inline]
    pub unsafe fn add_jump_loop_slot(&self) -> FeedbackSlot { self.add_slot(FeedbackSlotKind::JumpLoop) }

    #[inline]
    pub unsafe fn add_string_add_and_internalize_ic_slot(&self) -> FeedbackSlot {
        self.add_slot(FeedbackSlotKind::StringAddAndInternalize)
    }

    #[inline]
    pub unsafe fn append(&self, kind: FeedbackSlotKind) { self.slot_kinds.push_back_copy(kind.p()); }
}

/// Helper class that creates a feedback slot on-demand.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFeedbackSlot {
    pub kind: FeedbackSlotKind,
    pub slot: FeedbackSlot,
    pub spec_: Ptr<FeedbackVectorSpec>,
}

impl SharedFeedbackSlot {
    /// FeedbackSlot default constructor constructs an invalid slot.
    #[inline]
    pub unsafe fn new(spec_: Ptr<FeedbackVectorSpec>, kind: FeedbackSlotKind) -> Self {
        Self { kind, slot: FeedbackSlot::new(), spec_ }
    }

    #[inline]
    pub unsafe fn get(&self) -> FeedbackSlot {
        if self.slot.is_invalid() {
            self.m().slot = self.spec_.add_slot(self.kind);
        }
        self.slot
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackMetadata {
    pub base: HeapObject,
    pub slot_count: i32,
    pub create_closure_slot_count: i32,
}

rt::derives!(FeedbackMetadata, base: HeapObject);

impl FeedbackMetadata {
    /// The number of slots that this metadata contains. Stored as an int32.
    #[inline]
    pub unsafe fn slot_count(&self) -> i32 { self.slot_count }

    /// The number of feedback cells required for create closures. Stored as an
    /// int32.
    /// TODO(mythria): Consider using 16 bits for this and slot_count so that we
    /// can save 4 bytes.
    #[inline]
    pub unsafe fn create_closure_slot_count(&self) -> i32 { self.create_closure_slot_count }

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
    pub metadata_handle: Handle_2<FeedbackMetadata>,
    pub metadata: Tagged<FeedbackMetadata>,
    pub cur_slot: FeedbackSlot,
    pub next_slot: FeedbackSlot,
    pub slot_kind: FeedbackSlotKind,
}

impl FeedbackMetadataIterator {
    #[inline]
    pub unsafe fn new(metadata: Handle_2<FeedbackMetadata>) -> Self {
        Self {
            metadata_handle: metadata,
            metadata: Tagged::new(),
            cur_slot: FeedbackSlot::new(),
            next_slot: FeedbackSlot::with_id(0),
            slot_kind: FeedbackSlotKind::Invalid,
        }
    }

    #[inline]
    pub unsafe fn new_tagged(metadata: Tagged<FeedbackMetadata>, no_gc: DisallowGarbageCollection) -> Self {
        Self {
            metadata_handle: Handle_2::new(),
            metadata,
            cur_slot: FeedbackSlot::new(),
            next_slot: FeedbackSlot::with_id(0),
            slot_kind: FeedbackSlotKind::Invalid,
        }
    }

    /// Returns slot kind of the last slot returned by Next().
    #[inline]
    // DCHECK_NE(FeedbackSlotKind::kInvalid, slot_kind);
    pub unsafe fn kind(&self) -> FeedbackSlotKind { self.slot_kind }

    #[inline]
    pub unsafe fn metadata(&self) -> Tagged<FeedbackMetadata> {
        if !self.metadata_handle.base.is_null() { self.metadata_handle.deref() } else { self.metadata }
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
    pub isolate: Ptr<Isolate>,
    pub local_heap: Ptr<LocalHeap>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NexusConfigMode {
    MainThread,
    BackgroundThread,
}

impl NexusConfig {
    #[inline]
    // DCHECK_NOT_NULL(isolate);
    pub unsafe fn from_main_thread(isolate: Ptr<Isolate>) -> Self { Self::new(isolate) }

    #[inline]
    // DCHECK_NOT_NULL(isolate);
    pub unsafe fn from_background_thread(isolate: Ptr<Isolate>, local_heap: Ptr<LocalHeap>) -> Self {
        Self::with_local_heap(isolate, local_heap)
    }

    #[inline]
    pub unsafe fn mode(self) -> NexusConfigMode {
        if self.local_heap.is_null() { NexusConfigMode::MainThread } else { NexusConfigMode::BackgroundThread }
    }

    #[inline]
    pub unsafe fn isolate(self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn can_write(self) -> bool { matches!(self.mode(), NexusConfigMode::MainThread) }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate, local_heap: Ptr::null() } }

    #[inline]
    pub unsafe fn with_local_heap(isolate: Ptr<Isolate>, local_heap: Ptr<LocalHeap>) -> Self {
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
    pub vector_handle: Handle_2<FeedbackVector>,
    pub vector: Tagged<FeedbackVector>,
    pub slot: FeedbackSlot,
    pub kind: FeedbackSlotKind,
    /// When using the background-thread configuration, a cache is used to
    /// guarantee a consistent view of the feedback to FeedbackNexus methods.
    pub feedback_cache: optional<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>,
    pub config: NexusConfig,
}

impl FeedbackNexus {
    #[inline]
    pub unsafe fn config(&self) -> Ptr<NexusConfig> { self.config.p() }

    #[inline]
    pub unsafe fn vector(&self) -> Tagged<FeedbackVector> {
        if self.vector_handle.base.is_null() { self.vector } else { self.vector_handle.deref() }
    }

    #[inline]
    pub unsafe fn slot(&self) -> FeedbackSlot { self.slot }

    #[inline]
    pub unsafe fn kind(&self) -> FeedbackSlotKind { self.kind }

    #[inline]
    pub unsafe fn is_uninitialized(&self) -> bool { matches!(self.ic_state(), InlineCacheState::UNINITIALIZED) }

    #[inline]
    pub unsafe fn is_megamorphic(&self) -> bool { matches!(self.ic_state(), InlineCacheState::MEGAMORPHIC) }

    #[inline]
    pub unsafe fn is_cleared(&self) -> bool {
        let state = self.ic_state();
        !V8_FLAGS.use_ic.to_value() || matches!(state, InlineCacheState::UNINITIALIZED)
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
    pub unsafe fn done(&self) -> bool { self.done }

    #[inline]
    pub unsafe fn map(&self) -> Tagged<Map> { self.map }

    #[inline]
    pub unsafe fn handler(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.handler
    }

    pub const ENTRY_SIZE: i32 = 2;

    pub const HANDLER_OFFSET: i32 = 1;
}

impl FeedbackMetadata {
    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, slot_count: i32, create_closure_slot_count: i32) {
        HeapObject::construct(self, witness.roots().feedback_metadata_map());
        self.m().slot_count = slot_count;
        self.m().create_closure_slot_count = create_closure_slot_count;
        rt::dcheck!(0 <= slot_count);
        rt::dcheck!(0 <= create_closure_slot_count);
        // Initialize the data section to 0.
        let size = Self::size_for(slot_count, create_closure_slot_count);
        let data_size = size.wrapping_sub(Self::HEADER_SIZE);
        let data_start = self.address().wrapping_add(Self::HEADER_SIZE as usize);
        rt::memset(Ptr::new(data_start as *mut u8).cast::<rt::c_void>(), 0i32, data_size as usize);
    }

    /// Get slot_count using an acquire load.
    #[inline]
    pub unsafe fn slot_count_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> i32 {
        AsAtomic32::acquire_load_i32(self.slot_count.p())
    }

    /// Get create_closure_slot_count using an acquire load.
    #[inline]
    pub unsafe fn create_closure_slot_count_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> i32 {
        AsAtomic32::acquire_load_i32(self.create_closure_slot_count.p())
    }

    /// Raw accessors to the encoded slot data.
    #[inline]
    pub unsafe fn get(&self, index: i32) -> i32 {
        check_lt!(
            index as u32,
            self.word_count() as u32,
            c"static_cast<unsigned>(index) < static_cast<unsigned>(word_count())"
        );
        let offset = Self::HEADER_SIZE.wrapping_add(index.wrapping_mul(INT32_SIZE));
        read_unaligned_value((self.p().raw() as usize).wrapping_add(offset as usize))
    }

    #[inline]
    pub unsafe fn set(&self, index: i32, value: i32) {
        rt::dcheck!((index as u32) < self.word_count() as u32);
        let offset = Self::HEADER_SIZE.wrapping_add(index.wrapping_mul(INT32_SIZE));
        write_unaligned_value((self.p().raw() as usize).wrapping_add(offset as usize), value);
    }

    /// Garbage collection support.
    /// This includes any necessary padding at the end of the object for pointer
    /// size alignment.
    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 {
        Self::size_for(
            self.slot_count_with_acquire_load_tag(ACQUIRE_LOAD),
            self.create_closure_slot_count_with_acquire_load_tag(ACQUIRE_LOAD),
        )
    }

    #[inline]
    pub unsafe fn word_count(&self) -> i32 { Self::word_count_with_slot_count(self.slot_count()) }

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
        &self,
        witness: Ptr<AllocationWitness>,
        length: i32,
        shared_function_info: Tagged<SharedFunctionInfo>,
        closure_feedback_cell_array: Tagged<ClosureFeedbackCellArray>,
        parent_feedback_cell: Tagged<FeedbackCell>,
    ) {
        HeapObject::construct(self, witness.roots().feedback_vector_map());
        self.m().length = length;
        self.m().invocation_count = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.m().invocation_count_before_stable = atomic::<u8, __atomic_base<u8>>::from_value(0);
        self.m().osr_state = OsrState::new();
        self.m().flags = FeedbackVectorFlags::new();
        self.m().osr_entry_count = atomic::<u8, __atomic_base<u8>>::from_value(0);
        self.shared_function_info.construct_with_witness(witness, shared_function_info);
        self.closure_feedback_cell_array.construct_with_witness(witness, closure_feedback_cell_array);
        self.parent_feedback_cell.construct_with_witness(witness, parent_feedback_cell);
        rt::dcheck!(0 <= length);
        // TODO(leszeks): Initialize based on the feedback metadata.
        memset_tagged_slot_base(
            self.slots_start().base,
            TaggedUnion::from_tagged_read_only(witness.roots().undefined_value()),
            length as usize,
        );
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { *Ptr::to(&mut self.length()).value_move() == 0 }

    #[inline]
    pub unsafe fn metadata(&self) -> Tagged<FeedbackMetadata> { self.shared_function_info().feedback_metadata() }

    #[inline]
    pub unsafe fn metadata_with_tag(&self, tag: AcquireLoadTag) -> Tagged<FeedbackMetadata> {
        self.shared_function_info().feedback_metadata_with_acquire_load_tag(ACQUIRE_LOAD)
    }

    #[inline]
    pub unsafe fn length(&self) -> SafeHeapObjectSize { SafeHeapObjectSize::new(self.length as u32) }

    #[inline]
    pub unsafe fn invocation_count(&self) -> i32 { self.invocation_count.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn invocation_count_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> i32 {
        self.invocation_count.load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_invocation_count(&self, value: i32, p2: RelaxedStoreTag) {
        self.invocation_count.store(value, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn clear_invocation_count(&self, tag: RelaxedStoreTag) { self.set_invocation_count(0, tag); }

    #[inline]
    pub unsafe fn invocation_count_before_stable(&self) -> u8 {
        self.invocation_count_before_stable.load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn invocation_count_before_stable_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> u8 {
        self.invocation_count_before_stable.load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_invocation_count_before_stable(&self, value: u8, p2: RelaxedStoreTag) {
        self.invocation_count_before_stable.store(value, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn osr_state(&self) -> OsrState { self.osr_state }

    #[inline]
    pub unsafe fn set_osr_state(&self, value: OsrState) { self.m().osr_state = value; }

    #[inline]
    pub unsafe fn flags(&self) -> FeedbackVectorFlags { self.flags }

    #[inline]
    pub unsafe fn set_flags(&self, value: FeedbackVectorFlags) { self.m().flags = value; }

    #[inline]
    pub unsafe fn osr_entry_count(&self, p1: RelaxedLoadTag) -> u8 { self.osr_entry_count.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn shared_function_info(&self) -> Tagged<SharedFunctionInfo> { self.shared_function_info.load() }

    #[inline]
    pub unsafe fn closure_feedback_cell_array(&self) -> Tagged<ClosureFeedbackCellArray> {
        self.closure_feedback_cell_array.load()
    }

    #[inline]
    pub unsafe fn parent_feedback_cell(&self) -> Tagged<FeedbackCell> { self.parent_feedback_cell.load() }

    /// Relaxed tail access, used internally by Get/SynchronizedGet/Set.
    #[inline]
    // DCHECK_LT(static_cast<unsigned>(i), static_cast<unsigned>(length()));
    pub unsafe fn raw_feedback_slots_with_i32(
        &self,
        i: i32,
        p2: RelaxedLoadTag,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.raw_feedback_slots()
            .cast::<TaggedMember<MaybeObject>>()
            .offset(i as isize)
            .relaxed_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    pub unsafe fn set_raw_feedback_slots(
        &self,
        i: i32,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        p3: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        // DCHECK_LT(static_cast<unsigned>(i), static_cast<unsigned>(length()));
        self.raw_feedback_slots_mut().cast::<TaggedMember<MaybeObject>>().offset(i as isize).relaxed_store(
            self.p().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn osr_urgency(&self) -> i32 { self.osr_state().osr_urgency() as i32 }

    #[inline]
    pub unsafe fn set_osr_urgency(&self, urgency: i32) {
        rt::dcheck!(0 <= urgency && urgency <= Self::MAX_OSR_URGENCY);
        const { assert!(Self::MAX_OSR_URGENCY <= BitField::<u32, 0, 3, u8>::MAX as i32) };
        self.set_osr_state(self.osr_state().with_osr_urgency(urgency as u32));
    }

    #[inline]
    pub unsafe fn reset_osr_urgency(&self) { self.set_osr_urgency(0); }

    #[inline]
    pub unsafe fn maybe_has_optimized_osr_code(&self) -> bool {
        self.maybe_has_maglev_osr_code() || self.maybe_has_turbofan_osr_code()
    }

    /// Whether this vector may contain cached optimized osr code for *any* slot.
    /// May diverge from the state of the world; the invariant is that if
    /// `maybe_has(maglev|turbofan)_osr_code` is false, no optimized osr code
    /// exists.
    #[inline]
    pub unsafe fn maybe_has_maglev_osr_code(&self) -> bool { self.osr_state().maybe_has_maglev_osr_code() }

    #[inline]
    pub unsafe fn maybe_has_turbofan_osr_code(&self) -> bool { self.osr_state().maybe_has_turbofan_osr_code() }

    #[inline]
    pub unsafe fn set_maybe_has_optimized_osr_code(&self, value: bool, code_kind: CodeKind) {
        if matches!(code_kind, CodeKind::MAGLEV) {
            check_3!(V8_FLAGS.maglev_osr, c"v8_flags.maglev_osr");
            self.set_osr_state(self.osr_state().with_maybe_has_maglev_osr_code(value));
        } else {
            let _cmp = matches!(code_kind, CodeKind::TURBOFAN_JS);
            rt::check!(_cmp, v8_fatal, c"code_kind == CodeKind::TURBOFAN_JS");
            self.set_osr_state(self.osr_state().with_maybe_has_turbofan_osr_code(value));
        }
    }

    #[inline]
    pub unsafe fn interrupt_budget_reset_by_ic_change(&self) -> bool {
        self.flags().interrupt_budget_reset_by_ic_change()
    }

    #[inline]
    pub unsafe fn set_interrupt_budget_reset_by_ic_change(&self, value: bool) {
        self.set_flags(self.flags().with_interrupt_budget_reset_by_ic_change(value));
    }

    #[inline]
    pub unsafe fn tiering_in_progress(&self) -> bool { self.flags().tiering_in_progress() }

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
        &self,
        isolate: Ptr<Isolate>,
        bytecode: Handle_2<BytecodeArray>,
        slot: FeedbackSlot,
    ) -> optional_3<Tagged<Code>> {
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        // Since this is only called in the main thread, we don't need to take the
        // mutex for reading.
        let maybe_code = self.get(slot);
        if maybe_code.is_cleared_weak() {
            return optional_3::new();
        }
        let code = cast::<CodeWrapper, HeapObject, _, Tagged<CodeWrapper>>(maybe_code.get_heap_object_weak())
            .code(IsolateForSandbox::from_isolate(isolate));
        if !code.marked_for_deoptimization() {
            return optional_3::from_value(code);
        }
        {
            // Clear the cached Code object if deoptimized.
            // TODO(jgruber): Add tracing.
            let _mutex_guard = rt::scoped(MutexGuard::new(isolate.feedback_vector_access()));
            self.set(
                slot,
                TaggedUnion::from_tagged_cleared_weak_value(cleared_value()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // recompute_optimized_osr_code_flags can take the mutex again, so it has to run
        // after releasing it above.
        if !bytecode.base.is_null() {
            self.recompute_optimized_osr_code_flags(isolate, bytecode);
        }
        optional_3::new()
    }

    /// Acquires feedback_vector_access whenever it has to clear a slot, so it must
    /// not be called while holding it.
    #[inline]
    pub unsafe fn recompute_optimized_osr_code_flags(
        &self,
        isolate: Ptr<Isolate>,
        bytecode_array: Handle_2<BytecodeArray>,
    ) {
        let mut turbofan = false;
        let mut maglev = false;
        rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
        while !it.done() {
            'next: {
                if !matches!(it.current_bytecode(), Bytecode::JumpLoop) {
                    break 'next;
                }
                let code = self.get_optimized_osr_code(isolate, Handle_2::new(), it.get_slot_operand(2));
                if code.to_bool() {
                    // DCHECK(!(*code)->marked_for_deoptimization());
                    turbofan |= code.deref_mut_2().is_turbofanned();
                    maglev |= code.deref_mut_2().is_maglevved();
                }
            }
            it.advance();
        }
        if !maglev && self.maybe_has_maglev_osr_code() {
            self.set_maybe_has_optimized_osr_code(false, CodeKind::MAGLEV);
        }
        if !turbofan && self.maybe_has_turbofan_osr_code() {
            self.set_maybe_has_optimized_osr_code(false, CodeKind::TURBOFAN_JS);
        }
    }

    /// Conversion from an integer index to the underlying array to a slot.
    /// Conversion from an integer index to either a slot or an ic slot.
    #[inline]
    pub unsafe fn to_slot(index: isize) -> FeedbackSlot {
        if index == FeedbackSlot::invalid().to_int() as isize {
            return FeedbackSlot::new();
        }
        rt::dcheck!(index as usize <= i32::MAX as usize);
        FeedbackSlot::with_id(index as i32)
    }

    #[inline]
    pub unsafe fn get(
        &self,
        slot: FeedbackSlot,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let value = self.raw_feedback_slots_with_i32(Self::get_index(slot), RELAXED_LOAD);
        // DCHECK(!IsOfLegacyType(value));
        value
    }

    #[inline]
    // DCHECK_GE(index, 0);
    pub unsafe fn closure_feedback_cell(&self, index: i32) -> Tagged<FeedbackCell> {
        self.closure_feedback_cell_array().get(index as u32)
    }

    /// Use only for 1-sized slots. For longer slots, use FeedbackNexus helpers.
    #[inline]
    pub unsafe fn synchronized_get(
        &self,
        slot: FeedbackSlot,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let i = slot.to_int();
        // DCHECK_LT(static_cast<unsigned>(i), static_cast<unsigned>(this->length()));
        // See comment in synchronized_set.
        rt::dcheck!(!matches!(self.get_kind_with_tag(slot, ACQUIRE_LOAD), FeedbackSlotKind::Invalid));
        rt::dcheck!(1 == FeedbackMetadata::get_slot_size(self.get_kind_with_tag(slot, ACQUIRE_LOAD)));
        let value = self
            .raw_feedback_slots()
            .cast::<TaggedMember<MaybeObject>>()
            .offset(i as isize)
            .acquire_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>();
        // DCHECK(!IsOfLegacyType(value));
        value
    }

    #[inline]
    pub unsafe fn synchronized_set(
        &self,
        slot: FeedbackSlot,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(!IsOfLegacyType(value));
        let i = slot.to_int();
        // DCHECK_LT(static_cast<unsigned>(i), static_cast<unsigned>(this->length()));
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
        rt::dcheck!(!matches!(self.get_kind(slot), FeedbackSlotKind::Invalid));
        rt::dcheck!(1 == FeedbackMetadata::get_slot_size(self.get_kind(slot)));
        self.raw_feedback_slots_mut().cast::<TaggedMember<MaybeObject>>().offset(i as isize).release_store(
            self.p().cast(),
            value,
            mode,
        );
    }

    /// Private for initializing stores in FeedbackVector::New().
    #[inline]
    pub unsafe fn set(
        &self,
        slot: FeedbackSlot,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(!IsOfLegacyType(value));
        self.set_raw_feedback_slots(Self::get_index(slot), value, RELAXED_STORE, mode);
    }

    /// Gives access to raw memory which stores the array's data.
    #[inline]
    pub unsafe fn slots_start(&self) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new(self.raw_feedback_slots_mut().cast::<TaggedMember<MaybeObject>>().raw() as usize)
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
    // DCHECK(Is<CompareOperationFeedback::Any>(type_feedback));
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
    pub unsafe fn uninitialized_sentinel(isolate: Ptr<Isolate>) -> DirectHandle<Symbol> {
        DirectHandle::from_handle(isolate.factory().uninitialized_symbol())
    }

    /// The object that indicates a megamorphic state.
    #[inline]
    pub unsafe fn megamorphic_sentinel(isolate: Ptr<Isolate>) -> Handle_2<Symbol> {
        isolate.factory().megamorphic_symbol()
    }

    /// The object that indicates a MegaDOM state.
    #[inline]
    pub unsafe fn mega_dom_sentinel(isolate: Ptr<Isolate>) -> DirectHandle<Symbol> {
        DirectHandle::from_handle(isolate.factory().mega_dom_symbol())
    }

    /// A raw version of the uninitialized sentinel that's safe to read during
    /// garbage collection (e.g., for patching the cache).
    #[inline]
    pub unsafe fn raw_uninitialized_sentinel(isolate: Ptr<Isolate>) -> Tagged<Symbol> {
        Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).uninitialized_symbol())
    }
}

impl FeedbackMetadataIterator {
    #[inline]
    pub unsafe fn has_next(&self) -> bool { self.next_slot.to_int() < self.metadata().slot_count() }

    #[inline]
    pub unsafe fn next(&self) -> FeedbackSlot {
        rt::dcheck!(self.has_next());
        self.m().cur_slot = self.next_slot;
        self.m().slot_kind = self.metadata().get_kind(self.cur_slot);
        self.m().next_slot = FeedbackSlot::with_id(self.next_slot.to_int().wrapping_add(self.entry_size()));
        self.cur_slot
    }

    /// Returns entry size of the last slot returned by Next().
    #[inline]
    pub unsafe fn entry_size(&self) -> i32 { FeedbackMetadata::get_slot_size(self.kind()) }
}

impl NexusConfig {
    pub unsafe fn new_handle<T: Copy>(self, object: Tagged<T>) -> Handle_2<T> {
        if matches!(self.mode(), NexusConfigMode::MainThread) {
            return handle(object, self.isolate);
        }
        // DCHECK_EQ(mode(), Mode::BackgroundThread);
        handle_local_heap(object, self.local_heap)
    }

    #[inline]
    pub unsafe fn get_feedback(
        self,
        vector: Tagged<FeedbackVector>,
        slot: FeedbackSlot,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        vector.synchronized_get(slot)
    }

    #[inline]
    pub unsafe fn set_feedback(
        self,
        vector: Tagged<FeedbackVector>,
        slot: FeedbackSlot,
        feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(self.can_write());
        vector.synchronized_set(slot, feedback, mode);
    }
}

impl FeedbackNexus {
    #[inline]
    pub unsafe fn uninitialized_sentinel(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedUnion::from_tagged(FeedbackVector::uninitialized_sentinel(self.config().isolate()).deref())
    }

    #[inline]
    pub unsafe fn megamorphic_sentinel(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedUnion::from_tagged(FeedbackVector::megamorphic_sentinel(self.config().isolate()).deref())
    }

    #[inline]
    pub unsafe fn mega_dom_sentinel(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedUnion::from_tagged(FeedbackVector::mega_dom_sentinel(self.config().isolate()).deref())
    }

    /// Helpers to maintain feedback_cache.
    #[inline]
    pub unsafe fn from_handle(
        &self,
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
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> MaybeObjectHandle {
        if value.is_cleared_weak() { MaybeObjectHandle::new() } else { self.config().new_handle_maybe_object(value) }
    }

    #[inline]
    pub unsafe fn get_feedback(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let pair = self.get_feedback_pair();
        pair.first
    }

    #[inline]
    pub unsafe fn get_feedback_extra(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let pair = self.get_feedback_pair();
        pair.second
    }

    #[inline]
    pub unsafe fn get_feedback_pair(&self) -> PairMaybeObject {
        if matches!(self.config().mode(), NexusConfigMode::BackgroundThread)
            && OptionalStorageBaseMaybeObjectHandle::has_value_2(&self.feedback_cache.base)
        {
            return make_pair::<
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                _,
                _,
                _,
                _,
            >(
                self.from_handle(MaybeObjectDirectHandle::from_maybe_object_handle(
                    self.feedback_cache.arrow_mut().first,
                )),
                self.from_handle(MaybeObjectDirectHandle::from_maybe_object_handle(
                    self.feedback_cache.arrow_mut().second,
                )),
            );
        }
        let pair: PairMaybeObject = if FeedbackMetadata::get_slot_size(self.kind()) == 2 {
            self.config().get_feedback_pair(self.vector(), self.slot())
        } else {
            make_pair::<
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                _,
                _,
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            >(
                self.config().get_feedback(self.vector(), self.slot()),
                TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::new(),
            )
        };
        if matches!(self.config().mode(), NexusConfigMode::BackgroundThread)
            && !OptionalStorageBaseMaybeObjectHandle::has_value_2(&self.feedback_cache.base)
        {
            self.feedback_cache.assign_value(Ptr::to(&mut make_pair::<
                MaybeObjectHandle,
                MaybeObjectHandle,
                _,
                _,
                MaybeObjectHandle,
                MaybeObjectHandle,
            >(
                self.to_handle(pair.first), self.to_handle(pair.second)
            )));
        }
        pair
    }

    #[inline]
    pub unsafe fn set_feedback_smi(&self, feedback: TaggedSmi, mode: WriteBarrierMode) {
        self.config().set_feedback(self.vector(), self.slot(), TaggedUnion::from_tagged_smi(feedback), mode);
    }

    #[inline]
    pub unsafe fn set_feedback_maybe_object(
        &self,
        feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        self.config().set_feedback(self.vector(), self.slot(), feedback, mode);
    }

    #[inline]
    pub unsafe fn set_feedback_with_feedback_extra<FeedbackType: Copy, FeedbackExtraType: Copy, T: Copy, U: Copy>(
        &self,
        feedback: T,
        mode: WriteBarrierMode,
        feedback_extra: U,
        mode_extra: WriteBarrierMode,
    ) where
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>:
            small_vector::New<T, FeedbackType> + small_vector::New<U, FeedbackExtraType>,
    {
        self.config().set_feedback_pair(self.vector(), self.slot(), <TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as small_vector::New<T, FeedbackType>>::new(feedback), mode, <TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as small_vector::New<U, FeedbackExtraType>>::new(feedback_extra), mode_extra);
    }

    #[inline]
    pub unsafe fn set_feedback_with_feedback_extra_maybe_object<FeedbackType: Copy, T: Copy>(
        &self,
        feedback: T,
        mode: WriteBarrierMode,
        feedback_extra: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode_extra: WriteBarrierMode,
    ) where
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>:
            small_vector::New<T, FeedbackType>,
    {
        self.config().set_feedback_pair(self.vector(), self.slot(), <TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as small_vector::New<T, FeedbackType>>::new(feedback), mode, feedback_extra, mode_extra);
    }

    #[inline]
    pub unsafe fn set_feedback_with_feedback_extra_maybe_object_2<FeedbackExtraType: Copy, T: Copy>(
        &self,
        feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
        feedback_extra: T,
        mode_extra: WriteBarrierMode,
    ) where
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>:
            small_vector::New<T, FeedbackExtraType>,
    {
        self.config().set_feedback_pair(self.vector(), self.slot(), feedback, mode, <TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as small_vector::New<T, FeedbackExtraType>>::new(feedback_extra), mode_extra);
    }

    #[inline]
    pub unsafe fn set_feedback_extra<FeedbackExtraType: Copy, T: Copy>(
        &self,
        feedback_extra: T,
        mode_extra: WriteBarrierMode,
    ) where
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>:
            small_vector::New<T, FeedbackExtraType>,
    {
        self.config().set_feedback_extra(self.vector(), self.slot(), <TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as small_vector::New<T, FeedbackExtraType>>::new(feedback_extra), mode_extra);
    }

    #[inline]
    pub unsafe fn set_feedback_with_feedback_extra_maybe_object_maybe_object(
        &self,
        feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
        feedback_extra: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode_extra: WriteBarrierMode,
    ) {
        self.config().set_feedback_pair(self.vector(), self.slot(), feedback, mode, feedback_extra, mode_extra);
    }

    /// Used to obtain maps and handlers. This is used by compilers to get all the
    /// feedback stored in the vector.
    pub unsafe fn iterate_maps_with_uncleared_handler(
        &self,
        function: impl Fn(DirectHandle<Map>, MaybeObjectDirectHandle) + Copy,
    ) {
        // We don't need DisallowGarbageCollection here: accessing it.map() and
        // it.handle() is safe between it.Advance() and a potential GC call in
        // function(). The it itself is not invalidated, since it holds the
        // polymorphic array by handle.
        // TODO(370727490): Make the FeedbackIterator GC safe (e.g. look up
        // map/handler in the feedback array on-demand).
        rt::local!(it = FeedbackIterator::construct(self.p()));
        while !it.done() {
            let map = <DirectHandle<Map>>::from_handle(self.config().new_handle(it.map()));
            let handler_obj = it.handler();
            if !handler_obj.is_cleared_weak() {
                function(
                    map,
                    MaybeObjectDirectHandle::from_maybe_object_handle(
                        self.config().new_handle_maybe_object(handler_obj),
                    ),
                );
            }
            it.advance();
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
    pub unsafe fn add_slot(&self, kind: FeedbackSlotKind) -> FeedbackSlot {
        let slot = self.slot_count();
        let entries_per_slot = FeedbackMetadata::get_slot_size(kind);
        self.append(kind);
        for _ in 1..entries_per_slot {
            self.append(FeedbackSlotKind::Invalid);
        }
        FeedbackSlot::with_id(slot)
    }
}

pub unsafe fn is_property_name_feedback(
    feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    let mut heap_object = TaggedHeapObject::new();
    if !feedback.get_heap_object_if_strong_weak(heap_object.p()) {
        return false;
    }
    if is_string_heap_object(heap_object) {
        rt::dcheck!(is_internalized_string_heap_object(heap_object));
        return true;
    }
    if !is_symbol_heap_object(heap_object) {
        return false;
    }
    let symbol = cast::<Symbol, HeapObject, _, Tagged<Symbol>>(heap_object);
    let roots = get_read_only_roots();
    symbol.base.base.ne(roots.uninitialized_symbol().base.base.base)
        && symbol.base.base.ne(roots.mega_dom_symbol().base.base.base)
        && symbol.base.base.ne(roots.megamorphic_symbol().base.base.base)
}

pub unsafe fn print_feedback_slot_kind(os: Ptr<ostream>, kind: FeedbackSlotKind) -> Ptr<ostream> {
    print_str(os, FeedbackMetadata::kind2_string(kind))
}

impl FeedbackMetadata {
    pub unsafe fn get_kind(&self, slot: FeedbackSlot) -> FeedbackSlotKind {
        let index = BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::index::<
            { BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::ITEMS_PER_WORD },
        >(0, slot.to_int());
        let data = self.get(index);
        BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::decode(data as u32, slot.to_int())
    }

    pub unsafe fn set_kind(&self, slot: FeedbackSlot, kind: FeedbackSlotKind) {
        let index = BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::index::<
            { BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::ITEMS_PER_WORD },
        >(0, slot.to_int());
        let data = self.get(index);
        let new_data = BitSetComputer::<FeedbackSlotKind, 5, 32, u32>::encode(data as u32, slot.to_int(), kind) as i32;
        self.set(index, new_data);
    }

    pub unsafe fn get_create_closure_parameter_count(&self, index: i32) -> u16 {
        rt::dcheck!(index < self.create_closure_slot_count());
        let offset = Self::HEADER_SIZE
            .wrapping_add(self.word_count().wrapping_mul(INT32_SIZE))
            .wrapping_add(index.wrapping_mul(UINT16_SIZE));
        self.read_field::<u16>(offset as usize)
    }

    pub unsafe fn set_create_closure_parameter_count(&self, index: i32, parameter_count: u16) {
        rt::dcheck!(index < self.create_closure_slot_count());
        let offset = Self::HEADER_SIZE
            .wrapping_add(self.word_count().wrapping_mul(INT32_SIZE))
            .wrapping_add(index.wrapping_mul(UINT16_SIZE));
        self.write_field::<u16>(offset as usize, parameter_count);
    }

    /// If {spec} is null, then it is considered empty.
    pub unsafe fn make_isolate(isolate: Ptr<Isolate>, spec_: Ptr<FeedbackVectorSpec>) -> Handle_2<Self> {
        let factory = isolate.factory();
        let slot_count = spec_.slot_count();
        let create_closure_slot_count = spec_.create_closure_slot_count();
        if slot_count == 0 && create_closure_slot_count == 0 {
            return factory.empty_feedback_metadata();
        }
        let metadata =
            factory.new_feedback_metadata::<Isolate>(slot_count, create_closure_slot_count, AllocationType::Old);
        // Initialize the slots. The raw data section has already been pre-zeroed in
        // new_feedback_metadata.
        for i in 0..slot_count {
            let slot = FeedbackSlot::with_id(i);
            let kind = spec_.get_kind(slot);
            metadata.set_kind(slot, kind);
        }
        for i in 0..create_closure_slot_count {
            let parameter_count = spec_.get_create_closure_parameter_count(i);
            metadata.set_create_closure_parameter_count(i, parameter_count);
        }
        metadata
    }

    pub unsafe fn make_local_isolate(isolate: Ptr<LocalIsolate>, spec_: Ptr<FeedbackVectorSpec>) -> Handle_2<Self> {
        let factory = isolate.factory();
        let slot_count = spec_.slot_count();
        let create_closure_slot_count = spec_.create_closure_slot_count();
        if slot_count == 0 && create_closure_slot_count == 0 {
            return factory.empty_feedback_metadata();
        }
        let metadata =
            factory.new_feedback_metadata::<LocalIsolate>(slot_count, create_closure_slot_count, AllocationType::Old);
        // Initialize the slots. The raw data section has already been pre-zeroed in
        // new_feedback_metadata.
        for i in 0..slot_count {
            let slot = FeedbackSlot::with_id(i);
            let kind = spec_.get_kind(slot);
            metadata.set_kind(slot, kind);
        }
        for i in 0..create_closure_slot_count {
            let parameter_count = spec_.get_create_closure_parameter_count(i);
            metadata.set_create_closure_parameter_count(i, parameter_count);
        }
        metadata
    }
}

rt::forward!(FeedbackMetadata as Make<Isolate>: make(isolate: Ptr<Isolate>, spec_: Ptr<FeedbackVectorSpec>) -> Handle_2<FeedbackMetadata> = Self::make_isolate);
rt::forward!(FeedbackMetadata as Make<LocalIsolate>: make(isolate: Ptr<LocalIsolate>, spec_: Ptr<FeedbackVectorSpec>) -> Handle_2<FeedbackMetadata> = Self::make_local_isolate);

impl FeedbackMetadata {
    pub unsafe fn spec_differs_from(&self, other_spec: Ptr<FeedbackVectorSpec>) -> bool {
        if other_spec.slot_count() != self.slot_count() {
            return true;
        }
        let slots = self.slot_count();
        let mut i: i32 = 0;
        while i < slots {
            let slot = FeedbackSlot::with_id(i);
            let kind = self.get_kind(slot);
            let entry_size = Self::get_slot_size(kind);
            if kind != other_spec.get_kind(slot) {
                return true;
            }
            i = i.wrapping_add(entry_size);
        }
        false
    }

    pub unsafe fn kind2_string(kind: FeedbackSlotKind) -> Ptr<i8> {
        match kind {
            FeedbackSlotKind::Invalid => c"Invalid".p(),
            FeedbackSlotKind::Call => c"Call".p(),
            FeedbackSlotKind::LoadProperty => c"LoadProperty".p(),
            FeedbackSlotKind::LoadGlobalInsideTypeof => c"LoadGlobalInsideTypeof".p(),
            FeedbackSlotKind::LoadGlobalNotInsideTypeof => c"LoadGlobalNotInsideTypeof".p(),
            FeedbackSlotKind::LoadKeyed => c"LoadKeyed".p(),
            FeedbackSlotKind::HasKeyed => c"HasKeyed".p(),
            FeedbackSlotKind::SetNamedSloppy => c"SetNamedSloppy".p(),
            FeedbackSlotKind::SetNamedStrict => c"SetNamedStrict".p(),
            FeedbackSlotKind::DefineNamedOwn => c"DefineNamedOwn".p(),
            FeedbackSlotKind::DefineKeyedOwn => c"DefineKeyedOwn".p(),
            FeedbackSlotKind::StoreGlobalSloppy => c"StoreGlobalSloppy".p(),
            FeedbackSlotKind::StoreGlobalStrict => c"StoreGlobalStrict".p(),
            FeedbackSlotKind::SetKeyedSloppy => c"StoreKeyedSloppy".p(),
            FeedbackSlotKind::SetKeyedStrict => c"StoreKeyedStrict".p(),
            FeedbackSlotKind::StoreInArrayLiteral => c"StoreInArrayLiteral".p(),
            FeedbackSlotKind::BinaryOp => c"BinaryOp".p(),
            FeedbackSlotKind::CompareOp => c"CompareOp".p(),
            FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral => c"DefineKeyedOwnPropertyInLiteral".p(),
            FeedbackSlotKind::Literal => c"Literal".p(),
            FeedbackSlotKind::ForIn => c"ForIn".p(),
            FeedbackSlotKind::InstanceOf => c"InstanceOf".p(),
            FeedbackSlotKind::TypeOf => c"TypeOf".p(),
            FeedbackSlotKind::CloneObject => c"CloneObject".p(),
            FeedbackSlotKind::JumpLoop => c"JumpLoop".p(),
            FeedbackSlotKind::StringAddAndInternalize => c"StringAddAndInternalize".p(),
        }
    }
}

impl FeedbackVector {
    // DCHECK(!is_empty());
    pub unsafe fn get_kind(&self, slot: FeedbackSlot) -> FeedbackSlotKind { self.metadata().get_kind(slot) }

    // DCHECK(!is_empty());
    pub unsafe fn get_kind_with_tag(&self, slot: FeedbackSlot, tag: AcquireLoadTag) -> FeedbackSlotKind {
        self.metadata_with_tag(tag).get_kind(slot)
    }
}

impl ClosureFeedbackCellArray {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        shared: DirectHandle<SharedFunctionInfo>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let int_length = shared.feedback_metadata().create_closure_slot_count();
        if int_length == 0 {
            return DirectHandle::from_handle(isolate.factory().empty_closure_feedback_cell_array());
        }
        rt::dcheck!(int_length >= 0);
        let length = int_length as u32;
        // Pre-allocate the cells s.t. we can initialize `result` without further
        // allocation.
        rt::scoped!(DirectHandleVector<FeedbackCell>, cells = <DirectHandleVector<FeedbackCell>>::new(isolate));
        cells.reserve(length as usize);
        for _ in 0..length {
            cells.push_back(isolate.factory().new_no_closures_cell());
        }
        {
            // To make the JSDispatchTable writable and read-only again for each cell
            // would take longer than all the rest of this function.
            let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Dispatch entries of closures".p()));
            let initial_code = isolate.builtins().code_handle(builtin::CompileLazy);
            for i in 0..length {
                let parameter_count = shared.feedback_metadata().get_create_closure_parameter_count(i as i32);
                HeapObject::allocate_and_install_js_dispatch_handle(
                    *cells.index_mut(i as usize),
                    offset_of!(FeedbackCell, dispatch_handle),
                    isolate,
                    parameter_count,
                    DirectHandle::from_handle(initial_code),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = <TaggedArrayBase<Self, FeedbackCell>>::allocate::<{ Self::MAP_ROOT_INDEX as u16 }>(
            isolate,
            length,
            no_gc.p(),
            allocation,
            AllocationHint::new(),
        );
        for i in 0..length {
            result.set_value(i, (*cells.index_mut(i as usize)).deref(), DEFAULT_MODE);
        }
        DirectHandle::from_handle(result)
    }
}

impl FeedbackVector {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        shared: DirectHandle<SharedFunctionInfo>,
        closure_feedback_cell_array: DirectHandle<ClosureFeedbackCellArray>,
        parent_feedback_cell: DirectHandle<FeedbackCell>,
        is_compiled_scope: Ptr<IsCompiledScope>,
    ) -> Handle_2<Self> {
        rt::dcheck!(is_compiled_scope.is_compiled());
        let factory = isolate.factory();
        let feedback_metadata = <DirectHandle<FeedbackMetadata>>::with_object(shared.feedback_metadata(), isolate);
        let slot_count = feedback_metadata.slot_count();
        let vector = factory.new_feedback_vector(shared, closure_feedback_cell_array, parent_feedback_cell);
        // DCHECK_EQ(vector->length().value(), slot_count);
        // DCHECK_EQ(vector->shared_function_info(), *shared);
        // DCHECK_EQ(vector->invocation_count(), 0);
        // Ensure we can skip the write barrier
        let uninitialized_sentinel = Self::uninitialized_sentinel(isolate);
        // DCHECK_EQ(ReadOnlyRoots(isolate).uninitialized_symbol(), *uninitialized_sentinel);
        let mut i: i32 = 0;
        while i < slot_count {
            let slot = FeedbackSlot::with_id(i);
            let kind = feedback_metadata.get_kind(slot);
            let entry_size = FeedbackMetadata::get_slot_size(kind);
            let extra_value =
                TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged(
                    uninitialized_sentinel.deref(),
                );
            match kind {
                FeedbackSlotKind::LoadGlobalInsideTypeof
                | FeedbackSlotKind::LoadGlobalNotInsideTypeof
                | FeedbackSlotKind::StoreGlobalSloppy
                | FeedbackSlotKind::StoreGlobalStrict => {
                    vector.set(
                        slot,
                        TaggedUnion::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                }
                FeedbackSlotKind::JumpLoop => {
                    vector.set(
                        slot,
                        TaggedUnion::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                    extra_value.assign::<Smi, _>(Smi::zero());
                }
                FeedbackSlotKind::ForIn
                | FeedbackSlotKind::CompareOp
                | FeedbackSlotKind::BinaryOp
                | FeedbackSlotKind::TypeOf => {
                    vector.set(slot, TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::SKIP_WRITE_BARRIER);
                }
                FeedbackSlotKind::Literal => {
                    vector.set(slot, TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::SKIP_WRITE_BARRIER);
                }
                FeedbackSlotKind::Call => {
                    vector.set(
                        slot,
                        TaggedUnion::from_tagged(uninitialized_sentinel.deref()),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                    extra_value.assign::<Smi, _>(Smi::zero());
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
                    vector.set(
                        slot,
                        TaggedUnion::from_tagged(uninitialized_sentinel.deref()),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                }
                FeedbackSlotKind::StringAddAndInternalize => {
                    vector.set(slot, TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::SKIP_WRITE_BARRIER);
                }
                FeedbackSlotKind::Invalid => {
                    unreachable!();
                }
            }
            for j in 1..entry_size {
                vector.set(slot.with_offset(j), extra_value, WriteBarrierMode::SKIP_WRITE_BARRIER);
            }
            i = i.wrapping_add(entry_size);
        }
        if !isolate.is_best_effort_code_coverage() {
            Self::add_to_vectors_for_profiling_tools(isolate, DirectHandle::from_handle(vector));
        }
        parent_feedback_cell.arrow().arrow().arrow().set_value_release_store_tag(
            TaggedUnion::from_tagged(vector.deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        vector
    }

    pub unsafe fn new_for_testing(isolate: Ptr<Isolate>, spec_: Ptr<FeedbackVectorSpec>) -> Handle_2<Self> {
        let metadata = <DirectHandle<FeedbackMetadata>>::from_handle(FeedbackMetadata::make_isolate(isolate, spec_));
        let shared =
            <DirectHandle<SharedFunctionInfo>>::from_handle(isolate.factory().new_shared_function_info_for_builtin(
                MaybeDirectHandle::from_handle::<InternalizedString, _>(isolate.factory().empty_string()),
                builtin::Illegal,
                0,
                DONT_ADAPT,
                FunctionKind::NormalFunction,
            ));
        // Set the raw feedback metadata to circumvent checks that we are not
        // overwriting existing metadata.
        shared.set_raw_outer_scope_info_or_feedback_metadata(
            TaggedUnion::from_tagged(metadata.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let closure_feedback_cell_array = ClosureFeedbackCellArray::make(isolate, shared, AllocationType::Young);
        let parent_cell = isolate.factory().new_no_closures_cell();
        let mut is_compiled_scope = shared.is_compiled_scope_isolate(isolate);
        Self::make(isolate, shared, closure_feedback_cell_array, parent_cell, is_compiled_scope.p())
    }

    pub unsafe fn new_with_one_binary_slot_for_testing(zone: Ptr<Zone>, isolate: Ptr<Isolate>) -> Handle_2<Self> {
        rt::local!(one_slot = FeedbackVectorSpec::construct(zone));
        one_slot.add_binary_op_ic_slot();
        Self::new_for_testing(isolate, one_slot)
    }

    pub unsafe fn new_with_one_compare_slot_for_testing(zone: Ptr<Zone>, isolate: Ptr<Isolate>) -> Handle_2<Self> {
        rt::local!(one_slot = FeedbackVectorSpec::construct(zone));
        one_slot.add_compare_ic_slot();
        Self::new_for_testing(isolate, one_slot)
    }

    pub unsafe fn add_to_vectors_for_profiling_tools(isolate: Ptr<Isolate>, vector: DirectHandle<Self>) {
        rt::dcheck!(!isolate.is_best_effort_code_coverage());
        if !vector.shared_function_info().is_subject_to_debugging() {
            return;
        }
        let mut list = <DirectHandle<ArrayList>>::from_handle(cast::<ArrayList, Object, _, Handle_2<ArrayList>>(
            isolate.factory().feedback_vectors_for_profiling_tools(),
        ));
        list = ArrayList::add_object(
            isolate,
            list,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_feedback_vector(vector),
            AllocationType::Young,
        );
        isolate.set_feedback_vectors_for_profiling_tools(TaggedObject::from_tagged_impl(list.deref().base.base));
    }

    pub unsafe fn set_tiering_in_progress(&self, in_progress: bool) {
        self.set_flags(self.flags().with_tiering_in_progress(in_progress));
    }

    pub unsafe fn set_optimized_osr_code(&self, isolate: Ptr<Isolate>, slot: FeedbackSlot, code: Tagged<Code>) {
        // DCHECK(code_kind_is_optimized_js_function(code->kind()));
        rt::dcheck!(!slot.is_invalid());
        // The synchronization mechanism to use here depends on the slot size:
        rt::dcheck!(matches!(self.get_kind(slot), FeedbackSlotKind::JumpLoop));
        rt::dcheck!(FeedbackMetadata::get_slot_size(FeedbackSlotKind::JumpLoop) > 1);
        let current = self.get_optimized_osr_code(isolate, Handle_2::new(), slot);
        if current.to_bool() && current.value_mut().kind() as u8 > code.kind() as u8 {
            return;
        }
        let _mutex_guard = rt::scoped(MutexGuard::new(isolate.feedback_vector_access()));
        self.set(
            slot,
            TaggedUnion::from_tagged_weak(make_weak(code.wrapper())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.set_maybe_has_optimized_osr_code(true, code.kind());
    }

    pub unsafe fn osr_tiering_in_progress(&self) -> bool { self.flags().osr_tiering_in_progress() }

    pub unsafe fn set_osr_tiering_in_progress(&self, osr_in_progress: bool) {
        self.set_flags(self.flags().with_osr_tiering_in_progress(osr_in_progress));
    }

    pub unsafe fn clear_slots_with_behavior(&self, isolate: Ptr<Isolate>, behavior: ClearBehavior) -> bool {
        if !self.shared_function_info().has_feedback_metadata() {
            return false;
        }
        let uninitialized_sentinel = TaggedUnion::<
            MaybeObject,
            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
        >::from_tagged(Self::raw_uninitialized_sentinel(isolate));
        let mut feedback_updated = false;
        let no_gc = DisallowGarbageCollection::new();
        let iter = FeedbackMetadataIterator::new_tagged(self.metadata(), no_gc);
        while iter.has_next() {
            let slot = iter.next();
            let obj = self.get(slot);
            if obj.ne(uninitialized_sentinel.base) {
                rt::local!(nexus = FeedbackNexus::construct_tagged(isolate, Tagged::from_ptr(self.p()), slot));
                feedback_updated |= nexus.clear(behavior);
            }
        }
        feedback_updated
    }
}

impl NexusConfig {
    pub unsafe fn new_handle_maybe_object(
        &self,
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> MaybeObjectHandle {
        if matches!(self.mode(), NexusConfigMode::MainThread) {
            return maybe_handles::handle(object, self.isolate);
        }
        rt::dcheck!(matches!(self.mode(), NexusConfigMode::BackgroundThread));
        maybe_handles::handle_local_heap(object, self.local_heap)
    }

    pub unsafe fn set_feedback_pair(
        &self,
        vector: Tagged<FeedbackVector>,
        start_slot: FeedbackSlot,
        feedback: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
        feedback_extra: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode_extra: WriteBarrierMode,
    ) {
        check!(self.can_write(), c"can_write()");
        check_gt_2!(
            *Ptr::to(&mut vector.length()).value_move(),
            start_slot.with_offset(1).to_int(),
            c"vector->length().value() > start_slot.WithOffset(1).ToInt()"
        );
        // This function (and locking the feedback_vector_access mutex) only makes
        // sense for slots longer than 1.
        // DCHECK_NE(FeedbackSlotKind::kInvalid, vector->get_kind(start_slot));
        // DCHECK_GE(FeedbackMetadata::get_slot_size(vector->get_kind(start_slot)), 2);
        let _mutex_guard = rt::scoped(MutexGuard::new(self.isolate().feedback_vector_access()));
        vector.set(start_slot, feedback, mode);
        vector.set(start_slot.with_offset(1), feedback_extra, mode_extra);
    }

    /// Writes only the extra slot, leaving the main slot as it is. Like
    /// set_feedback_pair, this takes the feedback_vector_access mutex, which is what
    /// readers of the slot group rely on.
    pub unsafe fn set_feedback_extra(
        &self,
        vector: Tagged<FeedbackVector>,
        start_slot: FeedbackSlot,
        feedback_extra: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode_extra: WriteBarrierMode,
    ) {
        check!(self.can_write(), c"can_write()");
        check_gt_2!(
            *Ptr::to(&mut vector.length()).value_move(),
            start_slot.with_offset(1).to_int(),
            c"vector->length().value() > start_slot.WithOffset(1).ToInt()"
        );
        // This function (and locking the feedback_vector_access mutex) only makes
        // sense for slots longer than 1.
        // DCHECK_NE(FeedbackSlotKind::kInvalid, vector->get_kind(start_slot));
        // DCHECK_GE(FeedbackMetadata::get_slot_size(vector->get_kind(start_slot)), 2);
        let _mutex_guard = rt::scoped(MutexGuard::new(self.isolate().feedback_vector_access()));
        vector.set(start_slot.with_offset(1), feedback_extra, mode_extra);
    }

    pub unsafe fn get_feedback_pair(&self, vector: Tagged<FeedbackVector>, slot: FeedbackSlot) -> PairMaybeObject {
        // This function (and locking the feedback_vector_access mutex) only makes
        // sense for slots longer than 1.
        // DCHECK_NE(FeedbackSlotKind::kInvalid, vector->get_kind(slot, ACQUIRE_LOAD));
        // DCHECK_GE(FeedbackMetadata::get_slot_size(vector->get_kind(slot, ACQUIRE_LOAD)), 2);
        rt::object!(
            guard = MutexGuardIf::construct(
                self.isolate().feedback_vector_access(),
                matches!(self.mode(), NexusConfigMode::BackgroundThread)
            )
        );
        let feedback = vector.get(slot);
        let feedback_extra = vector.get(slot.with_offset(1));
        make_pair::<
            Ptr<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>,
            Ptr<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>,
            _,
            _,
            _,
            _,
        >(feedback, feedback_extra)
    }
}

impl FeedbackNexus {
    /// For use on the main thread. A null {vector} is accepted as well.
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, vector: Handle_2<FeedbackVector>, slot: FeedbackSlot) {
        self.m().vector_handle = vector;
        self.m().vector = <Tagged<FeedbackVector>>::new();
        self.m().slot = slot;
        self.m().feedback_cache =
            optional::<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>::new();
        self.m().config = NexusConfig::from_main_thread(isolate);
        self.m().kind = if vector.base.is_null() { FeedbackSlotKind::Invalid } else { vector.get_kind(slot) };
    }

    pub unsafe fn construct_tagged(&self, isolate: Ptr<Isolate>, vector: Tagged<FeedbackVector>, slot: FeedbackSlot) {
        self.m().vector_handle = Handle_2::<FeedbackVector>::new();
        self.m().vector = vector;
        self.m().slot = slot;
        self.m().feedback_cache =
            optional::<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>::new();
        self.m().config = NexusConfig::from_main_thread(isolate);
        self.m().kind = if vector.base.is_null() { FeedbackSlotKind::Invalid } else { vector.get_kind(slot) };
    }

    /// For use on the main or background thread as configured by {config}.
    /// {vector} must be valid.
    pub unsafe fn construct_with_vector(
        &self,
        vector: Handle_2<FeedbackVector>,
        slot: FeedbackSlot,
        config: Ptr<NexusConfig>,
    ) {
        self.m().vector_handle = vector;
        self.m().vector = <Tagged<FeedbackVector>>::new();
        self.m().slot = slot;
        self.m().kind = vector.get_kind_with_tag(slot, ACQUIRE_LOAD);
        self.m().feedback_cache =
            optional::<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>::new();
        self.m().config = *config;
    }

    /// Create an array. The caller must install it in a feedback vector slot.
    pub unsafe fn create_array_of_size(&self, length: u32) -> DirectHandle<WeakFixedArray> {
        rt::dcheck!(self.config().can_write());
        let array = <DirectHandle<WeakFixedArray>>::from_handle(
            self.config().isolate().factory().new_weak_fixed_array(length, AllocationType::Young),
        );
        array
    }

    pub unsafe fn configure_uninitialized(&self) {
        match self.kind() {
            FeedbackSlotKind::StoreGlobalSloppy
            | FeedbackSlotKind::StoreGlobalStrict
            | FeedbackSlotKind::LoadGlobalNotInsideTypeof
            | FeedbackSlotKind::LoadGlobalInsideTypeof => {
                self.set_feedback_with_feedback_extra_maybe_object::<ClearedWeakValue, _>(
                    CLEARED_WEAK_VALUE,
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                    self.uninitialized_sentinel(),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            FeedbackSlotKind::CloneObject | FeedbackSlotKind::Call => {
                self.set_feedback_with_feedback_extra_maybe_object_2::<Smi, _>(
                    self.uninitialized_sentinel(),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                    Smi::zero(),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            FeedbackSlotKind::InstanceOf => {
                self.set_feedback_maybe_object(self.uninitialized_sentinel(), WriteBarrierMode::SKIP_WRITE_BARRIER);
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
                self.set_feedback_with_feedback_extra_maybe_object_maybe_object(
                    self.uninitialized_sentinel(),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                    self.uninitialized_sentinel(),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            FeedbackSlotKind::JumpLoop => {
                self.set_feedback_with_feedback_extra::<ClearedWeakValue, Smi, _, _>(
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
    pub unsafe fn clear(&self, behavior: ClearBehavior) -> bool {
        let mut feedback_updated = false;
        match self.kind() {
            FeedbackSlotKind::CompareOp
            | FeedbackSlotKind::ForIn
            | FeedbackSlotKind::BinaryOp
            | FeedbackSlotKind::TypeOf => {
                if matches!(behavior, ClearBehavior::Default) {
                    // We don't clear these, either.
                } else if !self.is_cleared() {
                    rt::dcheck!(matches!(behavior, ClearBehavior::ClearAll));
                    self.set_feedback_smi(Smi::zero(), WriteBarrierMode::SKIP_WRITE_BARRIER);
                    feedback_updated = true;
                }
            }
            FeedbackSlotKind::Literal => {
                if !self.is_cleared() {
                    self.set_feedback_smi(Smi::zero(), WriteBarrierMode::SKIP_WRITE_BARRIER);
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
                if !self.is_cleared() {
                    self.configure_uninitialized();
                    feedback_updated = true;
                }
            }
            FeedbackSlotKind::StringAddAndInternalize => {
                if matches!(behavior, ClearBehavior::Default) {
                    // We don't clear these, either.
                } else if !self.is_cleared() {
                    rt::dcheck!(matches!(behavior, ClearBehavior::ClearAll));
                    self.set_feedback_with_feedback_extra_maybe_object::<Smi, _>(
                        Smi::zero(),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                        self.uninitialized_sentinel(),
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
    pub unsafe fn configure_megamorphic(&self) -> bool {
        let sentinel = self.megamorphic_sentinel();
        if self.get_feedback().ne(sentinel.base) {
            self.set_feedback_with_feedback_extra_maybe_object_2::<ClearedWeakValue, _>(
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
        &self,
        maps: DirectHandle<WeakHomomorphicFixedArray>,
        handler: Ptr<MaybeObjectDirectHandle>,
    ) {
        self.set_feedback_with_feedback_extra_maybe_object::<WeakHomomorphicFixedArray, _>(
            maps.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            (*handler).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn configure_mega_dom(&self, handler: Ptr<MaybeObjectDirectHandle>) {
        let sentinel = self.mega_dom_sentinel();
        self.set_feedback_with_feedback_extra_maybe_object_maybe_object(
            sentinel,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            (*handler).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn configure_megamorphic_with_property_type(&self, property_type: IcCheckType) -> bool {
        let sentinel = self.megamorphic_sentinel();
        let maybe_extra =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Smi::from_int(property_type as i32),
            );
        let feedback = self.get_feedback_pair();
        let update_required = feedback.first.ne(sentinel.base) || feedback.second.ne(maybe_extra.base);
        if update_required {
            self.set_feedback_with_feedback_extra_maybe_object_maybe_object(
                sentinel,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
                maybe_extra,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        update_required
    }

    /// For map-based ICs (load, keyed-load, store, keyed-store).
    pub unsafe fn get_first_map(&self) -> Tagged<Map> {
        rt::local!(it = FeedbackIterator::construct(self.p()));
        if !it.done() {
            return it.map();
        }
        Tagged::new()
    }

    pub unsafe fn ic_state(&self) -> InlineCacheState {
        let PairMaybeObject { first: feedback, second: extra } = self.get_feedback_pair();
        match self.kind() {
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
                rt::dcheck!(feedback.base.is_weak_or_cleared_weak());
                if !feedback.is_cleared_weak() || extra.ne(self.uninitialized_sentinel().base) {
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
                if feedback.eq(self.uninitialized_sentinel().base) {
                    return InlineCacheState::UNINITIALIZED;
                }
                if feedback.eq(self.megamorphic_sentinel().base) {
                    return InlineCacheState::MEGAMORPHIC;
                }
                if feedback.eq(self.mega_dom_sentinel().base) {
                    rt::dcheck!(is_load_ic_kind(self.kind()));
                    return InlineCacheState::MEGADOM;
                }
                if feedback.is_weak_or_cleared_weak() {
                    // Don't check if the map is cleared.
                    return InlineCacheState::MONOMORPHIC;
                }
                let mut heap_object = TaggedHeapObject::new();
                if feedback.get_heap_object_if_strong_weak(heap_object.p()) {
                    if is_weak_fixed_array_heap_object(heap_object) {
                        // Determine state purely by our structure, don't check if the maps
                        // are cleared.
                        return InlineCacheState::POLYMORPHIC;
                    }
                    if is_weak_homomorphic_fixed_array_heap_object(heap_object) {
                        return InlineCacheState::HOMOMORPHIC;
                    }
                    if is_name_heap_object(heap_object) {
                        rt::dcheck!(
                            is_keyed_load_ic_kind(self.kind())
                                || is_keyed_store_ic_kind(self.kind())
                                || is_keyed_has_ic_kind(self.kind())
                                || is_define_keyed_own_ic_kind(self.kind())
                        );
                        let extra_object = TaggedObject::from_tagged_impl(extra.get_heap_object_assume_strong().base);
                        let extra_array = cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(extra_object);
                        return if *Ptr::to(&mut extra_array.ulength()).value_move() > 2 {
                            InlineCacheState::POLYMORPHIC
                        } else {
                            InlineCacheState::MONOMORPHIC
                        };
                    }
                }
                // TODO(1393773): Remove once the issue is solved.
                let vector_ptr = self.vector().base.base.ptr();
                // Include part of the feedback vector containing the slot.
                self.config.isolate().push_params_and_die(
                    c"unexpected feedback vector IC state".p(),
                    Ptr::new(feedback.ptr() as *mut rt::c_void),
                    Ptr::new(extra.ptr() as *mut rt::c_void),
                    Ptr::new(vector_ptr as *mut rt::c_void),
                    Ptr::new(self.slot.to_int() as usize as *mut rt::c_void),
                    Ptr::new(self.kind() as usize as *mut rt::c_void),
                    Ptr::new(
                        vector_ptr.wrapping_add(FeedbackVector::offset_of_element_at(self.slot.to_int()) as usize)
                            as *mut rt::c_void,
                    ),
                )
            }
            FeedbackSlotKind::Call => {
                let mut heap_object = TaggedHeapObject::new();
                if feedback.eq(self.megamorphic_sentinel().base) {
                    return InlineCacheState::GENERIC;
                } else if feedback.is_weak_or_cleared_weak() {
                    if feedback.get_heap_object_if_weak_weak(heap_object.p()) {
                        if is_feedback_cell_heap_object(heap_object) {
                            return InlineCacheState::POLYMORPHIC;
                        }
                        check!(
                            is_js_function_heap_object(heap_object) || is_js_bound_function_heap_object(heap_object),
                            c"IsJSFunction(heap_object) || IsJSBoundFunction(heap_object)"
                        );
                    }
                    return InlineCacheState::MONOMORPHIC;
                } else if feedback.get_heap_object_if_strong_weak(heap_object.p())
                    && is_allocation_site_heap_object(heap_object)
                {
                    return InlineCacheState::MONOMORPHIC;
                }
                let _cmp = cmp_eq_impl_lhs_maybe_object(feedback, self.uninitialized_sentinel());
                rt::check!(_cmp, v8_fatal, c"feedback == UninitializedSentinel()");
                InlineCacheState::UNINITIALIZED
            }
            FeedbackSlotKind::BinaryOp | FeedbackSlotKind::StringAddAndInternalize => {
                let hint = self.get_binary_operation_feedback();
                if matches!(hint, BinaryOperationHint::None) {
                    return InlineCacheState::UNINITIALIZED;
                } else if matches!(hint, BinaryOperationHint::Any) {
                    return InlineCacheState::GENERIC;
                }
                InlineCacheState::MONOMORPHIC
            }
            FeedbackSlotKind::CompareOp => {
                let hint = self.get_compare_operation_feedback();
                if matches!(hint, CompareOperationHint::None) {
                    return InlineCacheState::UNINITIALIZED;
                } else if matches!(hint, CompareOperationHint::Any) {
                    return InlineCacheState::GENERIC;
                }
                InlineCacheState::MONOMORPHIC
            }
            FeedbackSlotKind::ForIn => {
                let hint = self.get_for_in_feedback();
                if matches!(hint, ForInHint::None) {
                    return InlineCacheState::UNINITIALIZED;
                } else if matches!(hint, ForInHint::Any) {
                    return InlineCacheState::GENERIC;
                }
                InlineCacheState::MONOMORPHIC
            }
            FeedbackSlotKind::TypeOf => {
                if feedback.eq_strong(Smi::zero().base) {
                    InlineCacheState::UNINITIALIZED
                } else if feedback.eq_strong(Smi::from_int(TypeOfFeedback::ANY as i32).base) {
                    InlineCacheState::MEGAMORPHIC
                } else if count_population_u32(feedback.to_smi().value() as u32) == 1 {
                    InlineCacheState::MONOMORPHIC
                } else {
                    InlineCacheState::POLYMORPHIC
                }
            }
            FeedbackSlotKind::InstanceOf => {
                if feedback.eq(self.uninitialized_sentinel().base) {
                    return InlineCacheState::UNINITIALIZED;
                } else if feedback.eq(self.megamorphic_sentinel().base) {
                    return InlineCacheState::MEGAMORPHIC;
                }
                InlineCacheState::MONOMORPHIC
            }
            FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral => {
                if feedback.eq(self.uninitialized_sentinel().base) {
                    return InlineCacheState::UNINITIALIZED;
                } else if feedback.is_weak_or_cleared_weak() {
                    // Don't check if the map is cleared.
                    return InlineCacheState::MONOMORPHIC;
                }
                InlineCacheState::MEGAMORPHIC
            }
            FeedbackSlotKind::CloneObject => {
                if feedback.eq(self.uninitialized_sentinel().base) {
                    return InlineCacheState::UNINITIALIZED;
                }
                if feedback.eq(self.megamorphic_sentinel().base) {
                    return InlineCacheState::MEGAMORPHIC;
                }
                if feedback.is_weak_or_cleared_weak() {
                    return InlineCacheState::MONOMORPHIC;
                }
                // DCHECK(is_weak_fixed_array(feedback.get_heap_object_assume_strong()));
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
            let handler = feedback_extra.to_smi().value();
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
            if feedback_extra.get_heap_object_if_strong_weak(heap_object.p()) {
                if is_data_handler_heap_object(heap_object) {
                    let handler = cast::<DataHandler, HeapObject, _, Tagged<DataHandler>>(heap_object);
                    let smi_handler = handler.smi_handler();
                    if is_smi_object(smi_handler.base) {
                        let value = smi_handler.to_smi().value();
                        if value as u32
                            == <BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::ConstantFromPrototype)
                        {
                            return builtin::LoadICConstantFromPrototypeBaseline;
                        }
                    }
                } else if is_code_heap_object(heap_object) {
                    let handler = unchecked_cast_heap_object::<Tagged<Code>>(heap_object);
                    if handler.builtin_id() == builtin::LoadIC_StringLength {
                        return builtin::LoadICStringLengthBaseline;
                    }
                }
            }
        }
        // ICs that are not specialized for a specific handler are considered generic.
        builtin::LoadICGenericBaseline
    }

    // DCHECK_EQ(kind(), FeedbackSlotKind::LoadProperty);
    pub unsafe fn ic_handler(&self) -> Builtin {
        Self::ic_handler_with_feedback_extra(self.get_feedback_extra(), self.kind())
    }

    /// For Global Load and Store ICs.
    pub unsafe fn configure_property_cell_mode(&self, cell: DirectHandle<PropertyCell>) {
        // DCHECK(IsGlobalICKind(kind()));
        self.set_feedback_with_feedback_extra_maybe_object::<Weak<PropertyCell>, _>(
            make_weak(cell.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            self.uninitialized_sentinel(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    /// Returns false if given combination of indices is not allowed.
    pub unsafe fn configure_lexical_var_mode(
        &self,
        script_context_index: u32,
        context_slot_index: i32,
        immutable: bool,
    ) -> bool {
        // DCHECK(IsGlobalICKind(kind()));
        rt::dcheck!(0 <= context_slot_index);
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
        self.set_feedback_with_feedback_extra_maybe_object::<Smi, _>(
            Smi::from31_bit_pattern(config),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            self.uninitialized_sentinel(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        true
    }

    pub unsafe fn configure_handler_mode(&self, handler: Ptr<MaybeObjectDirectHandle>) {
        // DCHECK(IsGlobalICKind(kind()));
        // DCHECK(IC::is_handler(*handler));
        self.set_feedback_with_feedback_extra_maybe_object::<ClearedWeakValue, _>(
            CLEARED_WEAK_VALUE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            (*handler).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn configure_clone_object(&self, source_map: DirectHandle<Map>, handler_handle: Ptr<MaybeObjectHandle>) {
        // TODO(olivf): Introduce a CloneHandler to deal with all the logic of this
        // state machine which is now spread between runtime_clone_object_ic_miss and
        // this method.
        let handler_handle = *handler_handle;
        let get_handler =
            move || -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
                if is_smi(handler_handle.deref().base) {
                    return handler_handle.deref();
                }
                TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object_reference(cast::<HeapObjectReference, MaybeObject, _, _>(handler_handle.deref())))
            };
        rt::dcheck!(self.config().can_write());
        let isolate = self.config().isolate();
        let mut feedback = <DirectHandle<HeapObject>>::new();
        let maybe_feedback = self.get_feedback();
        if maybe_feedback.is_strong_or_weak() {
            feedback = direct_handle_tagged::<HeapObject, _, Handle_2<HeapObject>>(
                maybe_feedback.get_heap_object_weak(),
                isolate,
            );
            // DCHECK(maybe_feedback.IsCleared());
        }
        match self.ic_state() {
            InlineCacheState::UNINITIALIZED => {
                // Cache the first map seen which meets the fast case requirements.
                self.set_feedback_with_feedback_extra_maybe_object::<Weak<Map>, _>(
                    make_weak(source_map.deref()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    get_handler(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            InlineCacheState::MONOMORPHIC => {
                if feedback.is_null()
                    || feedback.is_identical_to_direct_handle(source_map)
                    || cast::<Map, HeapObject, _, Tagged<Map>>(feedback.deref_heap_object()).is_deprecated()
                {
                    self.set_feedback_with_feedback_extra_maybe_object::<Weak<Map>, _>(
                        make_weak(source_map.deref()),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        get_handler(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // Transition to POLYMORPHIC.
                    let mut array = self.create_array_of_size(2 * Self::CLONE_OBJECT_POLYMORPHIC_ENTRY_SIZE);
                    let raw_array = array.deref();
                    raw_array.set_value(0, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object(feedback.deref_heap_object())), DEFAULT_MODE);
                    raw_array.set_value(1, self.get_feedback_extra(), DEFAULT_MODE);
                    raw_array.set_value(2, TaggedUnion::from_tagged_weak(make_weak(source_map.deref())), DEFAULT_MODE);
                    raw_array.set_value(3, get_handler(), DEFAULT_MODE);
                    self.set_feedback_with_feedback_extra::<WeakFixedArray, ClearedWeakValue, _, _>(
                        raw_array,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        CLEARED_WEAK_VALUE,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
            InlineCacheState::POLYMORPHIC => 'switch: {
                let max_elements = (V8_FLAGS.max_valid_polymorphic_map_count.to_value() as u32)
                    .wrapping_mul(Self::CLONE_OBJECT_POLYMORPHIC_ENTRY_SIZE);
                let mut array = cast::<WeakFixedArray, HeapObject, _, DirectHandle<WeakFixedArray>>(feedback);
                let array_len = *Ptr::to(&mut array.ulength()).value_move();
                let mut i: u32 = 0;
                while i < array_len {
                    let feedback_map = array.get(i);
                    if feedback_map.is_cleared_weak() {
                        break;
                    }
                    let cached_map = <DirectHandle<Map>>::with_object(
                        cast::<Map, HeapObject, _, Tagged<Map>>(feedback_map.get_heap_object_weak()),
                        isolate,
                    );
                    if cached_map.is_identical_to_direct_handle(source_map) || cached_map.is_deprecated() {
                        break;
                    }
                    i = i.wrapping_add(Self::CLONE_OBJECT_POLYMORPHIC_ENTRY_SIZE);
                }
                if i >= array_len {
                    if i == max_elements {
                        // Transition to MEGAMORPHIC.
                        let sentinel = self.megamorphic_sentinel();
                        self.set_feedback_with_feedback_extra_maybe_object_2::<ClearedWeakValue, _>(
                            sentinel,
                            WriteBarrierMode::SKIP_WRITE_BARRIER,
                            CLEARED_WEAK_VALUE,
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                        break 'switch;
                    }
                    // Grow polymorphic feedback array.
                    let new_array =
                        self.create_array_of_size(array_len.wrapping_add(Self::CLONE_OBJECT_POLYMORPHIC_ENTRY_SIZE));
                    for j in 0..array_len {
                        new_array.set_value(j, array.get(j), DEFAULT_MODE);
                    }
                    self.set_feedback_with_feedback_extra::<WeakFixedArray, ClearedWeakValue, _, _>(
                        new_array.deref(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        CLEARED_WEAK_VALUE,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    array = new_array;
                }
                array.set_value(i, TaggedUnion::from_tagged_weak(make_weak(source_map.deref())), DEFAULT_MODE);
                array.set_value(i.wrapping_add(1), get_handler(), DEFAULT_MODE);
            }
            _ => {
                unreachable!();
            }
        }
    }

    /// For StringAddAndInternalize ICs.
    pub unsafe fn configure_string_add_internalize_cache(&self, cache: Tagged<SimpleNameDictionary>) {
        rt::dcheck!(matches!(self.kind(), FeedbackSlotKind::StringAddAndInternalize));
        // The cache is stored in the extra slot; the binary operation hint in the
        // main slot is left as it is.
        self.set_feedback_extra::<SimpleNameDictionary, _>(cache, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// For Call ICs.
    pub unsafe fn get_call_count(&self) -> i32 {
        rt::dcheck!(is_call_ic_kind(self.kind()));
        let call_count = cast::<Object, MaybeObject, _, TaggedObject>(self.get_feedback_extra());
        check!(is_smi_object(call_count), c"IsSmi(call_count)");
        let value = Smi::to_int(call_count) as u32;
        BitField::<u32, 3, 29, u32>::decode::<{ BIT_FIELD_MASK_3 }, { BIT_FIELD_SHIFT_3 }>(value) as i32
    }

    pub unsafe fn set_speculation_mode(&self, mode: SpeculationMode) {
        rt::dcheck!(is_call_ic_kind(self.kind()) || matches!(self.kind(), FeedbackSlotKind::JumpLoop));
        let call_count = cast::<Object, MaybeObject, _, TaggedObject>(self.get_feedback_extra());
        check!(is_smi_object(call_count), c"IsSmi(call_count)");
        let mut count = Smi::to_int(call_count) as u32;
        count = <BitField<SpeculationMode, 0, 2>>::update::<
            { <BitField<SpeculationMode, 0, 2>>::MASK_SPECULATION_MODE },
            0,
            { BIT_FIELD_SHIFT_0 },
        >(count, mode);
        self.set_feedback_extra::<Smi, _>(Smi::from_int(count as i32), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    pub unsafe fn next_speculation_mode(&self, mode: SpeculationMode) {
        let cur = self.get_speculation_mode();
        if matches!(cur, SpeculationMode::AllowSpeculation) {
            self.set_speculation_mode(mode);
        } else {
            self.set_speculation_mode(SpeculationMode::DisallowSpeculation);
        }
    }

    pub unsafe fn get_speculation_mode(&self) -> SpeculationMode {
        rt::dcheck!(is_call_ic_kind(self.kind()) || matches!(self.kind(), FeedbackSlotKind::JumpLoop));
        let call_count = cast::<Object, MaybeObject, _, TaggedObject>(self.get_feedback_extra());
        check!(is_smi_object(call_count), c"IsSmi(call_count)");
        let value = Smi::to_int(call_count) as u32;
        <BitField<SpeculationMode, 0, 2>>::decode::<
            { <BitField<SpeculationMode, 0, 2>>::MASK_SPECULATION_MODE },
            { BIT_FIELD_SHIFT_0 },
        >(value)
    }

    /// For JumpLoop.
    pub unsafe fn get_optimized_osr_code(&self, isolate: IsolateForSandbox) -> optional_3<Tagged<Code>> {
        rt::dcheck!(matches!(self.kind(), FeedbackSlotKind::JumpLoop));
        let maybe_code = self.get_feedback();
        let mut heap_object = TaggedHeapObject::new();
        if maybe_code.get_heap_object_if_weak_weak(heap_object.p()) {
            let code_wrapper = cast::<CodeWrapper, HeapObject, _, Tagged<CodeWrapper>>(heap_object);
            let code = code_wrapper.code_with_tag(isolate, ACQUIRE_LOAD);
            if !code.marked_for_deoptimization() {
                return optional_3::from_value(code);
            }
        }
        optional_3::new()
    }

    pub unsafe fn get_call_feedback_content(&self) -> CallFeedbackContent {
        rt::dcheck!(is_call_ic_kind(self.kind()));
        let call_count = cast::<Object, MaybeObject, _, TaggedObject>(self.get_feedback_extra());
        check!(is_smi_object(call_count), c"IsSmi(call_count)");
        let value = Smi::to_int(call_count) as u32;
        <BitField<CallFeedbackContent, 2, 1>>::decode(value)
    }

    /// Compute the call frequency based on the call count and the invocation
    /// count (taken from the type feedback vector).
    pub unsafe fn compute_call_frequency(&self) -> f32 {
        rt::dcheck!(is_call_ic_kind(self.kind()));
        let invocation_count = self.vector().invocation_count_with_relaxed_load_tag(RELAXED_LOAD) as f64;
        let call_count = self.get_call_count() as f64;
        if invocation_count == 0.0 {
            // Prevent division by 0.
            return 0.0;
        }
        (call_count / invocation_count) as f32
    }

    pub unsafe fn configure_monomorphic(
        &self,
        name: DirectHandle<Name>,
        receiver_map: DirectHandle<Map>,
        handler: Ptr<MaybeObjectDirectHandle>,
    ) {
        // DCHECK(handler.is_null() || IC::is_handler(*handler));
        if matches!(self.kind(), FeedbackSlotKind::DefineKeyedOwnPropertyInLiteral) {
            self.set_feedback_with_feedback_extra::<Weak<Map>, Name, _, _>(
                make_weak(receiver_map.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                name.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if name.is_null() {
            self.set_feedback_with_feedback_extra_maybe_object::<Weak<Map>, _>(
                make_weak(receiver_map.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                (*handler).deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            let array = self.create_array_of_size(2);
            array.set_value(0, TaggedUnion::from_tagged_weak(make_weak(receiver_map.deref())), DEFAULT_MODE);
            array.set_value(1, (*handler).deref(), DEFAULT_MODE);
            self.set_feedback_with_feedback_extra::<Name, WeakFixedArray, _, _>(
                name.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                array.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn configure_polymorphic(&self, name: DirectHandle<Name>, maps_and_handlers: Ptr<MapsAndHandlers>) {
        let receiver_count = maps_and_handlers.size() as u32;
        rt::dcheck!(receiver_count > 1);
        let array = self.create_array_of_size(receiver_count.wrapping_mul(2));
        let mut insert_at_idx: u32 = 0;
        for current in 0..receiver_count {
            let pair { first: map, second: handler } = maps_and_handlers.index(current as usize);
            if map.is_deprecated() {
                continue;
            }
            array.set_value(insert_at_idx, TaggedUnion::from_tagged_weak(make_weak(map.deref())), DEFAULT_MODE);
            insert_at_idx = insert_at_idx.wrapping_add(1);
            // DCHECK(IC::is_handler(*handler));
            array.set_value(insert_at_idx, handler.deref(), DEFAULT_MODE);
            insert_at_idx = insert_at_idx.wrapping_add(1);
        }
        for current in 0..receiver_count {
            let pair { first: map, second: handler } = maps_and_handlers.index(current as usize);
            if !map.is_deprecated() {
                continue;
            }
            array.set_value(insert_at_idx, TaggedUnion::from_tagged_weak(make_weak(map.deref())), DEFAULT_MODE);
            insert_at_idx = insert_at_idx.wrapping_add(1);
            // DCHECK(IC::is_handler(*handler));
            array.set_value(insert_at_idx, handler.deref(), DEFAULT_MODE);
            insert_at_idx = insert_at_idx.wrapping_add(1);
        }
        if name.is_null() {
            self.set_feedback_with_feedback_extra_maybe_object::<WeakFixedArray, _>(
                array.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                self.uninitialized_sentinel(),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            self.set_feedback_with_feedback_extra::<Name, WeakFixedArray, _, _>(
                name.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                array.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn extract_maps(&self, maps: Ptr<MapHandles>) -> i32 {
        let mut found: i32 = 0;
        {
            rt::local!(it = FeedbackIterator::construct(self.p()));
            while !it.done() {
                maps.push_back(<DirectHandle<Map>>::from_handle(self.config().new_handle(it.map())));
                found = found.wrapping_add(1);
                it.advance();
            }
        }
        found
    }

    pub unsafe fn extract_mega_dom_handler(&self) -> MaybeObjectHandle {
        rt::dcheck!(matches!(self.ic_state(), InlineCacheState::MEGADOM));
        let pair = self.get_feedback_pair();
        let maybe_handler = pair.second;
        if !maybe_handler.is_cleared_weak() {
            let handler = self.config().new_handle_maybe_object(maybe_handler);
            return handler;
        }
        MaybeObjectHandle::new()
    }

    pub unsafe fn extract_homomorphic_handler(&self) -> MaybeObjectDirectHandle {
        rt::dcheck!(matches!(self.ic_state(), InlineCacheState::HOMOMORPHIC));
        let pair = self.get_feedback_pair();
        let maybe_handler = pair.second;
        if !maybe_handler.is_cleared_weak() {
            let handler =
                MaybeObjectDirectHandle::from_maybe_object_handle(self.config().new_handle_maybe_object(maybe_handler));
            return handler;
        }
        MaybeObjectDirectHandle::new()
    }

    pub unsafe fn extract_maps_and_handlers(
        &self,
        maps_and_handlers: Ptr<MapsAndHandlers>,
        map_handler: Ptr<function_2<*mut Handle_2<Map>, MaybeHandle<Map>>>,
    ) -> i32 {
        rt::dcheck!(!is_define_keyed_own_property_in_literal_kind(self.kind()));
        let mut found: i32 = 0;
        {
            rt::local!(it = FeedbackIterator::construct(self.p()));
            while !it.done() {
                'next: {
                    let mut map = self.config().new_handle(it.map());
                    let maybe_handler = it.handler();
                    if !maybe_handler.is_cleared_weak() {
                        // DCHECK(IC::is_handler(maybe_handler));
                        let handler = self.config().new_handle_maybe_object(maybe_handler);
                        if map_handler.to_bool() && !map_handler.call(map).to_handle(map.p()) {
                            break 'next;
                        }
                        maps_and_handlers.emplace_back(
                            DirectHandle::from_handle(map),
                            MaybeObjectDirectHandle::from_maybe_object_handle(handler),
                        );
                        found = found.wrapping_add(1);
                    }
                }
                it.advance();
            }
        }
        found
    }

    pub unsafe fn find_handler_for_map(&self, map: DirectHandle<Map>) -> MaybeObjectDirectHandle {
        rt::dcheck!(!is_store_in_array_literal_ic_kind(self.kind()));
        {
            rt::local!(it = FeedbackIterator::construct(self.p()));
            while !it.done() {
                if it.map().base.base.eq(map.deref().base.base) && !it.handler().is_cleared_weak() {
                    return MaybeObjectDirectHandle::from_maybe_object_handle(
                        self.config().new_handle_maybe_object(it.handler()),
                    );
                }
                it.advance();
            }
        }
        MaybeObjectDirectHandle::new()
    }

    pub unsafe fn get_name(&self) -> Tagged<Name> {
        if is_keyed_store_ic_kind(self.kind())
            || is_keyed_load_ic_kind(self.kind())
            || is_keyed_has_ic_kind(self.kind())
            || is_define_keyed_own_ic_kind(self.kind())
        {
            let feedback = self.get_feedback();
            if is_property_name_feedback(feedback) {
                return cast::<Name, HeapObject, _, _>(feedback.get_heap_object_assume_strong());
            }
        }
        if is_define_keyed_own_property_in_literal_kind(self.kind()) {
            let extra = self.get_feedback_extra();
            if is_property_name_feedback(extra) {
                return cast::<Name, HeapObject, _, _>(extra.get_heap_object_assume_strong());
            }
        }
        Tagged::new()
    }

    /// For KeyedLoad ICs.
    pub unsafe fn get_keyed_access_load_mode(&self) -> KeyedAccessLoadMode {
        rt::dcheck!(is_keyed_load_ic_kind(self.kind()) || is_keyed_has_ic_kind(self.kind()));
        // TODO(victorgomes): The KeyedAccessLoadMode::InBounds is doing double duty
        // here. It shouldn't be used for property loads.
        if matches!(self.get_key_type(), IcCheckType::Property) {
            return KeyedAccessLoadMode::InBounds;
        }
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(self.config().isolate()));
        self.extract_maps_and_handlers(
            maps_and_handlers,
            Ptr::to(&mut rt::scoped(function_2::<*mut Handle_2<Map>, MaybeHandle<Map>>::new()).0),
        );
        let mut mode = KeyedAccessLoadMode::InBounds;
        let begin = maps_and_handlers.begin();
        let end = maps_and_handlers.end();
        while begin.ne(end) {
            let handler = begin.deref().second;
            mode = generalize_keyed_access_load_mode(mode, LoadHandler::get_keyed_access_load_mode(handler.deref()));
            begin.inc();
        }
        mode
    }
}

pub unsafe fn builtin_has_keyed_access_store_mode(builtin: Builtin) -> bool {
    rt::dcheck!(Builtins::IsBuiltinId(builtin));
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
    rt::dcheck!(builtin_has_keyed_access_store_mode(builtin));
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
    pub unsafe fn get_keyed_access_store_mode(&self) -> KeyedAccessStoreMode {
        rt::dcheck!(
            is_keyed_store_ic_kind(self.kind())
                || is_store_in_array_literal_ic_kind(self.kind())
                || is_define_keyed_own_property_in_literal_kind(self.kind())
                || is_define_keyed_own_ic_kind(self.kind())
        );
        let mut mode = KeyedAccessStoreMode::InBounds;
        if matches!(self.get_key_type(), IcCheckType::Property) {
            return mode;
        }
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(self.config().isolate()));
        self.extract_maps_and_handlers(
            maps_and_handlers,
            Ptr::to(&mut rt::scoped(function_2::<*mut Handle_2<Map>, MaybeHandle<Map>>::new()).0),
        );
        let begin = maps_and_handlers.begin();
        let end = maps_and_handlers.end();
        'outer: while begin.ne(end) {
            'next: {
                let maybe_code_handler = begin.deref().second;
                // The first handler that isn't the slow handler will have the bits we need.
                let builtin_handler: Builtin = if is_store_handler(maybe_code_handler.object().deref_object()) {
                    let data_handler =
                        cast::<StoreHandler, Object, _, DirectHandle<StoreHandler>>(maybe_code_handler.object());
                    if is_smi_object(data_handler.smi_handler().base) {
                        // Decode the KeyedAccessStoreMode information from the Handler.
                        mode = StoreHandler::get_keyed_access_store_mode(TaggedUnion::from_tagged_union_3(
                            data_handler.smi_handler(),
                        ));
                        if !store_mode_is_in_bounds(mode) {
                            return mode;
                        }
                        break 'next;
                    } else {
                        let code = trusted_cast::<Code, Union<Smi, Code>, _, Tagged<Code>>(data_handler.smi_handler());
                        code.builtin_id()
                    }
                } else if is_smi_object(maybe_code_handler.object().deref_object()) {
                    // Skip for Proxy Handlers.
                    if maybe_code_handler.object().deref_object().eq(StoreHandler::store_proxy().base) {
                        break 'next;
                    }
                    // Decode the KeyedAccessStoreMode information from the Handler.
                    mode = StoreHandler::get_keyed_access_store_mode(maybe_code_handler.deref());
                    if !store_mode_is_in_bounds(mode) {
                        return mode;
                    }
                    break 'next;
                } else if is_define_keyed_own_ic_kind(self.kind()) {
                    mode = StoreHandler::get_keyed_access_store_mode(maybe_code_handler.deref());
                    if !store_mode_is_in_bounds(mode) {
                        return mode;
                    }
                    break 'next;
                } else {
                    // Element store without prototype chain check.
                    let code =
                        trusted_cast::<Code, Object, _, Tagged<Code>>(maybe_code_handler.object().deref_object());
                    code.builtin_id()
                };
                if Builtins::IsBuiltinId(builtin_handler) {
                    if !builtin_has_keyed_access_store_mode(builtin_handler) {
                        break 'next;
                    }
                    mode = keyed_access_store_mode_for_builtin(builtin_handler);
                    break 'outer;
                }
            }
            begin.inc();
        }
        mode
    }

    pub unsafe fn is_one_map_many_names(&self) -> bool {
        // "1 map, many names" mode is currently only used for Wasm maps, and
        // {is_any_wasm_object_map} is currently only defined for Wasm-enabled builds.

        if !is_keyed_load_ic_kind(self.kind()) && !is_keyed_store_ic_kind(self.kind()) {
            return false;
        }
        let pair = self.get_feedback_pair();
        let mut heap_object = TaggedHeapObject::new();
        if !pair.first.get_heap_object_if_weak_weak(heap_object.p()) {
            return false;
        }
        if !is_map_heap_object(heap_object) {
            return false;
        }
        if !is_any_wasm_object_map(cast::<Map, HeapObject, _, _>(heap_object)) {
            return false;
        }
        if !is_smi(pair.second.base) {
            return false;
        }
        let handler = pair.second.to_smi();
        handler.eq(LoadHandler::load_generic().base) || handler.eq(StoreHandler::store_generic().base)
    }

    /// For KeyedLoad and KeyedStore ICs.
    pub unsafe fn get_key_type(&self) -> IcCheckType {
        rt::dcheck!(
            is_keyed_store_ic_kind(self.kind())
                || is_keyed_load_ic_kind(self.kind())
                || is_store_in_array_literal_ic_kind(self.kind())
                || is_keyed_has_ic_kind(self.kind())
                || is_define_keyed_own_property_in_literal_kind(self.kind())
                || is_define_keyed_own_ic_kind(self.kind())
        );
        let mut pair = self.get_feedback_pair();
        let mut feedback = pair.first;
        if feedback.eq(self.megamorphic_sentinel().base) {
            return IcCheckType::from_raw(Smi::to_int(TaggedObject::from_tagged_impl(
                cast::<Smi, MaybeObject, _, TaggedSmi>(pair.second).base,
            )));
        }
        if self.is_one_map_many_names() {
            return IcCheckType::Property;
        }
        let maybe_name =
            *if is_define_keyed_own_property_in_literal_kind(self.kind()) || is_define_keyed_own_ic_kind(self.kind()) {
                pair.second.p()
            } else {
                feedback.p()
            };
        if is_property_name_feedback(maybe_name) { IcCheckType::Property } else { IcCheckType::Element }
    }

    pub unsafe fn get_binary_operation_feedback(&self) -> BinaryOperationHint {
        rt::dcheck!(
            matches!(self.kind(), FeedbackSlotKind::BinaryOp)
                || matches!(self.kind(), FeedbackSlotKind::StringAddAndInternalize)
        );
        let feedback = self.get_feedback().to_smi().value();
        binary_operation_hint_from_feedback(feedback)
    }

    pub unsafe fn get_compare_operation_feedback(&self) -> CompareOperationHint {
        rt::dcheck!(matches!(self.kind(), FeedbackSlotKind::CompareOp));
        let feedback = self.get_feedback().to_smi().value();
        compare_operation_hint_from_feedback(feedback)
    }

    // DCHECK_EQ(kind(), FeedbackSlotKind::TypeOf);
    pub unsafe fn get_type_of_feedback(&self) -> TypeOfFeedbackResult {
        self.get_feedback().to_smi().value() as TypeOfFeedbackResult
    }

    pub unsafe fn get_for_in_feedback(&self) -> ForInHint {
        rt::dcheck!(matches!(self.kind(), FeedbackSlotKind::ForIn));
        let feedback = self.get_feedback().to_smi().value();
        for_in_hint_from_feedback(ForInFeedback::from_raw(feedback as u8))
    }

    /// For instance_of ICs.
    pub unsafe fn get_constructor_feedback(&self) -> MaybeDirectHandle<JSObject> {
        rt::dcheck!(matches!(self.kind(), FeedbackSlotKind::InstanceOf));
        let feedback = self.get_feedback();
        let mut heap_object = TaggedHeapObject::new();
        if feedback.get_heap_object_if_weak_weak(heap_object.p()) {
            return MaybeDirectHandle::from_handle::<JSObject, _>(self.config().new_handle(cast::<
                JSObject,
                HeapObject,
                _,
                Tagged<JSObject>,
            >(heap_object)));
        }
        MaybeDirectHandle::new()
    }
}

impl FeedbackIterator {
    pub unsafe fn construct(&self, nexus: Ptr<FeedbackNexus>) {
        self.m().polymorphic_feedback = <DirectHandle<WeakFixedArray>>::new();
        self.m().map = <Tagged<Map>>::new();
        self.m().handler =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::new();
        self.m().done = false;
        self.m().index = -1;
        self.m().state = FeedbackIteratorState::Other;
        // DCHECK(is_load_ic_kind(nexus->kind()) || IsSetNamedICKind(nexus->kind()) || is_keyed_load_ic_kind(nexus->kind()) ||
        //     is_keyed_store_ic_kind(nexus->kind()) || is_define_named_own_ic_kind(nexus->kind()) ||
        //     is_define_keyed_own_property_in_literal_kind(nexus->kind()) || is_store_in_array_literal_ic_kind(nexus->kind()) ||
        //     is_keyed_has_ic_kind(nexus->kind()) || is_define_keyed_own_ic_kind(nexus->kind()));
        let pair = nexus.get_feedback_pair();
        let feedback = pair.first;
        let is_named_feedback = is_property_name_feedback(feedback);
        let mut heap_object = TaggedHeapObject::new();
        if (feedback.get_heap_object_if_strong_weak(heap_object.p()) && is_weak_fixed_array_heap_object(heap_object))
            || is_named_feedback
        {
            self.m().index = 0;
            self.m().state = FeedbackIteratorState::Polymorphic;
            heap_object = feedback.get_heap_object_assume_strong();
            if is_named_feedback {
                self.m().polymorphic_feedback =
                    <DirectHandle<WeakFixedArray>>::from_handle(nexus.config().new_handle(cast::<
                        WeakFixedArray,
                        HeapObject,
                        _,
                        Tagged<WeakFixedArray>,
                    >(
                        pair.second.get_heap_object_assume_strong(),
                    )));
            } else {
                self.m().polymorphic_feedback =
                    <DirectHandle<WeakFixedArray>>::from_handle(nexus.config().new_handle(cast::<
                        WeakFixedArray,
                        HeapObject,
                        _,
                        Tagged<WeakFixedArray>,
                    >(
                        heap_object
                    )));
            }
            self.advance_polymorphic();
        } else if feedback.get_heap_object_if_weak_weak(heap_object.p()) {
            self.m().state = FeedbackIteratorState::Monomorphic;
            let handler = pair.second;
            self.m().map = cast::<Map, HeapObject, _, Tagged<Map>>(heap_object);
            self.m().handler = handler;
        } else {
            self.m().done = true;
        }
    }

    pub unsafe fn advance(&self) {
        check!(!self.done, c"!done_");
        if matches!(self.state, FeedbackIteratorState::Monomorphic) {
            self.m().done = true;
            return;
        }
        let _cmp = matches!(self.state, FeedbackIteratorState::Polymorphic);
        rt::check!(_cmp, v8_fatal, c"state_ == kPolymorphic");
        self.advance_polymorphic();
    }

    pub unsafe fn advance_polymorphic(&self) {
        check!(!self.done, c"!done_");
        let _cmp = matches!(self.state, FeedbackIteratorState::Polymorphic);
        rt::check!(_cmp, v8_fatal, c"state_ == kPolymorphic");
        let length = *Ptr::to(&mut self.polymorphic_feedback.ulength()).value_move();
        let mut heap_object = TaggedHeapObject::new();
        rt::dcheck!(self.index >= 0);
        while (self.index as u32) < length {
            if self.polymorphic_feedback.get(self.index as u32).get_heap_object_if_weak_weak(heap_object.p()) {
                let handler = self.polymorphic_feedback.get(self.index.wrapping_add(Self::HANDLER_OFFSET) as u32);
                self.m().map = cast::<Map, HeapObject, _, Tagged<Map>>(heap_object);
                self.m().handler = handler;
                self.m().index = self.index.wrapping_add(Self::ENTRY_SIZE);
                return;
            }
            self.m().index = self.index.wrapping_add(Self::ENTRY_SIZE);
        }
        check_eq_4!(self.index, length, c"index_ == length");
        self.m().done = true;
    }
}
