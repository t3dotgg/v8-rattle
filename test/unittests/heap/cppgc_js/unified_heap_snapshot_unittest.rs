// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc

use crate::imports::{stderr, strcmp};
use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher,
    MakeGarbageCollectedTraitInternalAllocationDispatcher_2, make_garbage_collected, make_garbage_collected_3,
    make_garbage_collected_4, make_garbage_collected_allocation_handle_2, make_garbage_collected_allocation_handle_3,
    make_garbage_collected_allocation_handle_7, make_garbage_collected_ref,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::pointer_policies::{StrongCrossThreadPersistentPolicy, StrongPersistentPolicy};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMemberBaseWithoutName, BasicMemberCompactableGCed_2, BasicMemberEphemeronContainerBacking,
    BasicMemberEphemeronKey, BasicMemberEphemeronValue, BasicMemberGCedWeakMemberTag_8,
};
use crate::include::cppgc::name_provider::{HIDDEN_NAME, NameProvider, NameProviderVtable};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::{GetTraceDescriptor_2, TraceDescriptor};
use crate::include::cppgc::visitor::{EphemeronPair, Visitor};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams, TraceTrait};
use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_profiler::{
    HeapProfiler, HeapSnapshot, HeapSnapshotMode, HeapSnapshotOptions, NodeDetachedness, NumericsMode,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference};
use crate::include::v8_value::Value;
use crate::lib::algorithm::sort_ptr___wrap_iter;
use crate::lib::array::ArrayEphemeronKey;
use crate::lib::deque::{DequeIteratorHeapEntry, DequeIteratorHeapGraphEdge, deque, eq_2};
use crate::lib::hash_table::eq_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrUnifiedHeapSnapshotTestConsistentIdTest, UniquePtrUnifiedHeapSnapshotTestCppHeapExternalTest,
    UniquePtrUnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest,
    UniquePtrUnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest,
    UniquePtrUnifiedHeapSnapshotTestDynamicNameTest, UniquePtrUnifiedHeapSnapshotTestEmptySnapshotTest,
    UniquePtrUnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest,
    UniquePtrUnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest,
    UniquePtrUnifiedHeapSnapshotTestJSApiWrapperObjectTest,
    UniquePtrUnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest,
    UniquePtrUnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest,
    UniquePtrUnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest,
    UniquePtrUnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest,
    UniquePtrUnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest,
    UniquePtrUnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest,
    UniquePtrUnifiedHeapSnapshotTestNoWeakTracedReferenceTest,
    UniquePtrUnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest,
    UniquePtrUnifiedHeapSnapshotTestPendingCallStackTest, UniquePtrUnifiedHeapSnapshotTestReferenceToFinishedSCCTest,
    UniquePtrUnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest,
    UniquePtrUnifiedHeapSnapshotTestRetainedByCppRootTest,
    UniquePtrUnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest,
    UniquePtrUnifiedHeapSnapshotTestRetainedByStackRootsTest,
    UniquePtrUnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest,
    UniquePtrUnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest,
    UniquePtrUnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest,
    UniquePtrUnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest,
    UniquePtrUnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest,
    UniquePtrUnifiedHeapSnapshotTestWeakMemberTest, UniquePtrUnifiedHeapSnapshotTestWrappedContextTest,
    UniquePtrUnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::source_location::source_location;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{CharTraitsI8, add_str_move, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::UnorderedSetHeapEntry;
use crate::lib::vector::{
    VectorCustomSpaceBase, VectorEphemeronKey, VectorHeapEntry, VectorStringAllocator, VectorU32Allocator,
    VectorValueLocalAllocator, swap,
};
use crate::src::api::api::Utils;
use crate::src::base::logging::{cmp_eq_impl_i32_usize, cmp_lt_impl_usize, v8_fatal};
use crate::src::d8::d8_console;
use crate::src::execution::{isolate, microtask_queue};
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, GCFlag, Heap};
use crate::src::init::v8::V8;
use crate::src::inspector::v8_inspector_impl;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::string::New;
use crate::src::profiler::heap_snapshot_generator;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapEntryType, HeapGraphEdge, HeapGraphEdgeType};
use crate::src::sandbox::cppheap_pointer_tag::TAG_FOR_TESTING;
use crate::src::wasm::wasm_memory_map_descriptor;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_105_VALUE, SOURCE_LOCATION_IMPL_112_VALUE, SOURCE_LOCATION_IMPL_12_VALUE,
    SOURCE_LOCATION_IMPL_143_VALUE, SOURCE_LOCATION_IMPL_154_VALUE, SOURCE_LOCATION_IMPL_189_VALUE,
    SOURCE_LOCATION_IMPL_194_VALUE, SOURCE_LOCATION_IMPL_245_VALUE, SOURCE_LOCATION_IMPL_247_VALUE,
    SOURCE_LOCATION_IMPL_249_VALUE, SOURCE_LOCATION_IMPL_256_VALUE, SOURCE_LOCATION_IMPL_263_VALUE,
    SOURCE_LOCATION_IMPL_343_VALUE, SOURCE_LOCATION_IMPL_361_VALUE, SOURCE_LOCATION_IMPL_363_VALUE,
    SOURCE_LOCATION_IMPL_399_VALUE, SOURCE_LOCATION_IMPL_443_VALUE, SOURCE_LOCATION_IMPL_453_VALUE,
    SOURCE_LOCATION_IMPL_45_VALUE, SOURCE_LOCATION_IMPL_549_VALUE, SOURCE_LOCATION_IMPL_572_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_compactable_g_ced;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_unified_heap_snapshot_test, get_type_id_unified_heap_with_custom_space_snapshot_test,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::{WithUnifiedHeapVtable, WrapperHelper};
use crate::test_::unittests::heap::heap_utils::{
    WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    invoke_major_gc_with_gc_flag,
};
use crate::test_::unittests::profiler::heap_snapshot_utils::{
    find_first_edge_to, get_entry_by_name, get_entry_for, get_entry_for_heap_object, get_named_edge, has_named_edge,
    is_retained_by_cpp_stack_root,
};
use crate::test_::unittests::test_utils::{
    CountersMode, IsolateWrapper,
    WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2,
    WithContextMixinVtable, WithDefaultPlatformMixinVtable, WithInternalIsolateMixin, WithIsolateMixin,
    WithIsolateMixinTestWithPlatformWithCppHeap,
    WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    cmp_helper_streq, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::libc__::src::src::string::to_string;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace {
    pub base: CustomSpace<CompactableCustomSpace>,
}

impl CompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.base.base.vptr = &raw const COMPACTABLE_CUSTOM_SPACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpace::<Self>::destroy(this as *mut CustomSpace<Self>); }

    pub const SPACE_INDEX: usize = 0;

    pub const SUPPORTS_COMPACTION: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpaceVtable {
    pub destroy: unsafe fn(*mut CompactableCustomSpace),
    pub delete: unsafe fn(*mut CompactableCustomSpace),
    pub get_custom_space_index: unsafe fn(*const CompactableCustomSpace) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const CompactableCustomSpace) -> bool,
}

pub static COMPACTABLE_CUSTOM_SPACE_VTABLE: rt::Const<(rt::VTable<CompactableCustomSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompactableCustomSpaceVtable {
            destroy: CompactableCustomSpace::destroy,
            delete: |p0| unsafe {
                CompactableCustomSpace::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_custom_space_index: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::get_custom_space_index(
                    p0 as *const CustomSpace<CompactableCustomSpace>,
                )
            },
            is_compactable: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::is_compactable(p0 as *const CustomSpace<CompactableCustomSpace>)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableGCed {
    pub base: NameProvider,
    pub data: usize,
}

impl CompactableGCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NameProvider::new(), data: 0 };
        this.base.vptr = &raw const COMPACTABLE_G_CED_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameProvider::destroy(this as *mut NameProvider); }
}

impl New for CompactableGCed {
    #[inline(always)]
    unsafe fn new() -> Self { CompactableGCed::new() }
}

pub static EXPECTED_NAME: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"CompactableGCed"));

impl CompactableGCed {
    #[inline]
    pub unsafe fn get_human_readable_name(this: *const Self) -> *const i8 { c"CompactableGCed".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableGCedVtable {
    pub destroy: unsafe fn(*mut CompactableGCed),
    pub delete: unsafe fn(*mut CompactableGCed),
    pub get_human_readable_name: unsafe fn(*const CompactableGCed) -> *const i8,
}

pub static COMPACTABLE_G_CED_VTABLE: rt::Const<(rt::VTable<CompactableGCedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactableGCedVtable {
        destroy: CompactableGCed::destroy,
        delete: |p0| unsafe {
            CompactableGCed::destroy(p0);
            GarbageCollected::<CompactableGCed>::operator_delete(p0 as *mut rt::c_void);
        },
        get_human_readable_name: CompactableGCed::get_human_readable_name,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableHolder {
    pub object: BasicMemberCompactableGCed_2,
}

impl CompactableHolder {
    #[inline]
    pub unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        (*this).object = BasicMemberCompactableGCed_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        BasicMemberCompactableGCed_2::assign_ptr(
            &raw mut (*this).object,
            make_garbage_collected::<
                CompactableGCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CompactableGCed, CompactableCustomSpace>,
                { CompactableCustomSpace::SPACE_INDEX },
            >(allocation_handle),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_3::<CompactableGCed>(visitor, &raw const (*this).object);
        Visitor::register_movable_reference::<CompactableGCed>(
            visitor,
            BasicMemberCompactableGCed_2::get_slot_for_testing(&raw const (*this).object),
        );
    }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, allocation_handle: *mut T);
}

impl Construct<AllocationHandle> for CompactableHolder {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        CompactableHolder::construct(this, allocation_handle)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronContainerBacking {
    pub ephemeron_pairs: ArrayEphemeronKey,
}

impl EphemeronContainerBacking {
    pub const EPHEMERON_COUNT: usize = 3;

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EphemeronPair::<EphemeronKey, EphemeronValue>::construct(
            &raw mut (*this).ephemeron_pairs.__elems as *mut EphemeronPair<EphemeronKey, EphemeronValue>,
            std::ptr::null_mut::<EphemeronKey>(),
            std::ptr::null_mut::<EphemeronValue>(),
        );
        EphemeronPair::<EphemeronKey, EphemeronValue>::construct(
            (&raw mut (*this).ephemeron_pairs.__elems as *mut EphemeronPair<EphemeronKey, EphemeronValue>).add(1),
            std::ptr::null_mut::<EphemeronKey>(),
            std::ptr::null_mut::<EphemeronValue>(),
        );
        EphemeronPair::<EphemeronKey, EphemeronValue>::construct(
            (&raw mut (*this).ephemeron_pairs.__elems as *mut EphemeronPair<EphemeronKey, EphemeronValue>).add(2),
            std::ptr::null_mut::<EphemeronKey>(),
            std::ptr::null_mut::<EphemeronValue>(),
        );
    }

    #[inline]
    pub unsafe fn set_ephemeron_pair(
        this: *mut Self,
        index: usize,
        key: *mut EphemeronKey,
        value: *mut EphemeronValue,
    ) {
        let _cmp = cmp_lt_impl_usize(index, Self::EPHEMERON_COUNT);
        rt::check!(_cmp, v8_fatal, c"index < kEphemeronCount");
        BasicMemberEphemeronKey::assign_ptr(
            &raw mut (*ArrayEphemeronKey::index(&raw mut (*this).ephemeron_pairs, index)).key,
            key,
        );
        BasicMemberEphemeronValue::assign_ptr(
            &raw mut (*ArrayEphemeronKey::index(&raw mut (*this).ephemeron_pairs, index)).value,
            value,
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) { Self::trace_strongified_ephemerons(this, visitor); }

    #[inline]
    pub unsafe fn trace_strong(visitor: *mut Visitor, self_: *const rt::c_void) {
        Self::trace(self_ as *const Self, visitor);
    }

    #[inline]
    pub unsafe fn trace_weak(visitor: *mut Visitor, self_: *const rt::c_void) {
        Self::trace_weak_ephemerons(self_ as *const Self, visitor);
    }

    #[inline]
    pub unsafe fn key(this: *const Self, index: usize) -> *mut EphemeronKey {
        BasicMemberEphemeronKey::get(
            &raw const (*ArrayEphemeronKey::index_const(&raw const (*this).ephemeron_pairs, index)).key,
        )
    }

    #[inline]
    pub unsafe fn value(this: *const Self, index: usize) -> *mut EphemeronValue {
        BasicMemberEphemeronValue::get(
            &raw const (*ArrayEphemeronKey::index_const(&raw const (*this).ephemeron_pairs, index)).value,
        )
    }

    #[inline]
    pub unsafe fn clear_callback(broker: *const LivenessBroker, data: *const rt::c_void) {
        let backing = data as *mut Self;
        for ephemeron_pair in rt::each(
            ArrayEphemeronKey::begin(&raw mut (*backing).ephemeron_pairs).__i,
            ArrayEphemeronKey::end(&raw mut (*backing).ephemeron_pairs).__i,
        ) {
            EphemeronPair::<EphemeronKey, EphemeronValue>::clear_key_and_value_if_key_is_dead(ephemeron_pair, broker);
        }
    }

    #[inline]
    pub unsafe fn trace_strongified_ephemerons(this: *const Self, visitor: *mut Visitor) {
        for ephemeron_pair in rt::each(
            ArrayEphemeronKey::begin_const(&raw const (*this).ephemeron_pairs).__i,
            ArrayEphemeronKey::end_const(&raw const (*this).ephemeron_pairs).__i,
        ) {
            Visitor::trace_strongly::<EphemeronKey>(visitor, &raw const (*ephemeron_pair).key);
            Visitor::trace_ephemeron::<EphemeronKey, EphemeronValue>(
                visitor,
                &raw const (*ephemeron_pair).key,
                &raw const (*ephemeron_pair).value,
            );
        }
    }

    #[inline]
    pub unsafe fn trace_weak_ephemerons(this: *const Self, visitor: *mut Visitor) {
        for ephemeron_pair in rt::each(
            ArrayEphemeronKey::begin_const(&raw const (*this).ephemeron_pairs).__i,
            ArrayEphemeronKey::end_const(&raw const (*this).ephemeron_pairs).__i,
        ) {
            Visitor::trace_ephemeron_pair::<EphemeronKey, EphemeronValue>(visitor, ephemeron_pair);
        }
    }
}

impl microtask_queue::Construct for EphemeronContainerBacking {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { EphemeronContainerBacking::construct(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronContainer {
    pub backing: BasicMemberEphemeronContainerBacking,
}

impl EphemeronContainer {
    #[inline]
    pub unsafe fn construct(this: *mut Self, backing: *mut EphemeronContainerBacking) {
        BasicMemberEphemeronContainerBacking::construct(&raw mut (*this).backing, backing);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_weak_container::<
            EphemeronContainerBacking,
            TraceTraitEphemeronContainerBacking,
            TraceTraitEphemeronContainerBacking,
        >(
            visitor,
            BasicMemberEphemeronContainerBacking::get(&raw const (*this).backing),
            Some(EphemeronContainerBacking::clear_callback),
            BasicMemberEphemeronContainerBacking::get(&raw const (*this).backing) as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn backing(this: *const Self) -> *mut EphemeronContainerBacking {
        BasicMemberEphemeronContainerBacking::get(&raw const (*this).backing)
    }

    #[inline]
    pub unsafe fn key(this: *const Self, index: usize) -> *mut EphemeronKey {
        EphemeronContainerBacking::key(BasicMemberEphemeronContainerBacking::arrow(&raw const (*this).backing), index)
    }

    #[inline]
    pub unsafe fn value(this: *const Self, index: usize) -> *mut EphemeronValue {
        EphemeronContainerBacking::value(BasicMemberEphemeronContainerBacking::arrow(&raw const (*this).backing), index)
    }
}

impl d8_console::Construct<*mut EphemeronContainerBacking> for EphemeronContainer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, backing: *mut EphemeronContainerBacking) {
        EphemeronContainer::construct(this, backing)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitEphemeronContainerBacking {
    pub _empty: u8,
}

impl TraceTraitEphemeronContainerBacking {
    #[inline]
    pub unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(EphemeronContainerBacking::trace_strong) }
    }

    #[inline]
    pub unsafe fn get_weak_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(EphemeronContainerBacking::trace_weak) }
    }
}

impl GetTraceDescriptor_2 for TraceTraitEphemeronContainerBacking {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitEphemeronContainerBacking::get_trace_descriptor(self_)
    }
}

pub trait GetWeakTraceDescriptor: Sized {
    unsafe fn get_weak_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor;
}

impl GetWeakTraceDescriptor for TraceTraitEphemeronContainerBacking {
    #[inline(always)]
    unsafe fn get_weak_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitEphemeronContainerBacking::get_weak_trace_descriptor(self_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeapSnapshot {
    pub base: WithUnifiedHeapVtable<
        WithContextMixinVtable<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >,
}

impl WithUnifiedHeapSnapshot {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::construct(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
        *(this as *mut *const rt::Table) = &raw const WITH_UNIFIED_HEAP_SNAPSHOT_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
    }

    #[inline]
    pub unsafe fn take_heap_snapshot(
        this: *mut Self,
        stack_state: EmbedderStackState,
        snapshot_mode: HeapSnapshotMode,
    ) -> *const HeapSnapshot {
        let heap_profiler = Isolate::get_heap_profiler(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
        ));
        let mut options = HeapSnapshotOptions::new();
        options.snapshot_mode = snapshot_mode;
        options.numerics_mode = NumericsMode::HideNumericValues;
        options.stack_state = stack_state;
        HeapProfiler::take_heap_snapshot(heap_profiler, &raw const options)
    }

    pub unsafe fn test_merged_wrapper_node(this: *mut Self, snapshot_mode: HeapSnapshotMode) {
        // Test ensures that the snapshot sets a wrapper node for C++->JS references
        // that have a valid back reference and that object nodes are merged. In
        // practice, the C++ node is merged into the existing JS node.
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap
            ))
        );
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), c"MergedObject".as_ptr(), NodeDetachedness::Unknown));
        let next_object = WrapperHelper::create_wrapper(
            JsTestingScope::context(testing_scope),
            std::ptr::null_mut::<rt::c_void>(),
            c"NextObject".as_ptr(),
        );
        let wrapper_object = BasicTracedReference::<Object>::get(
            GCedWithJSRef::wrapper(BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::arrow(gc_w_js_ref))
                as *const BasicTracedReference<Object>,
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
        );
        // Chain another object to `wrapper_object`. Since `wrapper_object` should be
        // merged into `GCedWithJSRef`, the additional object must show up as direct
        // child from `GCedWithJSRef`.
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&raw const wrapper_object),
            JsTestingScope::context(testing_scope),
            Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                Isolate::get_current(),
                c"link".as_ptr(),
                NewStringType::Normal,
                -1,
            ))),
            Local::<Value>::from_local_object(next_object),
        ));
        let snapshot = Self::take_heap_snapshot(this, EmbedderStackState::MayContainHeapPointers, snapshot_mode);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        903,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let expected_name = get_expected_name_g_ced_with_js_ref();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 4]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    expected_name,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(3),
                                    c"NextObject".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 4,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // GCedWithJSRef is merged into MergedObject, replacing its name.
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        909,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, kExpectedName, \"NextObject\"})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let js_size = HeapObject::size(
            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const wrapper_object)).arrow().arrow().arrow()
                as *const HeapObject,
        ) as usize;
        let cpp_size =
            get_cpp_size::<GCedWithJSRef>(BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::get(gc_w_js_ref));
        check_size(snapshot, expected_name, cpp_size.wrapping_add(js_size));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeapSnapshotVtable {
    pub destroy: unsafe fn(*mut WithUnifiedHeapSnapshot),
    pub delete: unsafe fn(*mut WithUnifiedHeapSnapshot),
    pub set_up: unsafe fn(*mut WithUnifiedHeapSnapshot),
    pub tear_down: unsafe fn(*mut WithUnifiedHeapSnapshot),
    pub test_body: unsafe fn(*mut WithUnifiedHeapSnapshot),
    pub setup: unsafe fn(*mut WithUnifiedHeapSnapshot) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_UNIFIED_HEAP_SNAPSHOT_VTABLE: rt::Const<(rt::VTable<WithUnifiedHeapSnapshotVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithUnifiedHeapSnapshotVtable {
            destroy: WithUnifiedHeapSnapshot::destroy,
            delete: |p0| unsafe {
                WithUnifiedHeapSnapshot::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn is_valid_snapshot(snapshot: *const HeapSnapshot, depth: i32) -> bool {
    let heap_snapshot = snapshot as *const heap_snapshot_generator::HeapSnapshot;
    rt::scoped!(UnorderedSetHeapEntry, visited = UnorderedSetHeapEntry::new());
    let range = heap_snapshot_generator::HeapSnapshot::edges_const(heap_snapshot);
    let mut begin = deque::<HeapGraphEdge>::begin_const::<21>(range);
    let end = deque::<HeapGraphEdge>::end_const::<21>(range);
    while !eq_2::<HeapGraphEdge>(begin, end) {
        let edge = begin.deref();
        UnorderedSetHeapEntry::insert(&raw mut visited, &mut (HeapGraphEdge::to(edge) as *const HeapEntry));
        DequeIteratorHeapGraphEdge::inc_2::<21>(&raw mut begin);
    }
    let mut unretained_entries_count: usize = 0;
    let range_2 = heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_2 = deque::<HeapEntry>::begin_const::<12>(range_2);
    let end_2 = deque::<HeapEntry>::end_const::<12>(range_2);
    while !eq_2::<HeapEntry>(begin_2, end_2) {
        let entry = begin_2.deref();
        if eq_hash_const_iterator::<*const HeapEntry, *const HeapEntry>(
            UnorderedSetHeapEntry::find(&raw mut visited, &{ entry }),
            UnorderedSetHeapEntry::end(&raw mut visited),
        ) && HeapEntry::id(entry) != 1
        {
            HeapEntry::print(entry, c"entry with no retainer".as_ptr(), rt::EMPTY.as_ptr(), depth, 0);
            unretained_entries_count = unretained_entries_count.wrapping_add(1);
        }
        DequeIteratorHeapEntry::inc_2::<12>(&raw mut begin_2);
    }
    unretained_entries_count == 0
}

/// Returns the IDs of all entries in the snapshot with the given name.
pub unsafe fn get_ids(ret: *mut VectorU32Allocator, snapshot: *const HeapSnapshot, name: *mut basic_string<i8>) {
    let heap_snapshot = snapshot as *const heap_snapshot_generator::HeapSnapshot;
    *ret = VectorU32Allocator::new();
    let _result = rt::guard(ret);
    let range = heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin = deque::<HeapEntry>::begin_const::<12>(range);
    let end = deque::<HeapEntry>::end_const::<12>(range);
    while !eq_2::<HeapEntry>(begin, end) {
        let entry = begin.deref();
        if eq_str(name, HeapEntry::name(entry)) {
            VectorU32Allocator::push_back_move_move(ret, HeapEntry::id(entry));
        }
        DequeIteratorHeapEntry::inc_2::<12>(&raw mut begin);
    }
    core::mem::forget(_result);
}

pub unsafe fn contains_retaining_path(
    snapshot: *const HeapSnapshot,
    retaining_path: *mut VectorStringAllocator,
    debug_retaining_path: bool,
) -> bool {
    let heap_snapshot = snapshot as *const heap_snapshot_generator::HeapSnapshot;
    rt::object!(
        haystack = VectorHeapEntry::construct_from_initializer_list(initializer_list::<*mut HeapEntry> {
            __begin: &[heap_snapshot_generator::HeapSnapshot::root(heap_snapshot)] as *const [*mut HeapEntry; 1]
                as *const *mut HeapEntry,
            __size: 1
        })
    );
    let mut i: usize = 0;
    while i < VectorStringAllocator::size(retaining_path) {
        {
            let needle = VectorStringAllocator::index_const(retaining_path, i);
            rt::scoped!(VectorHeapEntry, new_haystack = VectorHeapEntry::new());
            for parent in rt::values(VectorHeapEntry::begin(haystack).__i, VectorHeapEntry::end(haystack).__i) {
                let mut j: i32 = 0;
                while j < HeapEntry::children_count(parent) {
                    let child = HeapGraphEdge::to(HeapEntry::child(parent, j));
                    if 0 == strcmp(HeapEntry::name(child), <basic_string<i8>>::c_str(needle)) {
                        VectorHeapEntry::push_back(&raw mut new_haystack, child);
                    }
                    j += 1;
                }
            }
            if VectorHeapEntry::empty(&raw const new_haystack) {
                if debug_retaining_path {
                    rt::fprintf(
                        *stderr.p(),
                        c"#\n# Could not find object with name '%s'\n#\n# Path:\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str(needle)),
                    );
                    let mut j: usize = 0;
                    while j < VectorStringAllocator::size(retaining_path) {
                        rt::fprintf(
                            *stderr.p(),
                            c"# - '%s'%s\n".as_ptr(),
                            rt::va!(
                                <basic_string<i8>>::c_str(VectorStringAllocator::index_const(retaining_path, j)),
                                if i == j { c"\t<--- not found".as_ptr() } else { rt::EMPTY.as_ptr() }
                            ),
                        );
                        j += 1;
                    }
                    rt::fprintf(*stderr.p(), c"#\n".as_ptr(), rt::va!());
                }
                return false;
            }
            swap::<*mut HeapEntry>(haystack, &raw mut new_haystack);
        }
        i += 1;
    }
    true
}

pub unsafe fn create_ephemeron_container(
    keys: *mut VectorEphemeronKey,
    allocation_handle: *mut AllocationHandle,
) -> *mut EphemeronContainer {
    let mut backing = make_garbage_collected_allocation_handle_2::<
        EphemeronContainerBacking,
        { CanContainMixins::No as i32 },
    >(allocation_handle);
    VectorEphemeronKey::reserve_6(keys, EphemeronContainerBacking::EPHEMERON_COUNT);
    for i in 0..EphemeronContainerBacking::EPHEMERON_COUNT {
        let mut key = make_garbage_collected_allocation_handle_3::<
            EphemeronKey,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<EphemeronKey, { CanContainMixins::No as i32 }>,
            0,
        >(allocation_handle);
        let value = make_garbage_collected_allocation_handle_3::<
            EphemeronValue,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<EphemeronValue, { CanContainMixins::No as i32 }>,
            0,
        >(allocation_handle);
        VectorEphemeronKey::emplace_back_ephemeron_key(keys, &raw mut key);
        EphemeronContainerBacking::set_ephemeron_pair(backing, i, key, value);
    }
    make_garbage_collected_4::<*mut EphemeronContainerBacking, EphemeronContainer, { CanContainMixins::No as i32 }>(
        allocation_handle,
        &raw mut backing,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithoutName {
    pub vptr: *const rt::Table,
    pub next: BasicMemberBaseWithoutName,
    pub next2: BasicMemberBaseWithoutName,
}

impl BaseWithoutName {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const BASE_WITHOUT_NAME_VTABLE.0.0.slots as *const rt::Table,
            next: BasicMemberBaseWithoutName::new(),
            next2: BasicMemberBaseWithoutName::new(),
        }
    }
}

impl New for BaseWithoutName {
    #[inline(always)]
    unsafe fn new() -> Self { BaseWithoutName::new() }
}

pub static BASE_WITHOUT_NAME_EXPECTED_NAME: rt::Const<[i8; 53]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::BaseWithoutName"));

impl BaseWithoutName {
    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        Visitor::trace::<Self>(v, &raw const (*this).next);
        Visitor::trace::<Self>(v, &raw const (*this).next2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithoutNameVtable {
    pub trace: unsafe fn(*const BaseWithoutName, *mut Visitor),
}

pub static BASE_WITHOUT_NAME_VTABLE: rt::Const<(rt::VTable<BaseWithoutNameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaseWithoutNameVtable { trace: BaseWithoutName::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub base_base_without_name: BaseWithoutName,
    pub base_name_provider: NameProvider,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_base_without_name: BaseWithoutName::new(), base_name_provider: NameProvider::new() };
        this.base_base_without_name.vptr = &raw const G_CED_VTABLE.0.0.slots as *const rt::Table;
        this.base_name_provider.vptr = &raw const G_CED_VTABLE.0.1.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameProvider::destroy(&raw mut (*this).base_name_provider); }
}

impl New for GCed {
    #[inline(always)]
    unsafe fn new() -> Self { GCed::new() }
}

pub static G_CED_EXPECTED_NAME: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"GCed"));

impl GCed {
    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        BaseWithoutName::trace(this as *const BaseWithoutName, v);
    }

    #[inline]
    pub unsafe fn get_human_readable_name(this: *const Self) -> *const i8 { c"GCed".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedVtable {
    pub trace: unsafe fn(*const GCed, *mut Visitor),
    pub get_human_readable_name: unsafe fn(*const GCed) -> *const i8,
    pub destroy: unsafe fn(*mut GCed),
    pub delete: unsafe fn(*mut GCed),
}

pub static G_CED_VTABLE: rt::Const<(rt::VTable<GCedVtable>, rt::VTable<NameProviderVtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCedVtable {
            trace: GCed::trace,
            get_human_readable_name: GCed::get_human_readable_name,
            destroy: GCed::destroy,
            delete: |p0| unsafe {
                GCed::destroy(p0);
                GarbageCollected::<BaseWithoutName>::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCed, base_name_provider) as isize),
        type_info: std::ptr::null(),
        slots: NameProviderVtable {
            destroy: |p0| unsafe {
                GCed::destroy((p0 as *mut u8).sub(offset_of!(GCed, base_name_provider)) as *mut GCed)
            },
            delete: |p0| unsafe {
                GCed::destroy((p0 as *mut u8).sub(offset_of!(GCed, base_name_provider)) as *mut GCed);
                GarbageCollected::<BaseWithoutName>::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GCed, base_name_provider)) as *mut rt::c_void,
                );
            },
            get_human_readable_name: |p0| unsafe {
                GCed::get_human_readable_name((p0 as *const u8).sub(offset_of!(GCed, base_name_provider)) as *const GCed)
            },
        },
    },
));

pub static EXPECTED_GC_ROOTS_NAME: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"(GC roots)"));

pub static EXPECTED_CPP_ROOTS_NAME: rt::Const<[i8; 21]> = rt::Const::new(rt::chars(b"C++ Persistent roots"));

pub static EXPECTED_CPP_CROSS_THREAD_ROOTS_NAME: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"C++ CrossThreadPersistent roots"));

pub static EXPECTED_CPP_STACK_ROOTS_NAME: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"C++ native stack roots"));

pub static EXPECTED_CPP_STACK_TRACED_HANDLES_NAME: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"C++ native stack traced handles"));

#[inline]
pub unsafe fn get_expected_name_base_without_name() -> *const i8 {
    if NameProvider::supports_cpp_class_names_as_object_names() {
        BASE_WITHOUT_NAME_EXPECTED_NAME.p() as *const i8
    } else {
        HIDDEN_NAME.p() as *const i8
    }
}

#[inline]
pub unsafe fn get_expected_name_external_data() -> *const i8 {
    if NameProvider::supports_cpp_class_names_as_object_names() {
        EXTERNAL_DATA_EXPECTED_NAME.p() as *const i8
    } else {
        HIDDEN_NAME.p() as *const i8
    }
}

#[inline]
pub unsafe fn get_expected_name_g_ced() -> *const i8 { G_CED_EXPECTED_NAME.p() as *const i8 }

#[inline]
pub unsafe fn get_expected_name_g_ced_with_cpp_heap_external_js_ref() -> *const i8 {
    if NameProvider::supports_cpp_class_names_as_object_names() {
        G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF_EXPECTED_NAME.p() as *const i8
    } else {
        HIDDEN_NAME.p() as *const i8
    }
}

#[inline]
pub unsafe fn get_expected_name_g_ced_with_js_ref() -> *const i8 {
    if NameProvider::supports_cpp_class_names_as_object_names() {
        G_CED_WITH_JS_REF_EXPECTED_NAME.p() as *const i8
    } else {
        HIDDEN_NAME.p() as *const i8
    }
}

#[inline]
pub unsafe fn get_expected_name_compactable_g_ced() -> *const i8 { EXPECTED_NAME.p() as *const i8 }

pub unsafe fn get_extra_native_bytes(snapshot: *const HeapSnapshot) -> usize {
    heap_snapshot_generator::HeapSnapshot::extra_native_bytes(snapshot as *const heap_snapshot_generator::HeapSnapshot)
}

pub unsafe fn for_each_entry_with_name<Callback: Copy>(
    snapshot: *const HeapSnapshot,
    name: *const i8,
    callback: Callback,
) where
    Callback: Call,
{
    let heap_snapshot = snapshot as *const heap_snapshot_generator::HeapSnapshot;
    let range = heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin = deque::<HeapEntry>::begin_const::<12>(range);
    let end = deque::<HeapEntry>::end_const::<12>(range);
    while !eq_2::<HeapEntry>(begin, end) {
        let entry = begin.deref();
        if strcmp(HeapEntry::name(entry), name) == 0 {
            <Callback as Call>::call(&raw const callback, entry);
        }
        DequeIteratorHeapEntry::inc_2::<12>(&raw mut begin);
    }
}

pub unsafe fn check_size(snapshot: *const HeapSnapshot, name: *const i8, size: usize) {
    for_each_entry_with_name::<CheckSizeClosure>(snapshot, name, CheckSizeClosure { size });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckSizeClosure {
    pub size: usize,
}

impl CheckSizeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"size".as_ptr(),
                c"entry.self_size()".as_ptr(),
                &raw const (*this).size,
                &HeapEntry::self_size(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        354,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, entry: *const HeapEntry);
}

impl Call for CheckSizeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, entry: *const HeapEntry) { CheckSizeClosure::call(this, entry) }
}

pub unsafe fn get_cpp_size<T: Copy>(object: *mut T) -> usize {
    HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
        object as *mut rt::c_void,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestEmptySnapshotTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestEmptySnapshotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        367,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestEmptySnapshotTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptySnapshot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    365,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                365,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                365,
            ),
            UniquePtrUnifiedHeapSnapshotTestEmptySnapshotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestEmptySnapshotTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestEmptySnapshotTest>::new_unified_heap_snapshot_test_empty_snapshot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestEmptySnapshotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_EMPTY_SNAPSHOT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestEmptySnapshotTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestEmptySnapshotTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestEmptySnapshotTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestEmptySnapshotTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestEmptySnapshotTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestEmptySnapshotTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestEmptySnapshotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_EMPTY_SNAPSHOT_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestEmptySnapshotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestEmptySnapshotTestVtable {
        destroy: UnifiedHeapSnapshotTestEmptySnapshotTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestEmptySnapshotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestEmptySnapshotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByCppRootTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestRetainedByCppRootTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(gced = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(make_garbage_collected::<GCed, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_361_VALUE.p() })));
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        374,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_g_ced(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_ROOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retained_by_cpp_root_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_ROOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestRetainedByCppRootTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RetainedByCppRoot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    370,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                370,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                370,
            ),
            UniquePtrUnifiedHeapSnapshotTestRetainedByCppRootTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestRetainedByCppRootTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestRetainedByCppRootTest>::new_unified_heap_snapshot_test_retained_by_cpp_root_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestRetainedByCppRootTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_ROOT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByCppRootTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppRootTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppRootTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppRootTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppRootTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppRootTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppRootTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_ROOT_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestRetainedByCppRootTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainedByCppRootTestVtable {
        destroy: UnifiedHeapSnapshotTestRetainedByCppRootTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestRetainedByCppRootTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestRetainedByCppRootTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestConsistentIdTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestConsistentIdTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(gced = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(make_garbage_collected::<GCed, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_256_VALUE.p() })));
        let snapshot1 = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot1, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        384,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let snapshot2 = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot2, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        386,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        rt::local!(ids1, VectorU32Allocator);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), get_expected_name_g_ced(), rt::zeroed!(allocator<i8>));
            get_ids(ids1, snapshot1, t.live());
        }
        let _ids1 = rt::guard(ids1);
        rt::local!(ids2, VectorU32Allocator);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), get_expected_name_g_ced(), rt::zeroed!(allocator<i8>));
            get_ids(ids2, snapshot2, t.live());
        }
        let _ids2 = rt::guard(ids2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"ids1.size()".as_ptr(),
                c"size_t{1}".as_ptr(),
                &VectorU32Allocator::size(ids1),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        391,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"ids2.size()".as_ptr(),
                c"size_t{1}".as_ptr(),
                &VectorU32Allocator::size(ids2),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        392,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"ids1[0]".as_ptr(),
                c"ids2[0]".as_ptr(),
                VectorU32Allocator::index(ids1, 0),
                VectorU32Allocator::index(ids2, 0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        393,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_CONSISTENT_ID_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_consistent_id_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_CONSISTENT_ID_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestConsistentIdTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConsistentId".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    380,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                380,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                380,
            ),
            UniquePtrUnifiedHeapSnapshotTestConsistentIdTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestConsistentIdTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestConsistentIdTest>::new_unified_heap_snapshot_test_consistent_id_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestConsistentIdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_CONSISTENT_ID_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestConsistentIdTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestConsistentIdTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestConsistentIdTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestConsistentIdTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestConsistentIdTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestConsistentIdTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestConsistentIdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_CONSISTENT_ID_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestConsistentIdTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestConsistentIdTestVtable {
        destroy: UnifiedHeapSnapshotTestConsistentIdTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestConsistentIdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestConsistentIdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithCustomSpace {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl WithCppHeapWithCustomSpace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }

    #[inline]
    pub unsafe fn get_custom_spaces(ret: *mut VectorCustomSpaceBase) {
        *ret = VectorCustomSpaceBase::new();
        let _custom_spaces = rt::guard(ret);
        VectorCustomSpaceBase::emplace_back_compactable_custom_space(
            ret,
            &mut rt::scoped(make_unique::<CompactableCustomSpace>(CompactableCustomSpace::new())).0,
        );
        core::mem::forget(_custom_spaces);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t, VectorCustomSpaceBase);
            rt::temp!(t_2, CppHeapCreateParams);
            IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(V8::get_current_platform(), {
                Self::get_custom_spaces(t.p());
                *t_2.p() = CppHeapCreateParams::new(t.live());
                t_2.live()
            }));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithCustomSpaceVtable {
    pub destroy: unsafe fn(*mut WithCppHeapWithCustomSpace),
    pub delete: unsafe fn(*mut WithCppHeapWithCustomSpace),
    pub set_up: unsafe fn(*mut WithCppHeapWithCustomSpace),
    pub tear_down: unsafe fn(*mut WithCppHeapWithCustomSpace),
    pub test_body: unsafe fn(*mut WithCppHeapWithCustomSpace),
    pub setup: unsafe fn(*mut WithCppHeapWithCustomSpace) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(rt::VTable<WithCppHeapWithCustomSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithCppHeapWithCustomSpaceVtable {
            destroy: WithCppHeapWithCustomSpace::destroy,
            delete: |p0| unsafe {
                WithCppHeapWithCustomSpace::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceSnapshotTest {
    pub base: WithUnifiedHeapVtable<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>,
}

impl UnifiedHeapWithCustomSpaceSnapshotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapVtable::<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>::construct(this as *mut WithUnifiedHeapVtable<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_WITH_CUSTOM_SPACE_SNAPSHOT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithUnifiedHeapVtable::<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>::destroy(this as *mut WithUnifiedHeapVtable<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>);
    }

    #[inline]
    pub unsafe fn take_heap_snapshot(
        this: *mut Self,
        stack_state: EmbedderStackState,
        snapshot_mode: HeapSnapshotMode,
    ) -> *const HeapSnapshot {
        let heap_profiler = Isolate::get_heap_profiler(WithIsolateMixin::<
            WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
        ));
        let mut options = HeapSnapshotOptions::new();
        options.snapshot_mode = snapshot_mode;
        options.numerics_mode = NumericsMode::HideNumericValues;
        options.stack_state = stack_state;
        HeapProfiler::take_heap_snapshot(heap_profiler, &raw const options)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceSnapshotTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest),
    pub delete: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest),
    pub set_up: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest),
    pub test_body: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest),
    pub setup: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_WITH_CUSTOM_SPACE_SNAPSHOT_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapWithCustomSpaceSnapshotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapWithCustomSpaceSnapshotTestVtable {
        destroy: UnifiedHeapWithCustomSpaceSnapshotTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapWithCustomSpaceSnapshotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest {
    pub base: UnifiedHeapWithCustomSpaceSnapshotTest,
}

impl UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Ensure that only things held by Persistent handles will remain after GC.
        rt::object!(no_css = DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap(WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>::isolate_test_with_platform_with_cpp_heap_with_custom_space_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>))));
        // Allocate an object that will be thrown away by the GC, so that there's
        // somewhere for the compactor to move stuff to.
        rt::object!(trash = BasicPersistent::<CompactableGCed, StrongPersistentPolicy>::construct_compactable_g_ced(make_garbage_collected::<CompactableGCed, MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CompactableGCed, CompactableCustomSpace>, { CompactableCustomSpace::SPACE_INDEX }>(WithUnifiedHeapVtable::<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_154_VALUE.p() })));
        // Create the object which we'll actually test.
        rt::object!(gced = BasicPersistent::<CompactableHolder, StrongPersistentPolicy>::construct_compactable_holder(make_garbage_collected_3::<AllocationHandle, CompactableHolder>(WithUnifiedHeapVtable::<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>), WithUnifiedHeapVtable::<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_189_VALUE.p() })));
        // Release the persistent reference to the other object.
        BasicPersistent::<CompactableGCed, StrongPersistentPolicy>::release(trash);
        let original_pointer = BasicMemberCompactableGCed_2::get(
            &raw const (*BasicPersistent::<CompactableHolder, StrongPersistentPolicy>::arrow(gced)).object,
        ) as *mut rt::c_void;
        // This first snapshot should not trigger compaction of the cppgc heap because
        // the heap is still very small.
        let snapshot1 = UnifiedHeapWithCustomSpaceSnapshotTest::take_heap_snapshot(
            this as *mut UnifiedHeapWithCustomSpaceSnapshotTest,
            EmbedderStackState::NoHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot1, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        462,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_ptr::<CompactableGCed>(
                &raw mut gtest_ar,
                c"original_pointer".as_ptr(),
                c"gced->object.Get()".as_ptr(),
                &raw const original_pointer,
                &BasicMemberCompactableGCed_2::get(
                    &raw const (*BasicPersistent::<CompactableHolder, StrongPersistentPolicy>::arrow(gced)).object,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        463,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Manually run a GC with compaction. The GCed object should move.
        Compactor::enable_for_next_gc_for_testing(HeapBase::compactor(cpp_heap::CppHeap::from(Heap::cpp_heap(isolate::Isolate::heap(WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>::isolate_test_with_platform_with_cpp_heap_with_custom_space_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>)))) as *mut HeapBase));
        invoke_major_gc_with_gc_flag(WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>::isolate_test_with_platform_with_cpp_heap_with_custom_space_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>), GCFlag::ReduceMemoryFootprint);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_compactable_g_ced(
                &raw mut gtest_ar,
                c"original_pointer".as_ptr(),
                c"gced->object.Get()".as_ptr(),
                &raw const original_pointer,
                &BasicMemberCompactableGCed_2::get(
                    &raw const (*BasicPersistent::<CompactableHolder, StrongPersistentPolicy>::arrow(gced)).object,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        470,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // In the second heap snapshot, the moved object should still have the same
        // ID.
        let snapshot2 = UnifiedHeapWithCustomSpaceSnapshotTest::take_heap_snapshot(
            this as *mut UnifiedHeapWithCustomSpaceSnapshotTest,
            EmbedderStackState::NoHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot2, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        476,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        rt::local!(ids1, VectorU32Allocator);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                get_expected_name_compactable_g_ced(),
                rt::zeroed!(allocator<i8>),
            );
            get_ids(ids1, snapshot1, t.live());
        }
        let _ids1 = rt::guard(ids1);
        rt::local!(ids2, VectorU32Allocator);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                get_expected_name_compactable_g_ced(),
                rt::zeroed!(allocator<i8>),
            );
            get_ids(ids2, snapshot2, t.live());
        }
        let _ids2 = rt::guard(ids2);
        // Depending on build config, get_ids might have returned only the ID for the
        // CompactableGCed instance or it might have also returned the ID for the
        // CompactableHolder.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        VectorU32Allocator::size(ids1) == 1 || VectorU32Allocator::size(ids1) == 2
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ids1.size() == 1 || ids1.size() == 2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        sort_ptr___wrap_iter::<u32>(VectorU32Allocator::begin(ids1), VectorU32Allocator::end(ids1));
        sort_ptr___wrap_iter::<u32>(VectorU32Allocator::begin(ids2), VectorU32Allocator::end(ids2));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<VectorU32Allocator, VectorU32Allocator>(
                &raw mut gtest_ar,
                c"ids1".as_ptr(),
                c"ids2".as_ptr(),
                ids1,
                ids2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        487,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_WITH_CUSTOM_SPACE_SNAPSHOT_TEST_CONSISTENT_ID_AFTER_COMPACTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_with_custom_space_snapshot_test_consistent_id_after_compaction_test_test_info() {
    *UNIFIED_HEAP_WITH_CUSTOM_SPACE_SNAPSHOT_TEST_CONSISTENT_ID_AFTER_COMPACTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"UnifiedHeapWithCustomSpaceSnapshotTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ConsistentIdAfterCompaction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    439,
                );
                t_2.live()
            },
            get_type_id_unified_heap_with_custom_space_snapshot_test(),
            SuiteApiResolver::<UnifiedHeapWithCustomSpaceSnapshotTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                439,
            ),
            SuiteApiResolver::<UnifiedHeapWithCustomSpaceSnapshotTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                439,
            ),
            UniquePtrUnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest>>(TestFactoryImplVtable::<UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest>::new_unified_heap_with_custom_space_snapshot_test_consistent_id_after_compaction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapWithCustomSpaceSnapshotTest::construct(this as *mut UnifiedHeapWithCustomSpaceSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_WITH_CUSTOM_SPACE_SNAPSHOT_TEST_CONSISTENT_ID_AFTER_COMPACTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnifiedHeapWithCustomSpaceSnapshotTest::destroy(this as *mut UnifiedHeapWithCustomSpaceSnapshotTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest),
    pub delete: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest),
    pub set_up: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest),
    pub test_body: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_WITH_CUSTOM_SPACE_SNAPSHOT_TEST_CONSISTENT_ID_AFTER_COMPACTION_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTestVtable {
        destroy: UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(gced = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(make_garbage_collected::<GCed, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_249_VALUE.p() })));
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        494,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_CROSS_THREAD_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_g_ced(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        497,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppCrossThreadRootsName, GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_CROSS_THREAD_ROOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retained_by_cpp_cross_thread_root_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_CROSS_THREAD_ROOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RetainedByCppCrossThreadRoot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                490,
            ),
            UniquePtrUnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest>::new_unified_heap_snapshot_test_retained_by_cpp_cross_thread_root_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_CROSS_THREAD_ROOT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest),
    pub setup:
        unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_CROSS_THREAD_ROOT_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTestVtable {
        destroy: UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByStackRootsTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestRetainedByStackRootsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut gced: *mut GCed = std::ptr::null_mut::<GCed>();
        rt::store_volatile(&raw mut gced, make_garbage_collected::<GCed, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)));
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_STACK_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_g_ced(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        507,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppStackRootsName, GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"gced->GetHumanReadableName()".as_ptr(),
                c"GetExpectedName<GCed>()".as_ptr(),
                GCed::get_human_readable_name(rt::load_volatile::<*mut GCed>(&raw mut gced)),
                get_expected_name_g_ced(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        508,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_STACK_ROOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retained_by_stack_roots_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_STACK_ROOTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestRetainedByStackRootsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RetainedByStackRoots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    500,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                500,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                500,
            ),
            UniquePtrUnifiedHeapSnapshotTestRetainedByStackRootsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestRetainedByStackRootsTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestRetainedByStackRootsTest>::new_unified_heap_snapshot_test_retained_by_stack_roots_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestRetainedByStackRootsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_STACK_ROOTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByStackRootsTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByStackRootsTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByStackRootsTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByStackRootsTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByStackRootsTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByStackRootsTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByStackRootsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_STACK_ROOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestRetainedByStackRootsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainedByStackRootsTestVtable {
        destroy: UnifiedHeapSnapshotTestRetainedByStackRootsTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestRetainedByStackRootsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestRetainedByStackRootsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Keep keys alive in case we trigger GC during create_ephemeron_container.
        rt::scoped!(VectorEphemeronKey, keys = VectorEphemeronKey::new());
        let container = create_ephemeron_container(&raw mut keys, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        let backing = EphemeronContainer::backing(container);
        // Here we want to clear the vector of Persistents to demonstrate the keys are
        // kept alive just from the backing pointer on the stack.
        VectorEphemeronKey::clear_2(&raw mut keys);
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        524,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let heap_snapshot = snapshot as *mut heap_snapshot_generator::HeapSnapshot;
        let backing_entry = get_entry_for::<EphemeronContainerBacking>(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), heap_snapshot, backing);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backing_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const backing_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        531,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_retained_by_cpp_stack_root(
                        heap_snapshot,
                        backing_entry
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        532,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsRetainedByCppStackRoot(heap_snapshot, *backing_entry)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Because the backing is reachable from stack, the backing object has an edge
        // to each key in it, as well as an ephemeron edge to each value.
        {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"static_cast<int>(2 * EphemeronContainerBacking::kEphemeronCount)".as_ptr(),
                    c"backing_entry->children_count()".as_ptr(),
                    &((2 * EphemeronContainerBacking::EPHEMERON_COUNT) as i32),
                    &HeapEntry::children_count(backing_entry),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            536,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        for i in 0..EphemeronContainerBacking::EPHEMERON_COUNT {
            let key_entry = get_entry_for::<EphemeronKey>(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), heap_snapshot, EphemeronContainer::key(container, i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne::<HeapEntry>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"key_entry".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const key_entry,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            541,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            let value_entry = get_entry_for::<EphemeronValue>(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), heap_snapshot, EphemeronContainer::value(container, i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne::<HeapEntry>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"value_entry".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const value_entry,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            544,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            // The ephemeron container backing is reachable from stack, so the container
            // has an edge to all keys.
            let backing_to_key = find_first_edge_to(backing_entry, key_entry);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne::<HeapGraphEdge>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"backing_to_key".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const backing_to_key,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            550,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kElement".as_ptr(),
                    c"backing_to_key->type()".as_ptr(),
                    &HeapGraphEdgeType::Element,
                    &HeapGraphEdge::type_(backing_to_key),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            551,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            rt::object!(expected_name = basic_stringstream::construct());
            print_str(
                basic_ostream::shl_u32(
                    print_str(
                        basic_ostream::shl_u32(
                            print_str(
                                print_str(
                                    print_str(
                                        basic_ostream::shl_u32(
                                            print_str(
                                                print_str(
                                                    print_str(
                                                        (expected_name as *mut u8)
                                                            .add(offset_of!(basic_stringstream, vptr_16))
                                                            as *mut basic_ostream,
                                                        c" / part of key (".as_ptr(),
                                                    ),
                                                    HeapEntry::name(key_entry),
                                                ),
                                                c" @".as_ptr(),
                                            ),
                                            HeapEntry::id(key_entry),
                                        ),
                                        c") -> value (".as_ptr(),
                                    ),
                                    HeapEntry::name(value_entry),
                                ),
                                c" @".as_ptr(),
                            ),
                            HeapEntry::id(value_entry),
                        ),
                        c") pair in WeakMap (table @".as_ptr(),
                    ),
                    HeapEntry::id(backing_entry),
                ),
                c")".as_ptr(),
            );
            // Each key has an edge to its linked ephemeron value.
            let key_to_value = find_first_edge_to(key_entry, value_entry);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne::<HeapGraphEdge>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"key_to_value".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const key_to_value,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            562,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kInternal".as_ptr(),
                    c"key_to_value->type()".as_ptr(),
                    &HeapGraphEdgeType::Internal,
                    &HeapGraphEdge::type_(key_to_value),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            563,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        rt::temp!(t, basic_string<i8>);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                basic_string_view::<i8, CharTraitsI8>::from_s(HeapGraphEdge::name(key_to_value))
                                    .ends_with(<basic_string<i8>>::to_string_view({
                                        basic_stringstream::str(t.p(), expected_name);
                                        t.live()
                                    })),
                            ),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size: 68,
                                _of: std::marker::PhantomData,
                            },
                            565,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"std::string_view(key_to_value->name()).ends_with(expected_name.str())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // The backing also has an edge to the linked ephemeron value.
            let backing_to_value = find_first_edge_to(backing_entry, value_entry);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne::<HeapGraphEdge>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"backing_to_value".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const backing_to_value,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            570,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kInternal".as_ptr(),
                    c"backing_to_value->type()".as_ptr(),
                    &HeapGraphEdgeType::Internal,
                    &HeapGraphEdge::type_(backing_to_value),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            571,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        rt::temp!(t, basic_string<i8>);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                basic_string_view::<i8, CharTraitsI8>::from_s(HeapGraphEdge::name(backing_to_value))
                                    .ends_with(<basic_string<i8>>::to_string_view({
                                        basic_stringstream::str(t.p(), expected_name);
                                        t.live()
                                    })),
                            ),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size: 68,
                                _of: std::marker::PhantomData,
                            },
                            573,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"std::string_view(backing_to_value->name()) .ends_with(expected_name.str())"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_REACHABLE_FROM_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_ephemeron_container_reachable_from_stack_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_REACHABLE_FROM_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EphemeronContainerReachableFromStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                511,
            ),
            UniquePtrUnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest>::new_unified_heap_snapshot_test_ephemeron_container_reachable_from_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_REACHABLE_FROM_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_REACHABLE_FROM_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTestVtable {
        destroy: UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorEphemeronKey, keys = VectorEphemeronKey::new());
        rt::object!(container = BasicPersistent::<EphemeronContainer, StrongPersistentPolicy>::construct_ephemeron_container(create_ephemeron_container(&raw mut keys, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_572_VALUE.p() })));
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::NoHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        let heap_snapshot = snapshot as *mut heap_snapshot_generator::HeapSnapshot;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_const::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"GetEntryByName(heap_snapshot, kExpectedCppStackRootsName)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                get_entry_by_name(
                    heap_snapshot,
                    EXPECTED_CPP_STACK_ROOTS_NAME.p() as *const i8,
                    optional::<HeapEntryType>::from_nullopt_t_heap_entry_type(NULLOPT),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        587,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let backing_entry = get_entry_for::<EphemeronContainerBacking>(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), heap_snapshot, EphemeronContainer::backing(BasicPersistent::<EphemeronContainer, StrongPersistentPolicy>::arrow(container)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backing_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const backing_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        591,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // The ephemeron container backing now gets ephemeron edges to values even
        // when not reachable from stack.
        {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"static_cast<int>(EphemeronContainerBacking::kEphemeronCount)".as_ptr(),
                    c"backing_entry->children_count()".as_ptr(),
                    &(EphemeronContainerBacking::EPHEMERON_COUNT as i32),
                    &HeapEntry::children_count(backing_entry),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            595,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        for i in 0..EphemeronContainerBacking::EPHEMERON_COUNT {
            let key_entry = get_entry_for::<EphemeronKey>(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), heap_snapshot, EphemeronContainer::key(BasicPersistent::<EphemeronContainer, StrongPersistentPolicy>::arrow(container), i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne::<HeapEntry>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"key_entry".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const key_entry,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            600,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            let value_entry = get_entry_for::<EphemeronValue>(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), heap_snapshot, EphemeronContainer::value(BasicPersistent::<EphemeronContainer, StrongPersistentPolicy>::arrow(container), i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne::<HeapEntry>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"value_entry".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const value_entry,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            603,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            rt::object!(expected_name = basic_stringstream::construct());
            print_str(
                basic_ostream::shl_u32(
                    print_str(
                        basic_ostream::shl_u32(
                            print_str(
                                print_str(
                                    print_str(
                                        basic_ostream::shl_u32(
                                            print_str(
                                                print_str(
                                                    print_str(
                                                        (expected_name as *mut u8)
                                                            .add(offset_of!(basic_stringstream, vptr_16))
                                                            as *mut basic_ostream,
                                                        c" / part of key (".as_ptr(),
                                                    ),
                                                    HeapEntry::name(key_entry),
                                                ),
                                                c" @".as_ptr(),
                                            ),
                                            HeapEntry::id(key_entry),
                                        ),
                                        c") -> value (".as_ptr(),
                                    ),
                                    HeapEntry::name(value_entry),
                                ),
                                c" @".as_ptr(),
                            ),
                            HeapEntry::id(value_entry),
                        ),
                        c") pair in WeakMap (table @".as_ptr(),
                    ),
                    HeapEntry::id(backing_entry),
                ),
                c")".as_ptr(),
            );
            // Each key has an edge to its linked ephemeron value.
            let key_to_value = find_first_edge_to(key_entry, value_entry);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne::<HeapGraphEdge>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"key_to_value".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const key_to_value,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            614,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kInternal".as_ptr(),
                    c"key_to_value->type()".as_ptr(),
                    &HeapGraphEdgeType::Internal,
                    &HeapGraphEdge::type_(key_to_value),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            615,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        rt::temp!(t, basic_string<i8>);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                basic_string_view::<i8, CharTraitsI8>::from_s(HeapGraphEdge::name(key_to_value))
                                    .ends_with(<basic_string<i8>>::to_string_view({
                                        basic_stringstream::str(t.p(), expected_name);
                                        t.live()
                                    })),
                            ),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size: 68,
                                _of: std::marker::PhantomData,
                            },
                            617,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"std::string_view(key_to_value->name()).ends_with(expected_name.str())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // The backing also has an edge to the linked ephemeron value.
            let backing_to_value = find_first_edge_to(backing_entry, value_entry);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne::<HeapGraphEdge>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"backing_to_value".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const backing_to_value,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            622,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kInternal".as_ptr(),
                    c"backing_to_value->type()".as_ptr(),
                    &HeapGraphEdgeType::Internal,
                    &HeapGraphEdge::type_(backing_to_value),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            623,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        rt::temp!(t, basic_string<i8>);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                basic_string_view::<i8, CharTraitsI8>::from_s(HeapGraphEdge::name(backing_to_value))
                                    .ends_with(<basic_string<i8>>::to_string_view({
                                        basic_stringstream::str(t.p(), expected_name);
                                        t.live()
                                    })),
                            ),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size: 68,
                                _of: std::marker::PhantomData,
                            },
                            625,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"std::string_view(backing_to_value->name()) .ends_with(expected_name.str())"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_NOT_REACHABLE_FROM_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_ephemeron_container_not_reachable_from_stack_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_NOT_REACHABLE_FROM_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EphemeronContainerNotReachableFromStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                577,
            ),
            UniquePtrUnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest>::new_unified_heap_snapshot_test_ephemeron_container_not_reachable_from_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_NOT_REACHABLE_FROM_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_NOT_REACHABLE_FROM_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTestVtable {
        destroy: UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
        )));
        let context = Context::make(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(
            traced = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                ),
                Object::make(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                ))
            )
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        639,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_STACK_TRACED_HANDLES_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"Object".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        642,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppStackTracedHandlesName, \"Object\"})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_STACK_ROOT_TRACED_REFERENCE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retained_by_cpp_stack_root_traced_reference_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_STACK_ROOT_TRACED_REFERENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RetainedByCppStackRootTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    629,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                629,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                629,
            ),
            UniquePtrUnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest>::new_unified_heap_snapshot_test_retained_by_cpp_stack_root_traced_reference_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_STACK_ROOT_TRACED_REFERENCE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_STACK_ROOT_TRACED_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTestVtable {
        destroy: UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithTracedReference {
    pub v8_object: TracedReference<Object>,
}

impl GCedWithTracedReference {
    #[inline]
    pub unsafe fn new() -> Self { Self { v8_object: TracedReference::<Object>::new() } }
}

impl New for GCedWithTracedReference {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithTracedReference::new() }
}

impl GCedWithTracedReference {
    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Object>, TraceTrait<TracedReference<Object>>>(
            v,
            &raw const (*this).v8_object,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestNoWeakTracedReferenceTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestNoWeakTracedReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
        )));
        let context = Context::make(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let mut gced: *mut GCedWithTracedReference = std::ptr::null_mut::<GCedWithTracedReference>();
        rt::store_volatile(&raw mut gced, make_garbage_collected::<GCedWithTracedReference, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithTracedReference, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)));
        TracedReference::<Object>::reset(
            &raw mut (*rt::load_volatile::<*mut GCedWithTracedReference>(&raw mut gced)).v8_object,
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            &Object::make(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            )),
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::NoHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        668,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_STACK_TRACED_HANDLES_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"Object".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: false,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        671,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppStackTracedHandlesName, \"Object\"})".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"(Traced handles)".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"Object".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: false,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        673,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, \"(Traced handles)\", \"Object\"})".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_NO_WEAK_TRACED_REFERENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_no_weak_traced_reference_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_NO_WEAK_TRACED_REFERENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestNoWeakTracedReferenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoWeakTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    657,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                657,
            ),
            UniquePtrUnifiedHeapSnapshotTestNoWeakTracedReferenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestNoWeakTracedReferenceTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestNoWeakTracedReferenceTest>::new_unified_heap_snapshot_test_no_weak_traced_reference_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestNoWeakTracedReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_NO_WEAK_TRACED_REFERENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestNoWeakTracedReferenceTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestNoWeakTracedReferenceTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestNoWeakTracedReferenceTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestNoWeakTracedReferenceTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestNoWeakTracedReferenceTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestNoWeakTracedReferenceTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestNoWeakTracedReferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_NO_WEAK_TRACED_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestNoWeakTracedReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestNoWeakTracedReferenceTestVtable {
        destroy: UnifiedHeapSnapshotTestNoWeakTracedReferenceTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestNoWeakTracedReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestNoWeakTracedReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(base_without_name = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(make_garbage_collected::<BaseWithoutName, MakeGarbageCollectedTraitInternalAllocationDispatcher<BaseWithoutName, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_112_VALUE.p() })));
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        680,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_base_without_name(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        683,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        check_size(
            snapshot,
            get_expected_name_base_without_name(),
            get_cpp_size::<BaseWithoutName>(BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::get(
                base_without_name,
            )),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GetExtraNativeBytes(snapshot)".as_ptr(),
                &0,
                &get_extra_native_bytes(snapshot),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        686,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITH_INTERNAL_DETAILS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retaining_unnamed_type_with_internal_details_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITH_INTERNAL_DETAILS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RetainingUnnamedTypeWithInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    676,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                676,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                676,
            ),
            UniquePtrUnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest>::new_unified_heap_snapshot_test_retaining_unnamed_type_with_internal_details_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITH_INTERNAL_DETAILS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITH_INTERNAL_DETAILS_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTestVtable {
        destroy: UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(base_without_name = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(make_garbage_collected::<BaseWithoutName, MakeGarbageCollectedTraitInternalAllocationDispatcher<BaseWithoutName, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_263_VALUE.p() })));
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::Regular,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        695,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_base_without_name(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        698,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        check_size(
            snapshot,
            get_expected_name_base_without_name(),
            get_cpp_size::<BaseWithoutName>(BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::get(
                base_without_name,
            )),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GetExtraNativeBytes(snapshot)".as_ptr(),
                &0,
                &get_extra_native_bytes(snapshot),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        701,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITHOUT_INTERNAL_DETAILS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retaining_unnamed_type_without_internal_details_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITHOUT_INTERNAL_DETAILS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RetainingUnnamedTypeWithoutInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    689,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                689,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                689,
            ),
            UniquePtrUnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest>::new_unified_heap_snapshot_test_retaining_unnamed_type_without_internal_details_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITHOUT_INTERNAL_DETAILS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITHOUT_INTERNAL_DETAILS_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTestVtable {
        destroy: UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(base_without_name = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(make_garbage_collected::<BaseWithoutName, MakeGarbageCollectedTraitInternalAllocationDispatcher<BaseWithoutName, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_12_VALUE.p() })));
        let a = make_garbage_collected::<GCed, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)) as *mut BaseWithoutName;
        BasicMemberBaseWithoutName::assign_ptr(
            &raw mut (*BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::arrow(base_without_name)).next,
            a,
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::Regular,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        712,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 4]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a_2 = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a_2,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a_2.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a_2.add(2),
                                    get_expected_name_base_without_name(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a_2.add(3),
                                    get_expected_name_g_ced(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 4,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        716,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>(), GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        check_size(
            snapshot,
            get_expected_name_base_without_name(),
            get_cpp_size::<BaseWithoutName>(BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::get(
                base_without_name,
            )),
        );
        check_size(
            snapshot,
            get_expected_name_g_ced(),
            get_cpp_size::<BaseWithoutName>(BasicMemberBaseWithoutName::get(
                &raw const (*BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::arrow(base_without_name)).next,
            )),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GetExtraNativeBytes(snapshot)".as_ptr(),
                &0,
                &get_extra_native_bytes(snapshot),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        721,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_NAMED_THROUGH_UNNAMED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retaining_named_through_unnamed_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_NAMED_THROUGH_UNNAMED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RetainingNamedThroughUnnamed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    704,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                704,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                704,
            ),
            UniquePtrUnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest>::new_unified_heap_snapshot_test_retaining_named_through_unnamed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_NAMED_THROUGH_UNNAMED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest),
    pub setup:
        unsafe fn(*mut UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_NAMED_THROUGH_UNNAMED_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTestVtable {
        destroy: UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestPendingCallStackTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestPendingCallStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test ensures that the algorithm handles references into the current call
        // stack.
        //
        // Graph:
        //   Persistent -> BaseWithoutName (2) <-> BaseWithoutName (1) -> GCed (3)
        //
        // Visitation order is (1)->(2)->(3) which is a corner case, as when following
        // back from (2)->(1) the object in (1) is already visited and will only later
        // be marked as visible.
        let first = make_garbage_collected::<BaseWithoutName, MakeGarbageCollectedTraitInternalAllocationDispatcher<BaseWithoutName, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        let second = make_garbage_collected::<BaseWithoutName, MakeGarbageCollectedTraitInternalAllocationDispatcher<BaseWithoutName, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        BasicMemberBaseWithoutName::assign_ptr(&raw mut (*first).next, second);
        BasicMemberBaseWithoutName::assign_ptr(
            &raw mut (*BasicMemberBaseWithoutName::arrow(&raw const (*first).next)).next,
            first,
        );
        let third = make_garbage_collected::<GCed, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        BasicMemberBaseWithoutName::assign_ptr(&raw mut (*first).next2, third as *mut BaseWithoutName);
        rt::object!(
            holder = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(
                second,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_453_VALUE.p() })
            )
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::Regular,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        747,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 5]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_base_without_name(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(3),
                                    get_expected_name_base_without_name(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(4),
                                    get_expected_name_g_ced(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 5,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        752,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>(), GetExpectedName<BaseWithoutName>(), GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        check_size(snapshot, get_expected_name_base_without_name(), get_cpp_size::<BaseWithoutName>(first));
        check_size(snapshot, get_expected_name_g_ced(), get_cpp_size::<GCed>(third));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GetExtraNativeBytes(snapshot)".as_ptr(),
                &0,
                &get_extra_native_bytes(snapshot),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        755,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_PENDING_CALL_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_pending_call_stack_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_PENDING_CALL_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestPendingCallStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PendingCallStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    724,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                724,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                724,
            ),
            UniquePtrUnifiedHeapSnapshotTestPendingCallStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestPendingCallStackTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestPendingCallStackTest>::new_unified_heap_snapshot_test_pending_call_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestPendingCallStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_PENDING_CALL_STACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestPendingCallStackTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestPendingCallStackTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestPendingCallStackTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestPendingCallStackTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestPendingCallStackTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestPendingCallStackTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestPendingCallStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_PENDING_CALL_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestPendingCallStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestPendingCallStackTestVtable {
        destroy: UnifiedHeapSnapshotTestPendingCallStackTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestPendingCallStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestPendingCallStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestReferenceToFinishedSCCTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestReferenceToFinishedSCCTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test ensures that the algorithm handles reference into an already finished
        // SCC that is marked as hidden whereas the current SCC would resolve to
        // visible.
        //
        // Graph:
        //   Persistent -> BaseWithoutName (1)
        //   Persistent -> BaseWithoutName (2)
        //                        + <-> BaseWithoutName (3) -> BaseWithoutName (1)
        //                        + -> GCed (4)
        //
        // Visitation order (1)->(2)->(3)->(1) which is a corner case as (3) would set
        // a dependency on (1) which is hidden. Instead (3) should set a dependency on
        // (2) as (1) resolves to hidden whereas (2) resolves to visible. The test
        // ensures that resolved hidden dependencies are ignored.
        rt::object!(hidden_holder = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(make_garbage_collected::<BaseWithoutName, MakeGarbageCollectedTraitInternalAllocationDispatcher<BaseWithoutName, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_247_VALUE.p() })));
        let first = make_garbage_collected::<BaseWithoutName, MakeGarbageCollectedTraitInternalAllocationDispatcher<BaseWithoutName, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        let second = make_garbage_collected::<BaseWithoutName, MakeGarbageCollectedTraitInternalAllocationDispatcher<BaseWithoutName, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        BasicMemberBaseWithoutName::assign_ptr(&raw mut (*first).next, second);
        {
            rt::local!(
                t = BasicMemberBaseWithoutName::construct_from_base_without_name(BasicPersistent::<
                    BaseWithoutName,
                    StrongPersistentPolicy,
                >::deref(
                    hidden_holder
                ))
            );
            BasicMemberBaseWithoutName::assign_move(&raw mut (*second).next, t);
        }
        BasicMemberBaseWithoutName::assign_ptr(&raw mut (*second).next2, first);
        BasicMemberBaseWithoutName::assign_ptr(&raw mut (*first).next2, make_garbage_collected::<GCed, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)) as *mut BaseWithoutName);
        rt::object!(
            holder = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(
                first,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_194_VALUE.p() })
            )
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::Regular,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        787,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 6]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_base_without_name(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(3),
                                    get_expected_name_base_without_name(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(4),
                                    get_expected_name_base_without_name(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(5),
                                    get_expected_name_g_ced(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 6,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        792,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>(), GetExpectedName<BaseWithoutName>(), GetExpectedName<BaseWithoutName>(), GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_REFERENCE_TO_FINISHED_SCC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_reference_to_finished_scc_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_REFERENCE_TO_FINISHED_SCC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestReferenceToFinishedSCCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReferenceToFinishedSCC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    758,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                758,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                758,
            ),
            UniquePtrUnifiedHeapSnapshotTestReferenceToFinishedSCCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestReferenceToFinishedSCCTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestReferenceToFinishedSCCTest>::new_unified_heap_snapshot_test_reference_to_finished_scc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestReferenceToFinishedSCCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_REFERENCE_TO_FINISHED_SCC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestReferenceToFinishedSCCTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestReferenceToFinishedSCCTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestReferenceToFinishedSCCTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestReferenceToFinishedSCCTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestReferenceToFinishedSCCTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestReferenceToFinishedSCCTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestReferenceToFinishedSCCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_REFERENCE_TO_FINISHED_SCC_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestReferenceToFinishedSCCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestReferenceToFinishedSCCTestVtable {
        destroy: UnifiedHeapSnapshotTestReferenceToFinishedSCCTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestReferenceToFinishedSCCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestReferenceToFinishedSCCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithJSRef {
    pub vptr: *const rt::Table,
    pub v8_object: TracedReference<Object>,
    pub detachedness: NodeDetachedness,
}

impl GCedWithJSRef {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const G_CED_WITH_JS_REF_VTABLE.0.0.slots as *const rt::Table,
            v8_object: TracedReference::<Object>::new(),
            detachedness: NodeDetachedness::Unknown,
        }
    }
}

impl New for GCedWithJSRef {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithJSRef::new() }
}

pub static G_CED_WITH_JS_REF_EXPECTED_NAME: rt::Const<[i8; 51]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::GCedWithJSRef"));

impl GCedWithJSRef {
    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Object>, TraceTrait<TracedReference<Object>>>(
            v,
            &raw const (*this).v8_object,
        );
    }

    #[inline]
    pub unsafe fn set_v8_object(this: *mut Self, isolate: *mut Isolate, object: Local<Object>) {
        TracedReference::<Object>::reset(&raw mut (*this).v8_object, isolate, &raw const object);
    }

    #[inline]
    pub unsafe fn wrapper(this: *mut Self) -> *mut TracedReference<Object> { &raw mut (*this).v8_object }

    #[inline]
    pub unsafe fn set_detachedness(this: *mut Self, detachedness: NodeDetachedness) {
        (*this).detachedness = detachedness;
    }

    #[inline]
    pub unsafe fn detachedness(this: *const Self) -> NodeDetachedness { (*this).detachedness }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithJSRefVtable {
    pub trace: unsafe fn(*const GCedWithJSRef, *mut Visitor),
}

pub static G_CED_WITH_JS_REF_VTABLE: rt::Const<(rt::VTable<GCedWithJSRefVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithJSRefVtable { trace: GCedWithJSRef::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsTestingScope {
    pub isolate: *mut Isolate,
    pub handle_scope: HandleScope,
    pub context: Local<Context>,
    pub context_scope: ContextScope,
}

impl JsTestingScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ContextScope::destroy(&raw mut (*this).context_scope);
        HandleScope::destroy(&raw mut (*this).handle_scope);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).handle_scope = HandleScope::new(isolate);
        (*this).context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        ContextScope::construct(&raw mut (*this).context_scope, (*this).context);
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Local<Context> { (*this).context }
}

impl rt::Destroy for JsTestingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsTestingScope) { JsTestingScope::destroy(this) }
}

pub unsafe fn setup_wrapper_wrappable_pair(
    ret: *mut BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>,
    testing_scope: *mut JsTestingScope,
    allocation_handle: *mut AllocationHandle,
    name: *const i8,
    detachedness: NodeDetachedness,
) {
    BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::construct_g_ced_with_js_ref(
        ret,
        make_garbage_collected::<
            GCedWithJSRef,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithJSRef, { CanContainMixins::No as i32 }>,
            0,
        >(allocation_handle),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_549_VALUE.p() }),
    );
    let _gc_w_js_ref = rt::guard(ret);
    let wrapper_object = WrapperHelper::create_wrapper(
        JsTestingScope::context(testing_scope),
        BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::get(ret) as *mut rt::c_void,
        name,
    );
    GCedWithJSRef::set_v8_object(
        BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::arrow(ret),
        JsTestingScope::isolate(testing_scope),
        wrapper_object,
    );
    GCedWithJSRef::set_detachedness(BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::arrow(ret), detachedness);
    core::mem::forget(_gc_w_js_ref);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test ensures that a C++->JS reference forces an object to be visible in the
        // snapshot.
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap
            ))
        );
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), c"LeafJSObject".as_ptr(), NodeDetachedness::Unknown));
        // Reset the JS->C++ ref or otherwise the nodes would be merged.
        WrapperHelper::reset_wrappable_connection(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            BasicTracedReference::<Object>::get(
                GCedWithJSRef::wrapper(BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::arrow(gc_w_js_ref))
                    as *const BasicTracedReference<Object>,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
            ),
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::Regular,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        871,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 4]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_g_ced_with_js_ref(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(3),
                                    c"LeafJSObject".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 4,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            true,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        876,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath(*snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), \"LeafJSObject\"}, true)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_JS_REFERENCE_FORCES_VISIBLE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_js_reference_forces_visible_object_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_JS_REFERENCE_FORCES_VISIBLE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSReferenceForcesVisibleObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    859,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                859,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                859,
            ),
            UniquePtrUnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest>,
                >(TestFactoryImplVtable::<
                    UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest,
                >::new_unified_heap_snapshot_test_js_reference_forces_visible_object_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_JS_REFERENCE_FORCES_VISIBLE_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest),
    pub setup:
        unsafe fn(*mut UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_JS_REFERENCE_FORCES_VISIBLE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTestVtable {
        destroy: UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithUnifiedHeapSnapshot::test_merged_wrapper_node(
            this as *mut WithUnifiedHeapSnapshot,
            HeapSnapshotMode::ExposeInternals,
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITH_INTERNAL_DETAILS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_merged_wrapper_node_with_internal_details_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITH_INTERNAL_DETAILS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergedWrapperNodeWithInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    915,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                915,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                915,
            ),
            UniquePtrUnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest>::new_unified_heap_snapshot_test_merged_wrapper_node_with_internal_details_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITH_INTERNAL_DETAILS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITH_INTERNAL_DETAILS_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTestVtable {
        destroy: UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithUnifiedHeapSnapshot::test_merged_wrapper_node(
            this as *mut WithUnifiedHeapSnapshot,
            HeapSnapshotMode::Regular,
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITHOUT_INTERNAL_DETAILS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_merged_wrapper_node_without_internal_details_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITHOUT_INTERNAL_DETAILS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergedWrapperNodeWithoutInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    919,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                919,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                919,
            ),
            UniquePtrUnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest>::new_unified_heap_snapshot_test_merged_wrapper_node_without_internal_details_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITHOUT_INTERNAL_DETAILS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITHOUT_INTERNAL_DETAILS_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTestVtable {
        destroy: UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachednessHandler {
    pub _empty: u8,
}

impl DetachednessHandler {
    #[inline]
    pub unsafe fn get_detachedness(
        isolate: *mut Isolate,
        v8_value: *const Local<Value>,
        p3: u16,
        p4: *mut rt::c_void,
    ) -> NodeDetachedness {
        *CALLBACK_COUNT.p() = (*CALLBACK_COUNT.p()).wrapping_add(1);
        GCedWithJSRef::detachedness(WrapperHelper::unwrap_as::<GCedWithJSRef>(isolate, (*v8_value).as_()))
    }

    pub unsafe fn get_detachedness_plain(
        p0: *mut Isolate,
        p1: *const Local<Value>,
        p2: u16,
        p3: *mut rt::c_void,
    ) -> u8 {
        Self::get_detachedness(p0, p1, p2, p3) as u8
    }

    #[inline]
    pub unsafe fn reset() { *CALLBACK_COUNT.p() = 0; }
}

pub static CALLBACK_COUNT: rt::Global<usize> = rt::Global::new(0);

pub const EXPECTED_DETACHED_VALUE_FOR_UNKNOWN: u8 = NodeDetachedness::Unknown as u8;

pub static EXPECTED_DETACHED_VALUE_FOR_UNKNOWN_STATIC: rt::Const<u8> =
    rt::Const::new(EXPECTED_DETACHED_VALUE_FOR_UNKNOWN);

pub const EXPECTED_DETACHED_VALUE_FOR_ATTACHED: u8 = NodeDetachedness::Attached as u8;

pub static EXPECTED_DETACHED_VALUE_FOR_ATTACHED_STATIC: rt::Const<u8> =
    rt::Const::new(EXPECTED_DETACHED_VALUE_FOR_ATTACHED);

pub const EXPECTED_DETACHED_VALUE_FOR_DETACHED: u8 = NodeDetachedness::Detached as u8;

pub static EXPECTED_DETACHED_VALUE_FOR_DETACHED_STATIC: rt::Const<u8> =
    rt::Const::new(EXPECTED_DETACHED_VALUE_FOR_DETACHED);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let heap_profiler = Isolate::get_heap_profiler(isolate);
        HeapProfiler::set_get_detachedness_callback(
            heap_profiler,
            Some(DetachednessHandler::get_detachedness_plain),
            std::ptr::null_mut::<rt::c_void>(),
        );
        // Test ensures that objects that are retained by a JS reference are obtained
        // by the get_detached_js_wrapper_objects() function
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap
            ))
        );
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), c"Obj".as_ptr(), NodeDetachedness::Detached));
        // Ensure we are obtaining a Detached Wrapper
        let _cmp: bool = {
            rt::temp!(t, VectorValueLocalAllocator);
            HeapProfiler::get_detached_js_wrapper_objects(t.p(), heap_profiler);
            cmp_eq_impl_i32_usize(1, VectorValueLocalAllocator::size(t.live()))
        };
        rt::check!(_cmp, v8_fatal, c"1 == heap_profiler->GetDetachedJSWrapperObjects().size()");
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref_not_detached = setup_wrapper_wrappable_pair(testing_scope, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), c"Obj".as_ptr(), NodeDetachedness::Attached));
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref_unknown = setup_wrapper_wrappable_pair(testing_scope, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), c"Obj".as_ptr(), NodeDetachedness::Unknown));
        // Ensure we are only obtaining Wrappers that are Detached
        let _cmp: bool = {
            rt::temp!(t, VectorValueLocalAllocator);
            HeapProfiler::get_detached_js_wrapper_objects(t.p(), heap_profiler);
            cmp_eq_impl_i32_usize(1, VectorValueLocalAllocator::size(t.live()))
        };
        rt::check!(_cmp, v8_fatal, c"1 == heap_profiler->GetDetachedJSWrapperObjects().size()");
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref2 = setup_wrapper_wrappable_pair(testing_scope, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), c"Obj".as_ptr(), NodeDetachedness::Detached));
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref3 = setup_wrapper_wrappable_pair(testing_scope, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), c"Obj".as_ptr(), NodeDetachedness::Detached));
        // Ensure we are obtaining all Detached Wrappers
        let _cmp: bool = {
            rt::temp!(t, VectorValueLocalAllocator);
            HeapProfiler::get_detached_js_wrapper_objects(t.p(), heap_profiler);
            cmp_eq_impl_i32_usize(3, VectorValueLocalAllocator::size(t.live()))
        };
        rt::check!(_cmp, v8_fatal, c"3 == heap_profiler->GetDetachedJSWrapperObjects().size()");
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_DETACHED_OBJECTS_RETAINED_BY_JS_REFERENCE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_detached_objects_retained_by_js_reference_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_DETACHED_OBJECTS_RETAINED_BY_JS_REFERENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DetachedObjectsRetainedByJSReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    952,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                952,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                952,
            ),
            UniquePtrUnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest>::new_unified_heap_snapshot_test_detached_objects_retained_by_js_reference_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_DETACHED_OBJECTS_RETAINED_BY_JS_REFERENCE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_DETACHED_OBJECTS_RETAINED_BY_JS_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTestVtable {
        destroy: UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test ensures that C++ objects with TracedReference have their V8 objects
        // not merged and queried for detachedness if the backreference is invalid.
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap
            ))
        );
        // Marking the object as attached. The check below queries for unknown, making
        // sure that the state is not propagated.
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), c"MergedObject".as_ptr(), NodeDetachedness::Attached));
        DetachednessHandler::reset();
        HeapProfiler::set_get_detachedness_callback(
            Isolate::get_heap_profiler(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            )),
            Some(DetachednessHandler::get_detachedness_plain),
            std::ptr::null_mut::<rt::c_void>(),
        );
        WrapperHelper::reset_wrappable_connection(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            BasicTracedReference::<Object>::get(
                GCedWithJSRef::wrapper(BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::arrow(gc_w_js_ref))
                    as *const BasicTracedReference<Object>,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
            ),
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"DetachednessHandler::callback_count".as_ptr(),
                &0,
                CALLBACK_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1003,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1004,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_g_ced_with_js_ref(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1010,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath(*snapshot, { kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), })".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        for_each_entry_with_name::<UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTestTestBodyClosure>(
            snapshot,
            get_expected_name_g_ced_with_js_ref(),
            UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_NO_TRIGGER_FOR_STAND_ALONE_TRACED_REFERENCE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_no_trigger_for_stand_alone_traced_reference_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_NO_TRIGGER_FOR_STAND_ALONE_TRACED_REFERENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoTriggerForStandAloneTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    988,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                988,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                988,
            ),
            UniquePtrUnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest>::new_unified_heap_snapshot_test_no_trigger_for_stand_alone_traced_reference_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTestTestBodyClosure {
    pub _empty: u8,
}

impl UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"kExpectedDetachedValueForUnknown".as_ptr(),
                c"entry.detachedness()".as_ptr(),
                EXPECTED_DETACHED_VALUE_FOR_UNKNOWN_STATIC.p(),
                &HeapEntry::detachedness(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1013,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_NO_TRIGGER_FOR_STAND_ALONE_TRACED_REFERENCE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_NO_TRIGGER_FOR_STAND_ALONE_TRACED_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTestVtable {
        destroy: UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTestTestBodyClosure::call(this, entry)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test ensures that objects with JS references that have a valid back
        // reference set do have their detachedness state queried and set (attached
        // version).
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap
            ))
        );
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), c"MergedObject".as_ptr(), NodeDetachedness::Attached));
        DetachednessHandler::reset();
        HeapProfiler::set_get_detachedness_callback(
            Isolate::get_heap_profiler(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            )),
            Some(DetachednessHandler::get_detachedness_plain),
            std::ptr::null_mut::<rt::c_void>(),
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"DetachednessHandler::callback_count".as_ptr(),
                &1,
                CALLBACK_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1029,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1030,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_g_ced_with_js_ref(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1036,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath(*snapshot, { kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), })".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        for_each_entry_with_name::<UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTestTestBodyClosure>(
            snapshot,
            get_expected_name_g_ced_with_js_ref(),
            UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_ATTACHED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_trigger_detachedness_callback_setting_attached_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_ATTACHED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TriggerDetachednessCallbackSettingAttached".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1017,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1017,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1017,
            ),
            UniquePtrUnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest>::new_unified_heap_snapshot_test_trigger_detachedness_callback_setting_attached_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTestTestBodyClosure {
    pub _empty: u8,
}

impl UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"kExpectedDetachedValueForAttached".as_ptr(),
                c"entry.detachedness()".as_ptr(),
                EXPECTED_DETACHED_VALUE_FOR_ATTACHED_STATIC.p(),
                &HeapEntry::detachedness(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1039,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_ATTACHED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_ATTACHED_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTestVtable {
        destroy: UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTestTestBodyClosure::call(this, entry)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test ensures that objects with JS references that have a valid back
        // reference set do have their detachedness state queried and set (detached
        // version).
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap
            ))
        );
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), c"MergedObject".as_ptr(), NodeDetachedness::Detached));
        DetachednessHandler::reset();
        HeapProfiler::set_get_detachedness_callback(
            Isolate::get_heap_profiler(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            )),
            Some(DetachednessHandler::get_detachedness_plain),
            std::ptr::null_mut::<rt::c_void>(),
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"DetachednessHandler::callback_count".as_ptr(),
                &1,
                CALLBACK_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1055,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1056,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_g_ced_with_js_ref(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1062,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath(*snapshot, { kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), })".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        for_each_entry_with_name::<UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTestTestBodyClosure>(
            snapshot,
            get_expected_name_g_ced_with_js_ref(),
            UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_DETACHED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_trigger_detachedness_callback_setting_detached_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_DETACHED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TriggerDetachednessCallbackSettingDetached".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1043,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1043,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1043,
            ),
            UniquePtrUnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest>::new_unified_heap_snapshot_test_trigger_detachedness_callback_setting_detached_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTestTestBodyClosure {
    pub _empty: u8,
}

impl UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"kExpectedDetachedValueForDetached".as_ptr(),
                c"entry.detachedness()".as_ptr(),
                EXPECTED_DETACHED_VALUE_FOR_DETACHED_STATIC.p(),
                &HeapEntry::detachedness(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1065,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_DETACHED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_DETACHED_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTestVtable {
        destroy: UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTestTestBodyClosure::call(this, entry)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedContext {
    pub base: NameProvider,
    /// This is needed to merge the nodes in the heap snapshot.
    pub object: TracedReference<Object>,
    pub context: TracedReference<Context>,
    pub detachedness: NodeDetachedness,
}

impl WrappedContext {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameProvider::destroy(this as *mut NameProvider); }
}

pub static WRAPPED_CONTEXT_EXPECTED_NAME: rt::Const<[i8; 21]> = rt::Const::new(rt::chars(b"cppgc WrappedContext"));

impl WrappedContext {
    /// Cycle:
    /// Context -> EmbdderData -> WrappedContext JS object -> WrappedContext cppgc
    /// object -> Context
    #[inline]
    pub unsafe fn make(ret: *mut BasicPersistent<Self, StrongPersistentPolicy>, mut isolate: *mut Isolate) {
        let mut context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut obj =
            WrapperHelper::create_wrapper(context, std::ptr::null_mut::<rt::c_void>(), c"js WrappedContext".as_ptr());
        Context::set_embedder_data_v3(
            Local::<Context>::arrow(&raw const context),
            Self::CONTEXT_DATA_INDEX,
            Local::<Data>::from_local_object(obj),
        );
        BasicPersistent::<Self, StrongPersistentPolicy>::construct_wrapped_context(
            ret,
            make_garbage_collected_allocation_handle_7::<
                *mut Isolate,
                Local<Object>,
                Local<Context>,
                Self,
                *mut Local<Object>,
                *mut Local<Context>,
            >(
                CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate)),
                &raw mut isolate,
                &raw mut obj,
                &raw mut context,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_399_VALUE.p() }),
        );
        let _ref = rt::guard(ret);
        WrapperHelper::set_wrappable_connection(
            isolate,
            obj,
            BasicPersistent::<Self, StrongPersistentPolicy>::get(ret) as *mut rt::c_void,
        );
        core::mem::forget(_ref);
    }

    #[inline]
    pub unsafe fn get_detachedness(
        isolate: *mut Isolate,
        v8_value: Local<Value>,
        p3: u16,
        p4: *mut rt::c_void,
    ) -> NodeDetachedness {
        Self::detachedness(WrapperHelper::unwrap_as::<Self>(isolate, v8_value.as_()))
    }

    pub unsafe fn get_detachedness_plain(
        p0: *mut Isolate,
        p1: *const Local<Value>,
        p2: u16,
        p3: *mut rt::c_void,
    ) -> u8 {
        Self::get_detachedness(p0, *p1, p2, p3) as u8
    }

    #[inline]
    pub unsafe fn get_human_readable_name(this: *const Self) -> *const i8 {
        WRAPPED_CONTEXT_EXPECTED_NAME.p() as *const i8
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Object>, TraceTrait<TracedReference<Object>>>(
            v,
            &raw const (*this).object,
        );
        Visitor::trace_object::<TracedReference<Context>, TraceTrait<TracedReference<Context>>>(
            v,
            &raw const (*this).context,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, object: Local<Object>, context: Local<Context>) {
        *(this as *mut NameProvider) = NameProvider::new();
        (*this).base.vptr = &raw const WRAPPED_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        (*this).object = TracedReference::<Object>::new();
        (*this).context = TracedReference::<Context>::new();
        (*this).detachedness = NodeDetachedness::Unknown;
        TracedReference::<Object>::reset(&raw mut (*this).object, isolate, &raw const object);
        TracedReference::<Context>::reset(&raw mut (*this).context, isolate, &raw const context);
    }

    #[inline]
    pub unsafe fn set_detachedness(this: *mut Self, detachedness: NodeDetachedness) {
        (*this).detachedness = detachedness;
    }

    #[inline]
    pub unsafe fn detachedness(this: *const Self) -> NodeDetachedness { (*this).detachedness }

    pub const CONTEXT_DATA_INDEX: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedContextVtable {
    pub destroy: unsafe fn(*mut WrappedContext),
    pub delete: unsafe fn(*mut WrappedContext),
    pub get_human_readable_name: unsafe fn(*const WrappedContext) -> *const i8,
    pub trace: unsafe fn(*const WrappedContext, *mut Visitor),
}

pub static WRAPPED_CONTEXT_VTABLE: rt::Const<(rt::VTable<WrappedContextVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WrappedContextVtable {
        destroy: WrappedContext::destroy,
        delete: |p0| unsafe {
            WrappedContext::destroy(p0);
            GarbageCollected::<WrappedContext>::operator_delete(p0 as *mut rt::c_void);
        },
        get_human_readable_name: WrappedContext::get_human_readable_name,
        trace: WrappedContext::trace,
    },
},));

impl wasm_memory_map_descriptor::Construct<*mut Isolate, Local<Object>, Local<Context>> for WrappedContext {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate, object: Local<Object>, context: Local<Context>) {
        WrappedContext::construct(this, isolate, object, context)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestWrappedContextTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestWrappedContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap
            ))
        );
        HeapProfiler::set_get_detachedness_callback(
            Isolate::get_heap_profiler(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            )),
            Some(WrappedContext::get_detachedness_plain),
            std::ptr::null_mut::<rt::c_void>(),
        );
        let mut wrapped = rt::room!(BasicPersistent<WrappedContext, StrongPersistentPolicy>);
        WrappedContext::make(
            &raw mut wrapped,
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
        );
        let _wrapped = rt::guard(&raw mut wrapped);
        let mut snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1139,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 6]);
                    rt::temp!(t_2, VectorStringAllocator);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            {
                                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                                    t_2.p(),
                                    initializer_list::<basic_string<i8>> {
                                        __begin: {
                                            let a = t.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(
                                                a,
                                                EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            <basic_string<i8>>::construct_with_s(
                                                a.add(1),
                                                EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            <basic_string<i8>>::construct_with_s(
                                                a.add(2),
                                                WrappedContext::get_human_readable_name(BasicPersistent::<
                                                    WrappedContext,
                                                    StrongPersistentPolicy,
                                                >::arrow(
                                                    &raw const wrapped
                                                )),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            <basic_string<i8>>::construct_with_s(
                                                a.add(3),
                                                c"system / NativeContext".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            <basic_string<i8>>::construct_with_s(
                                                a.add(4),
                                                c"system / EmbedderDataArray".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            <basic_string<i8>>::construct_with_s(
                                                a.add(5),
                                                WrappedContext::get_human_readable_name(BasicPersistent::<
                                                    WrappedContext,
                                                    StrongPersistentPolicy,
                                                >::arrow(
                                                    &raw const wrapped
                                                )),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        } as *const basic_string<i8>,
                                        __size: 6,
                                    },
                                );
                                t_2.live()
                            },
                            true,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1145,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, wrapped->GetHumanReadableName(), \"system / NativeContext\", \"system / EmbedderDataArray\", wrapped->GetHumanReadableName()}, true)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        WrappedContext::set_detachedness(
            BasicPersistent::<WrappedContext, StrongPersistentPolicy>::arrow(&raw const wrapped),
            NodeDetachedness::Detached,
        );
        HeapProfiler::delete_all_heap_snapshots(Isolate::get_heap_profiler(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
        ));
        snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1150,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 6]);
                    rt::temp!(t_2, VectorStringAllocator);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            {
                                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                                    t_2.p(),
                                    initializer_list::<basic_string<i8>> {
                                        __begin: {
                                            let a = t.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(
                                                a,
                                                EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            <basic_string<i8>>::construct_with_s(
                                                a.add(1),
                                                EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            <basic_string<i8>>::construct_with_s(
                                                a.add(2),
                                                WrappedContext::get_human_readable_name(BasicPersistent::<
                                                    WrappedContext,
                                                    StrongPersistentPolicy,
                                                >::arrow(
                                                    &raw const wrapped
                                                )),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            <basic_string<i8>>::construct_with_s(
                                                a.add(3),
                                                c"system / NativeContext".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            <basic_string<i8>>::construct_with_s(
                                                a.add(4),
                                                c"system / EmbedderDataArray".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            <basic_string<i8>>::construct_with_s(
                                                a.add(5),
                                                WrappedContext::get_human_readable_name(BasicPersistent::<
                                                    WrappedContext,
                                                    StrongPersistentPolicy,
                                                >::arrow(
                                                    &raw const wrapped
                                                )),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        } as *const basic_string<i8>,
                                        __size: 6,
                                    },
                                );
                                t_2.live()
                            },
                            true,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1156,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, wrapped->GetHumanReadableName(), \"system / NativeContext\", \"system / EmbedderDataArray\", wrapped->GetHumanReadableName()}, true)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        for_each_entry_with_name::<UnifiedHeapSnapshotTestWrappedContextTestTestBodyClosure>(
            snapshot,
            WrappedContext::get_human_readable_name(BasicPersistent::<WrappedContext, StrongPersistentPolicy>::arrow(
                &raw const wrapped,
            )),
            UnifiedHeapSnapshotTestWrappedContextTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_WRAPPED_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_wrapped_context_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_WRAPPED_CONTEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestWrappedContextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WrappedContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1133,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1133,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1133,
            ),
            UniquePtrUnifiedHeapSnapshotTestWrappedContextTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestWrappedContextTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestWrappedContextTest>::new_unified_heap_snapshot_test_wrapped_context_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestWrappedContextTestTestBodyClosure {
    pub _empty: u8,
}

impl UnifiedHeapSnapshotTestWrappedContextTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"kExpectedDetachedValueForDetached".as_ptr(),
                c"entry.detachedness()".as_ptr(),
                EXPECTED_DETACHED_VALUE_FOR_DETACHED_STATIC.p(),
                &HeapEntry::detachedness(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl UnifiedHeapSnapshotTestWrappedContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_WRAPPED_CONTEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestWrappedContextTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestWrappedContextTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestWrappedContextTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestWrappedContextTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestWrappedContextTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestWrappedContextTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestWrappedContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_WRAPPED_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestWrappedContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestWrappedContextTestVtable {
        destroy: UnifiedHeapSnapshotTestWrappedContextTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestWrappedContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestWrappedContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for UnifiedHeapSnapshotTestWrappedContextTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        UnifiedHeapSnapshotTestWrappedContextTestTestBodyClosure::call(this, entry)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithDynamicName {
    pub base: NameProvider,
    pub value: i32,
}

impl GCedWithDynamicName {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NameProvider::new(), value: 0 };
        this.base.vptr = &raw const G_CED_WITH_DYNAMIC_NAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameProvider::destroy(this as *mut NameProvider); }
}

impl New for GCedWithDynamicName {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithDynamicName::new() }
}

impl GCedWithDynamicName {
    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {}

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: i32) { (*this).value = value; }

    #[inline]
    pub unsafe fn get_human_readable_name(this: *const Self) -> *const i8 {
        let heap_profiler = Isolate::get_heap_profiler(Isolate::get_current());
        if HeapProfiler::is_taking_snapshot(heap_profiler) {
            let mut name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut name, c"dynamic name ".as_ptr(), {
                    to_string(t.p(), (*this).value);
                    t.live()
                });
            }
            let _name = rt::guard(&raw mut name);
            return HeapProfiler::copy_name_for_heap_snapshot(
                heap_profiler,
                <basic_string<i8>>::c_str(&raw const name),
            );
        }
        c"static name".as_ptr()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithDynamicNameVtable {
    pub destroy: unsafe fn(*mut GCedWithDynamicName),
    pub delete: unsafe fn(*mut GCedWithDynamicName),
    pub get_human_readable_name: unsafe fn(*const GCedWithDynamicName) -> *const i8,
    pub trace: unsafe fn(*const GCedWithDynamicName, *mut Visitor),
}

pub static G_CED_WITH_DYNAMIC_NAME_VTABLE: rt::Const<(rt::VTable<GCedWithDynamicNameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCedWithDynamicNameVtable {
            destroy: GCedWithDynamicName::destroy,
            delete: |p0| unsafe {
                GCedWithDynamicName::destroy(p0);
                GarbageCollected::<GCedWithDynamicName>::operator_delete(p0 as *mut rt::c_void);
            },
            get_human_readable_name: GCedWithDynamicName::get_human_readable_name,
            trace: GCedWithDynamicName::trace,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestDynamicNameTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestDynamicNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(object_zero = BasicPersistent::<GCedWithDynamicName, StrongPersistentPolicy>::construct_g_ced_with_dynamic_name(make_garbage_collected::<GCedWithDynamicName, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithDynamicName, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_343_VALUE.p() })));
        rt::object!(object_one = BasicPersistent::<GCedWithDynamicName, StrongPersistentPolicy>::construct_g_ced_with_dynamic_name(make_garbage_collected::<GCedWithDynamicName, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithDynamicName, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_105_VALUE.p() })));
        GCedWithDynamicName::set_value(
            BasicPersistent::<GCedWithDynamicName, StrongPersistentPolicy>::arrow(object_one),
            1,
        );
        rt::object!(
            basic_string<i8>,
            static_name = <basic_string<i8>>::construct_with_s(
                HeapObjectHeader::get_name(HeapObjectHeader::from_object(BasicPersistent::<
                    GCedWithDynamicName,
                    StrongPersistentPolicy,
                >::get(object_one)
                    as *mut rt::c_void))
                .value,
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_string_basic_string(
                    &raw mut gtest_ar,
                    c"static_name".as_ptr(),
                    c"std::string(\"static name\")".as_ptr(),
                    static_name,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"static name".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1200,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"dynamic name 0".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1203,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, \"dynamic name 0\"})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"dynamic name 1".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1206,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, \"dynamic name 1\"})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 3]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"static name".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: false,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1208,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, \"static name\"})".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_DYNAMIC_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_dynamic_name_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_DYNAMIC_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestDynamicNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DynamicName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1188,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1188,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1188,
            ),
            UniquePtrUnifiedHeapSnapshotTestDynamicNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestDynamicNameTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestDynamicNameTest>::new_unified_heap_snapshot_test_dynamic_name_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestDynamicNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_DYNAMIC_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestDynamicNameTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestDynamicNameTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestDynamicNameTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestDynamicNameTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestDynamicNameTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestDynamicNameTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestDynamicNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_DYNAMIC_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestDynamicNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestDynamicNameTestVtable {
        destroy: UnifiedHeapSnapshotTestDynamicNameTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestDynamicNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestDynamicNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalData {
    pub _empty: u8,
}

pub static EXTERNAL_DATA_EXPECTED_NAME: rt::Const<[i8; 50]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::ExternalData"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalDataWithJSRef {
    pub wrapper: TracedReference<Object>,
}

impl ExternalDataWithJSRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { wrapper: TracedReference::<Object>::new() } }
}

impl New for ExternalDataWithJSRef {
    #[inline(always)]
    unsafe fn new() -> Self { ExternalDataWithJSRef::new() }
}

impl ExternalDataWithJSRef {
    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Object>, TraceTrait<TracedReference<Object>>>(
            v,
            &raw const (*this).wrapper,
        );
    }

    #[inline]
    pub unsafe fn set_wrapper(this: *mut Self, isolate: *mut Isolate, wrapper: Local<Object>) {
        TracedReference::<Object>::reset(&raw mut (*this).wrapper, isolate, &raw const wrapper);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCppHeapExternalJSRef {
    pub v8_cpp_heap_external: TracedReference<CppHeapExternal>,
}

impl GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { v8_cpp_heap_external: TracedReference::<CppHeapExternal>::new() } }
}

impl New for GCedWithCppHeapExternalJSRef {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithCppHeapExternalJSRef::new() }
}

pub static G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF_EXPECTED_NAME: rt::Const<[i8; 66]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::GCedWithCppHeapExternalJSRef"));

impl GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        Visitor::trace_object::<TracedReference<CppHeapExternal>, TraceTrait<TracedReference<CppHeapExternal>>>(
            v,
            &raw const (*this).v8_cpp_heap_external,
        );
    }

    #[inline]
    pub unsafe fn set_cpp_heap_external(this: *mut Self, isolate: *mut Isolate, object: Local<CppHeapExternal>) {
        TracedReference::<CppHeapExternal>::reset(&raw mut (*this).v8_cpp_heap_external, isolate, &raw const object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestCppHeapExternalTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestCppHeapExternalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let cpp_object = make_garbage_collected_allocation_handle_3::<ExternalData, MakeGarbageCollectedTraitInternalAllocationDispatcher<ExternalData, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        rt::scoped!(
            Global<CppHeapExternal>,
            cpp_heap_external = Global::<CppHeapExternal>::with_isolate(
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                ),
                CppHeapExternal::make::<ExternalData>(
                    WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                    ),
                    cpp_object,
                    TAG_FOR_TESTING
                )
            )
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::NoHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1262,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 4]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"(Global handles)".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"system / CppHeapExternal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(3),
                                    get_expected_name_external_data(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 4,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1266,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, \"(Global handles)\", \"system / CppHeapExternal\", GetExpectedName<ExternalData>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_cpp_heap_external_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestCppHeapExternalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CppHeapExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1253,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1253,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1253,
            ),
            UniquePtrUnifiedHeapSnapshotTestCppHeapExternalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestCppHeapExternalTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestCppHeapExternalTest>::new_unified_heap_snapshot_test_cpp_heap_external_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestCppHeapExternalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestCppHeapExternalTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestCppHeapExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestCppHeapExternalTestVtable {
        destroy: UnifiedHeapSnapshotTestCppHeapExternalTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestCppHeapExternalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestCppHeapExternalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestJSApiWrapperObjectTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestJSApiWrapperObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let cpp_object = make_garbage_collected_allocation_handle_3::<ExternalData, MakeGarbageCollectedTraitInternalAllocationDispatcher<ExternalData, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        rt::scoped!(Global<Object>, wrapper = Global::<Object>::with_isolate(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap), WrapperHelper::create_wrapper(WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::v8_context_test_with_heap_internals(this as *const WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>), cpp_object as *mut rt::c_void, c"MyJSApiWrapper".as_ptr())));
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::NoHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1278,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 4]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"(Global handles)".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"MyJSApiWrapper".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(3),
                                    get_expected_name_external_data(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 4,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            true,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1283,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath(*snapshot, {kExpectedGCRootsName, \"(Global handles)\", \"MyJSApiWrapper\", GetExpectedName<ExternalData>()}, true)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let heap_snapshot = snapshot as *const heap_snapshot_generator::HeapSnapshot;
        let id = HeapProfiler::get_object_id(
            Isolate::get_heap_profiler(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            )),
            Local::<Value>::from_local_object(PersistentBase::<Object>::get(
                &raw const wrapper.base,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
            )),
        );
        let wrapper_entry = heap_snapshot_generator::HeapSnapshot::get_entry_by_id(heap_snapshot, id);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"wrapper_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const wrapper_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"MyJSApiWrapper\"".as_ptr(),
                c"wrapper_entry->name()".as_ptr(),
                c"MyJSApiWrapper".as_ptr(),
                HeapEntry::name(wrapper_entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let edge = get_named_edge(wrapper_entry, c"cppgc_object".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_ptr::<HeapGraphEdge>(edge),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1294,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"edge".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"edge->to()->name()".as_ptr(),
                c"GetExpectedName<ExternalData>()".as_ptr(),
                HeapEntry::name(HeapGraphEdge::to(edge)),
                get_expected_name_external_data(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1295,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_JS_API_WRAPPER_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_js_api_wrapper_object_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_JS_API_WRAPPER_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestJSApiWrapperObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSApiWrapperObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1269,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1269,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1269,
            ),
            UniquePtrUnifiedHeapSnapshotTestJSApiWrapperObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestJSApiWrapperObjectTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestJSApiWrapperObjectTest>::new_unified_heap_snapshot_test_js_api_wrapper_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestJSApiWrapperObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_JS_API_WRAPPER_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestJSApiWrapperObjectTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestJSApiWrapperObjectTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestJSApiWrapperObjectTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestJSApiWrapperObjectTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestJSApiWrapperObjectTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestJSApiWrapperObjectTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestJSApiWrapperObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_JS_API_WRAPPER_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestJSApiWrapperObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestJSApiWrapperObjectTestVtable {
        destroy: UnifiedHeapSnapshotTestJSApiWrapperObjectTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestJSApiWrapperObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestJSApiWrapperObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(cpp_object = BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::construct_external_data_with_js_ref(make_garbage_collected::<ExternalDataWithJSRef, MakeGarbageCollectedTraitInternalAllocationDispatcher<ExternalDataWithJSRef, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_363_VALUE.p() })));
        rt::scoped!(Global<Object>, wrapper = Global::<Object>::with_isolate(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap), WrapperHelper::create_wrapper(WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::v8_context_test_with_heap_internals(this as *const WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>), BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::get(cpp_object) as *mut rt::c_void, c"MergedJSApiWrapper".as_ptr())));
        ExternalDataWithJSRef::set_wrapper(
            BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::arrow(cpp_object),
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            PersistentBase::<Object>::get(
                &raw const wrapper.base,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
            ),
        );
        Maybe::<bool>::to_checked(&Object::set(Local::<Object>::arrow(&PersistentBase::<Object>::get(&raw const wrapper.base, WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap))), WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::v8_context_test_with_heap_internals(this as *const WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>), Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap), c"link".as_ptr(), NewStringType::Normal, -1))), Local::<Value>::from_local_object(Object::make(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap)))));
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::NoHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1313,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let heap_snapshot = snapshot as *const heap_snapshot_generator::HeapSnapshot;
        let wrapper_id = HeapProfiler::get_object_id(
            Isolate::get_heap_profiler(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            )),
            Local::<Value>::from_local_object(PersistentBase::<Object>::get(
                &raw const wrapper.base,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
            )),
        );
        let wrapper_entry = heap_snapshot_generator::HeapSnapshot::get_entry_by_id(heap_snapshot, wrapper_id);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"wrapper_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const wrapper_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_named_edge(
                        wrapper_entry,
                        c"cppgc_object".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1321,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*wrapper_entry, \"cppgc_object\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_named_edge(wrapper_entry, c"link".as_ptr())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1322,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*wrapper_entry, \"link\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGE_NODE_DOES_NOT_HAVE_CPPGC_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_merge_node_does_not_have_cppgc_object_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_MERGE_NODE_DOES_NOT_HAVE_CPPGC_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeNodeDoesNotHaveCppgcObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1298,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1298,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1298,
            ),
            UniquePtrUnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest>,
                >(TestFactoryImplVtable::<
                    UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest,
                >::new_unified_heap_snapshot_test_merge_node_does_not_have_cppgc_object_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_MERGE_NODE_DOES_NOT_HAVE_CPPGC_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGE_NODE_DOES_NOT_HAVE_CPPGC_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTestVtable {
        destroy: UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(cpp_object = BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::construct_external_data_with_js_ref(make_garbage_collected::<ExternalDataWithJSRef, MakeGarbageCollectedTraitInternalAllocationDispatcher<ExternalDataWithJSRef, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_245_VALUE.p() })));
        rt::scoped!(Global<Object>, merged_wrapper = Global::<Object>::with_isolate(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap), WrapperHelper::create_wrapper(WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::v8_context_test_with_heap_internals(this as *const WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>), BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::get(cpp_object) as *mut rt::c_void, c"MergedJSApiWrapper".as_ptr())));
        rt::scoped!(Global<Object>, non_merged_wrapper = Global::<Object>::with_isolate(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap), WrapperHelper::create_wrapper(WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::v8_context_test_with_heap_internals(this as *const WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>), BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::get(cpp_object) as *mut rt::c_void, c"NonMergedJSApiWrapper".as_ptr())));
        ExternalDataWithJSRef::set_wrapper(
            BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::arrow(cpp_object),
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            PersistentBase::<Object>::get(
                &raw const merged_wrapper.base,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
            ),
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::NoHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1338,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let heap_snapshot = snapshot as *mut heap_snapshot_generator::HeapSnapshot;
        let merged_wrapper_entry = get_entry_for_heap_object(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), heap_snapshot, Utils::open_direct_handle_object(Local::<Object>::deref(&PersistentBase::<Object>::get(&raw const merged_wrapper.base, WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap)))).deref().base);
        let non_merged_wrapper_entry = get_entry_for_heap_object(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), heap_snapshot, Utils::open_direct_handle_object(Local::<Object>::deref(&PersistentBase::<Object>::get(&raw const non_merged_wrapper.base, WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap)))).deref().base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"merged_wrapper_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const merged_wrapper_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1348,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"non_merged_wrapper_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const non_merged_wrapper_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_named_edge(
                        merged_wrapper_entry,
                        c"cppgc_object".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1351,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*merged_wrapper_entry, \"cppgc_object\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Multiple JS objects may point to the same cppgc object, e.g. with
        // non-main-world wrapper pairs. The main world will be a proper merged
        // wrapper pair but non-main world wrapper (those that lack the direct back
        // reference from cppgc) should point to the merged node.
        let edge = get_named_edge(non_merged_wrapper_entry, c"cppgc_object".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const HeapEntry, *mut HeapEntry>(
                &raw mut gtest_ar,
                c"merged_wrapper_entry".as_ptr(),
                c"edge->to()".as_ptr(),
                &raw const merged_wrapper_entry,
                &HeapGraphEdge::to(edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1359,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_NON_MERGED_WRAPPER_POINTS_TO_MERGED_NODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_non_merged_wrapper_points_to_merged_node_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_NON_MERGED_WRAPPER_POINTS_TO_MERGED_NODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NonMergedWrapperPointsToMergedNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1325,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1325,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1325,
            ),
            UniquePtrUnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest>::new_unified_heap_snapshot_test_non_merged_wrapper_points_to_merged_node_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_NON_MERGED_WRAPPER_POINTS_TO_MERGED_NODE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_NON_MERGED_WRAPPER_POINTS_TO_MERGED_NODE_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTestVtable {
        destroy: UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut cpp_object: *mut ExternalDataWithJSRef = std::ptr::null_mut::<ExternalDataWithJSRef>();
        rt::store_volatile(&raw mut cpp_object, make_garbage_collected::<ExternalDataWithJSRef, MakeGarbageCollectedTraitInternalAllocationDispatcher<ExternalDataWithJSRef, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)));
        rt::scoped!(Global<Object>, wrapper = Global::<Object>::with_isolate(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap), WrapperHelper::create_wrapper(WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::v8_context_test_with_heap_internals(this as *const WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>), rt::load_volatile::<*mut ExternalDataWithJSRef>(&raw mut cpp_object) as *mut rt::c_void, c"MergedStackJSApiWrapper".as_ptr())));
        ExternalDataWithJSRef::set_wrapper(
            rt::load_volatile::<*mut ExternalDataWithJSRef>(&raw mut cpp_object),
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            PersistentBase::<Object>::get(
                &raw const wrapper.base,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
            ),
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1372,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let heap_snapshot = snapshot as *mut heap_snapshot_generator::HeapSnapshot;
        let wrapper_entry = get_entry_for_heap_object(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), heap_snapshot, Utils::open_direct_handle_object(Local::<Object>::deref(&PersistentBase::<Object>::get(&raw const wrapper.base, WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap)))).deref().base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"wrapper_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const wrapper_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_named_edge(
                        wrapper_entry,
                        c"cppgc_object".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1381,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*wrapper_entry, \"cppgc_object\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Stack iteration already knows about wrappers, so reaching the cppgc object
        // from the stack must retain the merged wrapper entry.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_retained_by_cpp_stack_root(
                        heap_snapshot,
                        wrapper_entry
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1384,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsRetainedByCppStackRoot(heap_snapshot, *wrapper_entry)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_NODE_RETAINED_BY_CPP_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_merged_node_retained_by_cpp_stack_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_NODE_RETAINED_BY_CPP_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergedNodeRetainedByCppStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1362,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1362,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1362,
            ),
            UniquePtrUnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest>::new_unified_heap_snapshot_test_merged_node_retained_by_cpp_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_NODE_RETAINED_BY_CPP_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest),
    pub setup:
        unsafe fn(*mut UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_NODE_RETAINED_BY_CPP_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTestVtable {
        destroy: UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(root = BasicPersistent::<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>::construct_g_ced_with_cpp_heap_external_js_ref(make_garbage_collected::<GCedWithCppHeapExternalJSRef, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithCppHeapExternalJSRef, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_443_VALUE.p() })));
        GCedWithCppHeapExternalJSRef::set_cpp_heap_external(BasicPersistent::<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>::arrow(root), WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap), CppHeapExternal::make::<ExternalData>(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap), make_garbage_collected_allocation_handle_3::<ExternalData, MakeGarbageCollectedTraitInternalAllocationDispatcher<ExternalData, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), TAG_FOR_TESTING));
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::NoHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1399,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [basic_string<i8>; 5]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    EXPECTED_GC_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    EXPECTED_CPP_ROOTS_NAME.p() as *const i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    get_expected_name_g_ced_with_cpp_heap_external_js_ref(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(3),
                                    c"system / CppHeapExternal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(4),
                                    get_expected_name_external_data(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 5,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains_retaining_path(
                            snapshot,
                            t_2.live(),
                            false,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1404,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithCppHeapExternalJSRef>(), \"system / CppHeapExternal\", GetExpectedName<ExternalData>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TRACED_REFERENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_cpp_heap_external_traced_reference_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TRACED_REFERENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CppHeapExternalTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1387,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1387,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1387,
            ),
            UniquePtrUnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest>,
                >(TestFactoryImplVtable::<
                    UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest,
                >::new_unified_heap_snapshot_test_cpp_heap_external_traced_reference_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TRACED_REFERENCE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest),
    pub setup:
        unsafe fn(*mut UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TRACED_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTestVtable {
        destroy: UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithWeakMember {
    pub base: NameProvider,
    pub weak_member: BasicMemberGCedWeakMemberTag_8,
}

impl GCedWithWeakMember {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameProvider::destroy(this as *mut NameProvider); }

    #[inline]
    pub unsafe fn new(allocation_handle: AllocationHandle) -> Self {
        let mut this = Self { base: NameProvider::new(), weak_member: BasicMemberGCedWeakMemberTag_8::new() };
        this.base.vptr = &raw const G_CED_WITH_WEAK_MEMBER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        Visitor::trace_g_ced_5(v, &raw const (*this).weak_member);
    }

    #[inline]
    pub unsafe fn get_human_readable_name(this: *const Self) -> *const i8 { c"GCedWithWeakMember".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithWeakMemberVtable {
    pub destroy: unsafe fn(*mut GCedWithWeakMember),
    pub delete: unsafe fn(*mut GCedWithWeakMember),
    pub get_human_readable_name: unsafe fn(*const GCedWithWeakMember) -> *const i8,
}

pub static G_CED_WITH_WEAK_MEMBER_VTABLE: rt::Const<(rt::VTable<GCedWithWeakMemberVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCedWithWeakMemberVtable {
            destroy: GCedWithWeakMember::destroy,
            delete: |p0| unsafe {
                GCedWithWeakMember::destroy(p0);
                GarbageCollected::<GCedWithWeakMember>::operator_delete(p0 as *mut rt::c_void);
            },
            get_human_readable_name: GCedWithWeakMember::get_human_readable_name,
        },
    },));

impl v8_inspector_impl::New<AllocationHandle> for GCedWithWeakMember {
    #[inline(always)]
    unsafe fn new(allocation_handle: AllocationHandle) -> Self { GCedWithWeakMember::new(allocation_handle) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestWeakMemberTest {
    pub base: WithUnifiedHeapSnapshot,
}

impl UnifiedHeapSnapshotTestWeakMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(holder = BasicPersistent::<GCedWithWeakMember, StrongPersistentPolicy>::construct_g_ced_with_weak_member(make_garbage_collected_ref::<AllocationHandle, GCedWithWeakMember>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_45_VALUE.p() })));
        rt::object!(target = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(make_garbage_collected::<GCed, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_143_VALUE.p() })));
        BasicMemberGCedWeakMemberTag_8::assign_ptr(
            &raw mut (*BasicPersistent::<GCedWithWeakMember, StrongPersistentPolicy>::arrow(holder)).weak_member,
            BasicPersistent::<GCed, StrongPersistentPolicy>::get(target),
        );
        let snapshot = WithUnifiedHeapSnapshot::take_heap_snapshot(
            this as *mut WithUnifiedHeapSnapshot,
            EmbedderStackState::MayContainHeapPointers,
            HeapSnapshotMode::ExposeInternals,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_valid_snapshot(snapshot, 3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        1433,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let heap_snapshot = snapshot as *mut heap_snapshot_generator::HeapSnapshot;
        let holder_entry = get_entry_for::<GCedWithWeakMember>(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), heap_snapshot, BasicPersistent::<GCedWithWeakMember, StrongPersistentPolicy>::get(holder));
        let target_entry = get_entry_for::<GCed>(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), heap_snapshot, BasicPersistent::<GCed, StrongPersistentPolicy>::get(target));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"holder_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const holder_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"target_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const target_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1444,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let edge = get_named_edge(holder_entry, c"1".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1447,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kWeak".as_ptr(),
                c"edge->type()".as_ptr(),
                &HeapGraphEdgeType::Weak,
                &HeapGraphEdge::type_(edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1448,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const HeapEntry, *mut HeapEntry>(
                &raw mut gtest_ar,
                c"target_entry".as_ptr(),
                c"edge->to()".as_ptr(),
                &raw const target_entry,
                &HeapGraphEdge::to(edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_WEAK_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_weak_member_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_WEAK_MEMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnifiedHeapSnapshotTestWeakMemberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1423,
                );
                t_2.live()
            },
            get_type_id_unified_heap_snapshot_test(),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1423,
            ),
            SuiteApiResolver::<WithUnifiedHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1423,
            ),
            UniquePtrUnifiedHeapSnapshotTestWeakMemberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnifiedHeapSnapshotTestWeakMemberTest>>(TestFactoryImplVtable::<UnifiedHeapSnapshotTestWeakMemberTest>::new_unified_heap_snapshot_test_weak_member_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTestWeakMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeapSnapshot::construct(this as *mut WithUnifiedHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const UNIFIED_HEAP_SNAPSHOT_TEST_WEAK_MEMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithUnifiedHeapSnapshot::destroy(this as *mut WithUnifiedHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestWeakMemberTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTestWeakMemberTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTestWeakMemberTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTestWeakMemberTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTestWeakMemberTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTestWeakMemberTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTestWeakMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_WEAK_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTestWeakMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTestWeakMemberTestVtable {
        destroy: UnifiedHeapSnapshotTestWeakMemberTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTestWeakMemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapSnapshotTestWeakMemberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
