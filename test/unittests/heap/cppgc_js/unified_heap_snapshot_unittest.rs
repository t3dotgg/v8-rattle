// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc

use std::ptr;
use crate::imports::{stderr, strcmp};
use crate::include::cppgc::allocation::{
    New, NewWithAllocationHandle, make_garbage_collected, make_garbage_collected_3, make_garbage_collected_4,
    make_garbage_collected_ref,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, NoWriteBarrierPolicy, StrongCrossThreadPersistentPolicy, StrongPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{BasicMember, BasicMemberCompactableGCed_2};
use crate::include::cppgc::name_provider::{HIDDEN_NAME, NameProvider, NameProviderVtable};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::{DynTrace, Trace, TraceDescriptor};
use crate::include::cppgc::visitor::{EphemeronPair, GetTraceDescriptor, GetWeakTraceDescriptor, Visitor};
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams, TraceTraitTracedReference};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_profiler::{HeapSnapshot, HeapSnapshotMode, HeapSnapshotOptions, NodeDetachedness, NumericsMode};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::TracedReference;
use crate::include::v8_value::Value;
use crate::lib::algorithm::sort_wrap_iter;
use crate::lib::array::array;
use crate::lib::deque::eq;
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
    UniquePtrUnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::ostream::print_str;
use crate::lib::source_location::source_location;
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetHeapEntry;
use crate::lib::vector::{VectorCustomSpaceBase, VectorEphemeronKey, VectorValueLocal, swap, vector};
use crate::opaque::{StrongMemberTag, UntracedMemberTag, WeakMemberTag};
use crate::src::api::api::Utils;
use crate::src::base::logging::{cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, GCFlag};
use crate::src::init::v8::V8;
use crate::src::profiler::heap_snapshot_generator;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapGraphEdgeType};
use crate::src::sandbox::cppheap_pointer_tag::TAG_FOR_TESTING;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_121_VALUE, SOURCE_LOCATION_IMPL_130_VALUE, SOURCE_LOCATION_IMPL_132_VALUE,
    SOURCE_LOCATION_IMPL_14_VALUE, SOURCE_LOCATION_IMPL_158_VALUE, SOURCE_LOCATION_IMPL_161_VALUE,
    SOURCE_LOCATION_IMPL_164_VALUE, SOURCE_LOCATION_IMPL_182_VALUE, SOURCE_LOCATION_IMPL_23_VALUE,
    SOURCE_LOCATION_IMPL_266_VALUE, SOURCE_LOCATION_IMPL_283_VALUE, SOURCE_LOCATION_IMPL_333_VALUE,
    SOURCE_LOCATION_IMPL_344_VALUE, SOURCE_LOCATION_IMPL_346_VALUE, SOURCE_LOCATION_IMPL_35_VALUE,
    SOURCE_LOCATION_IMPL_445_VALUE, SOURCE_LOCATION_IMPL_518_VALUE, SOURCE_LOCATION_IMPL_51_VALUE,
    SOURCE_LOCATION_IMPL_549_VALUE, SOURCE_LOCATION_IMPL_561_VALUE, SOURCE_LOCATION_IMPL_580_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_compactable_g_ced;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_unified_heap_snapshot_test, get_type_id_unified_heap_with_custom_space_snapshot_test,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::{UnifiedHeapTest, WithUnifiedHeap, WrapperHelper};
use crate::test_::unittests::heap::heap_utils::{
    WithCppHeap, WithHeapInternalsWithCppHeapWithCustomSpace_2, invoke_major_gc_with_gc_flag,
};
use crate::test_::unittests::profiler::heap_snapshot_utils::{
    find_first_edge_to, get_entry_by_name, get_entry_for, get_entry_for_heap_object, get_named_edge, has_named_edge,
    is_retained_by_cpp_stack_root,
};
use crate::test_::unittests::test_utils::{
    CountersMode, IsolateWrapper, TestWithHeapInternalsAndContext, TestWithPlatform, WithContextMixin,
    WithInternalIsolateMixin, WithInternalIsolateMixinWithCppHeap, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_ne, assert_true, assert_true_4,
    expect_eq, expect_eq_2, expect_eq_6, expect_false, expect_false_2, expect_streq, expect_streq_2, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::libc__::src::src::string::to_string;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace {
    pub base: CustomSpace<CompactableCustomSpace>,
}

rt::derives!(CompactableCustomSpace, base: CustomSpace<CompactableCustomSpace>);

impl CompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.vptr = Ptr::new(rt::table!(COMPACTABLE_CUSTOM_SPACE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CompactableCustomSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CustomSpace::<Self>::destroy(self); }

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
        type_info: ptr::null(),
        slots: CompactableCustomSpaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_custom_space_index: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<CompactableCustomSpace>)
                    .get_custom_space_index::<{ CompactableCustomSpace::SPACE_INDEX }>()
            },
            is_compactable: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<CompactableCustomSpace>)
                    .is_compactable::<{ CompactableCustomSpace::SUPPORTS_COMPACTION }>()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableGCed {
    pub base: NameProvider,
    pub data: usize,
}

rt::derives!(CompactableGCed, base: NameProvider);

impl CompactableGCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NameProvider::new(), data: 0 };
        this.vptr = Ptr::new(rt::table!(COMPACTABLE_G_CED_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<CompactableGCedVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { NameProvider::destroy(self); }
}

rt::forward!(CompactableGCed as New: new() -> Self = Self::new);

pub static EXPECTED_NAME: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"CompactableGCed"));

impl CompactableGCed {
    #[inline]
    pub unsafe fn get_human_readable_name(&self) -> Ptr<i8> { c"CompactableGCed".p() }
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
    type_info: ptr::null(),
    slots: CompactableGCedVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<CompactableGCed>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_human_readable_name: |p0| unsafe { (*p0).get_human_readable_name().raw() as *const i8 },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableHolder {
    pub object: BasicMemberCompactableGCed_2,
}

impl CompactableHolder {
    #[inline]
    pub unsafe fn construct(&self, allocation_handle: Ptr<AllocationHandle>) {
        self.m().object = BasicMemberCompactableGCed_2::from_ptrrtcvoid(Ptr::null());
        self.object.assign_ptr(make_garbage_collected::<CompactableGCed>(allocation_handle));
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_3(self.object.p());
        visitor.register_movable_reference(self.object.get_slot_for_testing());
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
    pub ephemeron_pairs: array<EphemeronPair<EphemeronKey, EphemeronValue>, 3>,
}

impl EphemeronContainerBacking {
    pub const EPHEMERON_COUNT: usize = 3;

    #[inline]
    pub unsafe fn construct(&self) {
        self.ephemeron_pairs
            .__elems
            .p()
            .cast::<EphemeronPair<EphemeronKey, EphemeronValue>>()
            .construct(Ptr::null(), Ptr::null());
        self.ephemeron_pairs
            .__elems
            .p()
            .cast::<EphemeronPair<EphemeronKey, EphemeronValue>>()
            .add(1)
            .construct(Ptr::null(), Ptr::null());
        self.ephemeron_pairs
            .__elems
            .p()
            .cast::<EphemeronPair<EphemeronKey, EphemeronValue>>()
            .add(2)
            .construct(Ptr::null(), Ptr::null());
    }

    #[inline]
    pub unsafe fn set_ephemeron_pair(&self, index: usize, key: Ptr<EphemeronKey>, value: Ptr<EphemeronValue>) {
        let _cmp = index < Self::EPHEMERON_COUNT;
        rt::check!(_cmp, v8_fatal, c"index < kEphemeronCount");
        self.ephemeron_pairs.index_mut(index).key.assign_ptr(key);
        self.ephemeron_pairs.index_mut(index).value.assign_ptr(value);
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { self.trace_strongified_ephemerons(visitor); }

    #[inline]
    pub unsafe fn trace_strong(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) { self_.cast::<Self>().trace(visitor); }

    pub unsafe fn trace_strong_plain(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_strong(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn trace_weak(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<Self>().trace_weak_ephemerons(visitor);
    }

    pub unsafe fn trace_weak_plain(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_weak(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn key(&self, index: usize) -> Ptr<EphemeronKey> { self.ephemeron_pairs.index(index).key.get() }

    #[inline]
    pub unsafe fn value(&self, index: usize) -> Ptr<EphemeronValue> { self.ephemeron_pairs.index(index).value.get() }

    #[inline]
    pub unsafe fn clear_callback(broker: Ptr<LivenessBroker>, data: Ptr<rt::c_void>) {
        let backing = data.cast::<Self>();
        for ephemeron_pair in rt::each(backing.ephemeron_pairs.begin_mut().__i, backing.ephemeron_pairs.end_mut().__i) {
            ephemeron_pair.clear_key_and_value_if_key_is_dead(broker);
        }
    }

    pub unsafe fn clear_callback_plain(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::clear_callback(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn trace_strongified_ephemerons(&self, visitor: Ptr<Visitor>) {
        for ephemeron_pair in rt::each(self.ephemeron_pairs.begin().__i, self.ephemeron_pairs.end().__i) {
            visitor.trace_strongly(ephemeron_pair.key.p());
            visitor.trace_ephemeron(ephemeron_pair.key.p(), ephemeron_pair.value.p());
        }
    }

    #[inline]
    pub unsafe fn trace_weak_ephemerons(&self, visitor: Ptr<Visitor>) {
        for ephemeron_pair in rt::each(self.ephemeron_pairs.begin().__i, self.ephemeron_pairs.end().__i) {
            visitor.trace_ephemeron_pair(ephemeron_pair);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronContainer {
    pub backing: BasicMember<EphemeronContainerBacking, UntracedMemberTag, NoWriteBarrierPolicy>,
}

impl EphemeronContainer {
    #[inline]
    pub unsafe fn construct(&self, backing: Ptr<EphemeronContainerBacking>) { self.backing.construct(backing); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_weak_container::<_, TraceTraitEphemeronContainerBacking, TraceTraitEphemeronContainerBacking>(
            self.backing.get(),
            Some(EphemeronContainerBacking::clear_callback_plain),
            self.backing.get().cast(),
        );
    }

    #[inline]
    pub unsafe fn backing(&self) -> Ptr<EphemeronContainerBacking> { self.backing.get() }

    #[inline]
    pub unsafe fn key(&self, index: usize) -> Ptr<EphemeronKey> { self.backing.key(index) }

    #[inline]
    pub unsafe fn value(&self, index: usize) -> Ptr<EphemeronValue> { self.backing.value(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitEphemeronContainerBacking {
    pub _empty: u8,
}

impl TraceTraitEphemeronContainerBacking {
    #[inline]
    pub unsafe fn get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(EphemeronContainerBacking::trace_strong_plain) }
    }

    #[inline]
    pub unsafe fn get_weak_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(EphemeronContainerBacking::trace_weak_plain) }
    }
}

rt::forward!(TraceTraitEphemeronContainerBacking as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor);
rt::forward!(TraceTraitEphemeronContainerBacking as GetWeakTraceDescriptor: get_weak_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_weak_trace_descriptor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapSnapshotTest, base: UnifiedHeapTest);

impl UnifiedHeapSnapshotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }

    #[inline]
    pub unsafe fn take_heap_snapshot(
        &self,
        stack_state: EmbedderStackState,
        snapshot_mode: HeapSnapshotMode,
    ) -> Ptr<HeapSnapshot> {
        let heap_profiler =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
                .get_heap_profiler();
        let mut options = HeapSnapshotOptions::new();
        options.snapshot_mode = snapshot_mode;
        options.numerics_mode = NumericsMode::HideNumericValues;
        options.stack_state = stack_state;
        heap_profiler.take_heap_snapshot(options.p())
    }

    pub unsafe fn test_merged_wrapper_node(&self, snapshot_mode: HeapSnapshotMode) {
        // Test ensures that the snapshot sets a wrapper node for C++->JS references
        // that have a valid back reference and that object nodes are merged. In
        // practice, the C++ node is merged into the existing JS node.
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))
        );
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, self.allocation_handle(), c"MergedObject".p(), NodeDetachedness::Unknown));
        let next_object = WrapperHelper::create_wrapper(testing_scope.context(), Ptr::null(), c"NextObject".p());
        let wrapper_object = gc_w_js_ref
            .wrapper()
            .get(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                self,
            ));
        // Chain another object to `wrapper_object`. Since `wrapper_object` should be
        // merged into `GCedWithJSRef`, the additional object must show up as direct
        // child from `GCedWithJSRef`.
        wrapper_object
            .set(
                testing_scope.context(),
                Local::from_local(
                    Ptr::to(&mut String::new_from_utf8(Isolate::get_current(), c"link".p(), NewStringType::Normal, -1))
                        .to_local_checked(),
                ),
                Local::from_local_object(next_object),
            )
            .to_checked();
        let snapshot = self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, snapshot_mode);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            903
        );
        let expected_name = get_expected_name_g_ced_with_js_ref();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(contains_retaining_path(
                        snapshot,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list_initializer_list(
                                initializer_list::<string>::of(
                                    &rt::scoped([
                                        string::with_value(
                                            EXPECTED_GC_ROOTS_NAME.p().cast(),
                                            rt::zeroed!(allocator<i8>)
                                        ),
                                        string::with_value(
                                            EXPECTED_CPP_ROOTS_NAME.p().cast(),
                                            rt::zeroed!(allocator<i8>)
                                        ),
                                        string::with_value(expected_name, rt::zeroed!(allocator<i8>)),
                                        string::with_value(c"NextObject".p(), rt::zeroed!(allocator<i8>))
                                    ])
                                    .0
                                )
                            ))
                            .0
                        ),
                        false
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                // GCedWithJSRef is merged into MergedObject, replacing its name.
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc");
                rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, kExpectedName, \"NextObject\"})".p(), c"false".p(), c"true".p()));
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        909,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        let js_size = Utils::open_direct_handle_object(wrapper_object.deref()).size() as usize;
        let cpp_size = get_cpp_size(gc_w_js_ref.get());
        check_size(snapshot, expected_name, cpp_size.wrapping_add(js_size));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest),
    pub set_up: unsafe fn(*mut UnifiedHeapSnapshotTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapSnapshotTest),
    pub test_body: unsafe fn(*mut UnifiedHeapSnapshotTest),
    pub setup: unsafe fn(*mut UnifiedHeapSnapshotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_VTABLE: rt::Const<(rt::VTable<UnifiedHeapSnapshotTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UnifiedHeapSnapshotTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn is_valid_snapshot(snapshot: Ptr<HeapSnapshot>, depth: i32) -> bool {
    let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
    rt::scoped!(UnorderedSetHeapEntry, visited = UnorderedSetHeapEntry::new());
    let range = heap_snapshot.edges();
    let begin = range.begin::<21>();
    let end = range.end::<21>();
    while !eq(begin, end) {
        let edge = begin.deref();
        visited.insert(Ptr::to(&mut edge.to()));
        begin.inc::<21>();
    }
    let mut unretained_entries_count: usize = 0;
    let range_2 = heap_snapshot.entries();
    let begin_2 = range_2.begin::<12>();
    let end_2 = range_2.end::<12>();
    while !eq(begin_2, end_2) {
        let entry = begin_2.deref();
        if eq_hash_const_iterator(visited.find_mut(Ptr::to(&mut { entry })), visited.end_mut()) && entry.id() != 1 {
            entry.print(c"entry with no retainer".p(), Ptr::new(rt::EMPTY.as_ptr()), depth, 0);
            unretained_entries_count = unretained_entries_count.wrapping_add(1);
        }
        begin_2.inc::<12>();
    }
    unretained_entries_count == 0
}

/// Returns the IDs of all entries in the snapshot with the given name.
pub unsafe fn get_ids(ret: Ptr<vector<u32, allocator<u32>>>, snapshot: Ptr<HeapSnapshot>, name: Ptr<string>) {
    let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    let range = heap_snapshot.entries();
    let begin = range.begin::<12>();
    let end = range.end::<12>();
    while !eq(begin, end) {
        let entry = begin.deref();
        if eq_str(name, entry.name()) {
            ret.push_back_move(entry.id());
        }
        begin.inc::<12>();
    }
    core::mem::forget(_result);
}

pub unsafe fn contains_retaining_path(
    snapshot: Ptr<HeapSnapshot>,
    retaining_path: Ptr<vector<string, allocator<string>>>,
    debug_retaining_path: bool,
) -> bool {
    let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
    rt::scoped!(
        vector<Ptr<HeapEntry>, allocator<Ptr<HeapEntry>>>,
        haystack = vector::from_initializer_list(initializer_list::of(&[heap_snapshot.root()]))
    );
    let mut i: usize = 0;
    while i < retaining_path.size() {
        {
            let needle = retaining_path.index(i);
            rt::scoped!(
                vector<Ptr<HeapEntry>, allocator<Ptr<HeapEntry>>>,
                new_haystack = vector::<Ptr<HeapEntry>, allocator<Ptr<HeapEntry>>>::new()
            );
            for parent in rt::values(haystack.begin_mut().__i, haystack.end_mut().__i) {
                let mut j: i32 = 0;
                while j < parent.children_count() {
                    let child = parent.child_mut(j).to();
                    if 0 == strcmp(child.name().raw(), needle.c_str().raw()) {
                        new_haystack.push_back_copy(child);
                    }
                    j += 1;
                }
            }
            if new_haystack.empty() {
                if debug_retaining_path {
                    rt::fprintf(
                        *stderr.p(),
                        c"#\n# Could not find object with name '%s'\n#\n# Path:\n".p(),
                        rt::va!(needle.c_str()),
                    );
                    let mut j: usize = 0;
                    while j < retaining_path.size() {
                        rt::fprintf(
                            *stderr.p(),
                            c"# - '%s'%s\n".p(),
                            rt::va!(
                                retaining_path.index(j).c_str(),
                                if i == j { c"\t<--- not found".p() } else { Ptr::new(rt::EMPTY.as_ptr()) }
                            ),
                        );
                        j += 1;
                    }
                    rt::fprintf(*stderr.p(), c"#\n".p(), rt::va!());
                }
                return false;
            }
            swap(haystack.p(), new_haystack.p());
        }
        i += 1;
    }
    true
}

pub unsafe fn create_ephemeron_container(
    keys: Ptr<VectorEphemeronKey>,
    allocation_handle: Ptr<AllocationHandle>,
) -> Ptr<EphemeronContainer> {
    let mut backing = make_garbage_collected::<EphemeronContainerBacking>(allocation_handle);
    keys.reserve_4(EphemeronContainerBacking::EPHEMERON_COUNT);
    for i in 0..EphemeronContainerBacking::EPHEMERON_COUNT {
        let mut key = make_garbage_collected::<EphemeronKey>(allocation_handle);
        let value = make_garbage_collected::<EphemeronValue>(allocation_handle);
        keys.emplace_back_with_arg_3::<Ptr<Ptr<EphemeronKey>>, _>(key.p());
        backing.set_ephemeron_pair(i, key, value);
    }
    make_garbage_collected_4::<EphemeronContainer, _, _>(allocation_handle, backing.p())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithoutName {
    pub vptr: Ptr<rt::Table>,
    pub next: BasicMember<BaseWithoutName, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub next2: BasicMember<BaseWithoutName, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl BaseWithoutName {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(BASE_WITHOUT_NAME_VTABLE)),
            next: BasicMember::new(),
            next2: BasicMember::new(),
        }
    }
}

rt::forward!(BaseWithoutName as New: new() -> Self = Self::new);

pub static BASE_WITHOUT_NAME_EXPECTED_NAME: rt::Const<[i8; 53]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::BaseWithoutName"));

impl BaseWithoutName {
    #[inline(always)]
    pub unsafe fn dyn_trace(&self, v: Ptr<Visitor>) {
        ((*self.p().cast::<Ptr<BaseWithoutNameVtable>>()).trace)(self.p().raw(), v.raw())
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {
        v.trace(self.next.p());
        v.trace(self.next2.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithoutNameVtable {
    pub trace: unsafe fn(*const BaseWithoutName, *mut Visitor),
}

pub static BASE_WITHOUT_NAME_VTABLE: rt::Const<(rt::VTable<BaseWithoutNameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BaseWithoutNameVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::derives!(BaseWithoutName as GarbageCollected<BaseWithoutName>);

rt::forward!(BaseWithoutName as DynTrace: dyn_trace(&self, v: Ptr<Visitor>) = Self::dyn_trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub base_base_without_name: BaseWithoutName,
    pub base_name_provider: NameProvider,
}

rt::derives!(GCed, base_base_without_name: BaseWithoutName);

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_base_without_name: BaseWithoutName::new(), base_name_provider: NameProvider::new() };
        this.vptr = Ptr::new(rt::table!(G_CED_VTABLE));
        this.base_name_provider.vptr = Ptr::new(rt::table!(G_CED_VTABLE, 1));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.base_name_provider.destroy(); }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

pub static G_CED_EXPECTED_NAME: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"GCed"));

impl GCed {
    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) { BaseWithoutName::trace(self, v); }

    #[inline]
    pub unsafe fn get_human_readable_name(&self) -> Ptr<i8> { c"GCed".p() }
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
        type_info: ptr::null(),
        slots: GCedVtable {
            trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
            get_human_readable_name: |p0| unsafe { (*p0).get_human_readable_name().raw() as *const i8 },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                GarbageCollected::<BaseWithoutName>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCed, base_name_provider) as isize),
        type_info: ptr::null(),
        slots: NameProviderVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(GCed, base_name_provider)).cast::<GCed>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(GCed, base_name_provider)).cast::<GCed>().destroy();
                GarbageCollected::<BaseWithoutName>::operator_delete(
                    Ptr::new(p0 as *mut u8).sub(offset_of!(GCed, base_name_provider)).cast(),
                );
            },
            get_human_readable_name: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GCed, base_name_provider))
                    .cast::<GCed>()
                    .get_human_readable_name()
                    .raw() as *const i8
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
pub unsafe fn get_expected_name_base_without_name() -> Ptr<i8> {
    if NameProvider::supports_cpp_class_names_as_object_names() {
        BASE_WITHOUT_NAME_EXPECTED_NAME.p().cast()
    } else {
        HIDDEN_NAME.p().cast()
    }
}

#[inline]
pub unsafe fn get_expected_name_external_data() -> Ptr<i8> {
    if NameProvider::supports_cpp_class_names_as_object_names() {
        EXTERNAL_DATA_EXPECTED_NAME.p().cast()
    } else {
        HIDDEN_NAME.p().cast()
    }
}

#[inline]
pub unsafe fn get_expected_name_g_ced() -> Ptr<i8> { G_CED_EXPECTED_NAME.p().cast() }

#[inline]
pub unsafe fn get_expected_name_g_ced_with_cpp_heap_external_js_ref() -> Ptr<i8> {
    if NameProvider::supports_cpp_class_names_as_object_names() {
        G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF_EXPECTED_NAME.p().cast()
    } else {
        HIDDEN_NAME.p().cast()
    }
}

#[inline]
pub unsafe fn get_expected_name_g_ced_with_js_ref() -> Ptr<i8> {
    if NameProvider::supports_cpp_class_names_as_object_names() {
        G_CED_WITH_JS_REF_EXPECTED_NAME.p().cast()
    } else {
        HIDDEN_NAME.p().cast()
    }
}

#[inline]
pub unsafe fn get_expected_name_compactable_g_ced() -> Ptr<i8> { EXPECTED_NAME.p().cast() }

pub unsafe fn get_extra_native_bytes(snapshot: Ptr<HeapSnapshot>) -> usize {
    snapshot.cast::<heap_snapshot_generator::HeapSnapshot>().extra_native_bytes()
}

pub unsafe fn for_each_entry_with_name(
    snapshot: Ptr<HeapSnapshot>,
    name: Ptr<i8>,
    callback: impl Fn(Ptr<HeapEntry>) + Copy,
) {
    let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
    let range = heap_snapshot.entries();
    let begin = range.begin::<12>();
    let end = range.end::<12>();
    while !eq(begin, end) {
        let entry = begin.deref();
        if strcmp(entry.name().raw(), name.raw()) == 0 {
            callback(entry);
        }
        begin.inc::<12>();
    }
}

pub unsafe fn check_size(snapshot: Ptr<HeapSnapshot>, name: Ptr<i8>, size: usize) {
    for_each_entry_with_name(snapshot, name, move |entry: Ptr<HeapEntry>| {
        expect_eq_2!(
            size.p(),
            Ptr::to(&mut entry.self_size()),
            usize,
            usize,
            c"size",
            c"entry.self_size()",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            354
        );
    });
}

pub unsafe fn get_cpp_size<T: Copy>(object: Ptr<T>) -> usize {
    HeapObjectHeader::from_object_mut(object.cast()).allocated_size::<{ AccessMode::NonAtomic as u8 }>()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestEmptySnapshotTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestEmptySnapshotTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestEmptySnapshotTest {
    pub unsafe fn test_body(&self) {
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true_2!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            367
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptySnapshot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 365)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 365), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 365), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestEmptySnapshotTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestEmptySnapshotTest>::new_unified_heap_snapshot_test_empty_snapshot_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestEmptySnapshotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_EMPTY_SNAPSHOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestEmptySnapshotTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByCppRootTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestRetainedByCppRootTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestRetainedByCppRootTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            gced = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_164_VALUE.p() })
            )
        );
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            374
        );
        expect_true_2!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_g_ced(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCed>()})", 377);
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_ROOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retained_by_cpp_root_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_ROOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"RetainedByCppRoot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 370)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 370), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 370), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestRetainedByCppRootTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestRetainedByCppRootTest>::new_unified_heap_snapshot_test_retained_by_cpp_root_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestRetainedByCppRootTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_ROOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainedByCppRootTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestConsistentIdTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestConsistentIdTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestConsistentIdTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            gced = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_346_VALUE.p() })
            )
        );
        let snapshot1 =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot1, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot1)",
            384
        );
        let snapshot2 =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot2, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot2)",
            386
        );
        rt::object!(vector<u32, allocator<u32>>, ids1 = get_ids(snapshot1, Ptr::to(&mut rt::scoped(string::with_value(get_expected_name_g_ced(), rt::zeroed!(allocator<i8>))).0)));
        rt::object!(vector<u32, allocator<u32>>, ids2 = get_ids(snapshot2, Ptr::to(&mut rt::scoped(string::with_value(get_expected_name_g_ced(), rt::zeroed!(allocator<i8>))).0)));
        expect_eq!(
            Ptr::to(&mut ids1.size()),
            Ptr::to(&mut 1),
            usize,
            usize,
            c"ids1.size()",
            c"size_t{1}",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            391
        );
        expect_eq!(
            Ptr::to(&mut ids2.size()),
            Ptr::to(&mut 1),
            usize,
            usize,
            c"ids2.size()",
            c"size_t{1}",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            392
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"ids1[0]".p(), c"ids2[0]".p(), ids1.index_mut(0), ids2.index_mut(0)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(),
                    393,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_CONSISTENT_ID_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_consistent_id_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_CONSISTENT_ID_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConsistentId".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 380)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 380), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 380), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestConsistentIdTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestConsistentIdTest>::new_unified_heap_snapshot_test_consistent_id_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestConsistentIdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_CONSISTENT_ID_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestConsistentIdTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithCustomSpace {
    pub base: TestWithPlatform,
}

rt::derives!(WithCppHeapWithCustomSpace, base: TestWithPlatform);

impl WithCppHeapWithCustomSpace {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }

    #[inline]
    pub unsafe fn get_custom_spaces(ret: Ptr<VectorCustomSpaceBase>) {
        *ret.m() = VectorCustomSpaceBase::new();
        let _custom_spaces = rt::guard(ret);
        ret.emplace_back_with_arg::<unique_ptr<CompactableCustomSpace, default_delete<CompactableCustomSpace>>, Ptr<unique_ptr<CompactableCustomSpace, default_delete<CompactableCustomSpace>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<CompactableCustomSpace, default_delete<CompactableCustomSpace>>>(CompactableCustomSpace::new())).0));
        core::mem::forget(_custom_spaces);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE));
        let a = V8::get_current_platform();
        rt::object!(VectorCustomSpaceBase, t = Self::get_custom_spaces());
        rt::scoped!(CppHeapCreateParams, t_2 = CppHeapCreateParams::new(t));
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(a, t_2.p()));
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
        type_info: ptr::null(),
        slots: WithCppHeapWithCustomSpaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceSnapshotTest {
    pub base: WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace_2>>,
}

rt::derives!(UnifiedHeapWithCustomSpaceSnapshotTest, base: WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace_2>>);

impl UnifiedHeapWithCustomSpaceSnapshotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace_2>>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_WITH_CUSTOM_SPACE_SNAPSHOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace_2>>::destroy(self);
    }

    #[inline]
    pub unsafe fn take_heap_snapshot(
        &self,
        stack_state: EmbedderStackState,
        snapshot_mode: HeapSnapshotMode,
    ) -> Ptr<HeapSnapshot> {
        let heap_profiler =
            WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
                .get_heap_profiler();
        let mut options = HeapSnapshotOptions::new();
        options.snapshot_mode = snapshot_mode;
        options.numerics_mode = NumericsMode::HideNumericValues;
        options.stack_state = stack_state;
        heap_profiler.take_heap_snapshot(options.p())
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
    type_info: ptr::null(),
    slots: UnifiedHeapWithCustomSpaceSnapshotTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest {
    pub base: UnifiedHeapWithCustomSpaceSnapshotTest,
}

rt::derives!(UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest, base: UnifiedHeapWithCustomSpaceSnapshotTest);

impl UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest {
    pub unsafe fn test_body(&self) {
        // Ensure that only things held by Persistent handles will remain after GC.
        rt::object!(
            no_css = DisableConservativeStackScanningScopeForTesting::construct(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
                    >,
                >::isolate_test_with_platform_with_cpp_heap_with_custom_space(self)
                .heap_mut()
            )
        );
        // Allocate an object that will be thrown away by the GC, so that there's
        // somewhere for the compactor to move stuff to.
        rt::object!(
            trash = BasicPersistent::<CompactableGCed, StrongPersistentPolicy>::construct_compactable_g_ced(
                make_garbage_collected::<CompactableGCed>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_580_VALUE.p() })
            )
        );
        // Create the object which we'll actually test.
        rt::object!(
            gced = BasicPersistent::<CompactableHolder, StrongPersistentPolicy>::construct_compactable_holder(
                make_garbage_collected_4::<CompactableHolder, _, _>(self.allocation_handle(), self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_561_VALUE.p() })
            )
        );
        // Release the persistent reference to the other object.
        trash.release();
        let original_pointer = gced.object.get().cast::<rt::c_void>();
        // This first snapshot should not trigger compaction of the cppgc heap because
        // the heap is still very small.
        let snapshot1 = self.take_heap_snapshot(EmbedderStackState::NoHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot1, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot1)",
            462
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_ptr::<CompactableGCed>(c"original_pointer".p(), c"gced->object.Get()".p(), original_pointer.p(), Ptr::to(&mut gced.object.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(),
                        463,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Manually run a GC with compaction. The GCed object should move.
        cpp_heap::CppHeap::from(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
                >,
            >::isolate_test_with_platform_with_cpp_heap_with_custom_space(self)
            .heap_mut()
            .cpp_heap(),
        )
        .compactor()
        .enable_for_next_gc_for_testing();
        invoke_major_gc_with_gc_flag(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
                >,
            >::isolate_test_with_platform_with_cpp_heap_with_custom_space(self),
            GCFlag::ReduceMemoryFootprint,
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_compactable_g_ced(c"original_pointer".p(), c"gced->object.Get()".p(), original_pointer.p(), Ptr::to(&mut gced.object.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(),
                        470,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // In the second heap snapshot, the moved object should still have the same
        // ID.
        let snapshot2 = self.take_heap_snapshot(EmbedderStackState::NoHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot2, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot2)",
            476
        );
        rt::object!(vector<u32, allocator<u32>>, ids1 = get_ids(snapshot1, Ptr::to(&mut rt::scoped(string::with_value(get_expected_name_compactable_g_ced(), rt::zeroed!(allocator<i8>))).0)));
        rt::object!(vector<u32, allocator<u32>>, ids2 = get_ids(snapshot2, Ptr::to(&mut rt::scoped(string::with_value(get_expected_name_compactable_g_ced(), rt::zeroed!(allocator<i8>))).0)));
        // Depending on build config, get_ids might have returned only the ID for the
        // CompactableGCed instance or it might have also returned the ID for the
        // CompactableHolder.
        expect_true!(
            ids1.size() == 1 || ids1.size() == 2,
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"ids1.size() == 1 || ids1.size() == 2",
            484
        );
        sort_wrap_iter(ids1.begin_mut(), ids1.end_mut());
        sort_wrap_iter(ids2.begin_mut(), ids2.end_mut());
        expect_eq_2!(ids1, ids2, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>, c"ids1", c"ids2", c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", 487);
    }
}

pub static UNIFIED_HEAP_WITH_CUSTOM_SPACE_SNAPSHOT_TEST_CONSISTENT_ID_AFTER_COMPACTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_with_custom_space_snapshot_test_consistent_id_after_compaction_test_test_info() {
    *UNIFIED_HEAP_WITH_CUSTOM_SPACE_SNAPSHOT_TEST_CONSISTENT_ID_AFTER_COMPACTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapWithCustomSpaceSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConsistentIdAfterCompaction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 439)).0), get_type_id_unified_heap_with_custom_space_snapshot_test(), SuiteApiResolver::<UnifiedHeapWithCustomSpaceSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 439), SuiteApiResolver::<UnifiedHeapWithCustomSpaceSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 439), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest>(TestFactoryImpl::<UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest>::new_unified_heap_with_custom_space_snapshot_test_consistent_id_after_compaction_test())).0).release().cast())
    };
}

impl UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapWithCustomSpaceSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            UNIFIED_HEAP_WITH_CUSTOM_SPACE_SNAPSHOT_TEST_CONSISTENT_ID_AFTER_COMPACTION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapWithCustomSpaceSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapWithCustomSpaceSnapshotTestConsistentIdAfterCompactionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            gced = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_518_VALUE.p() })
            )
        );
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            494
        );
        expect_true_2!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_CROSS_THREAD_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_g_ced(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppCrossThreadRootsName, GetExpectedName<GCed>()})", 497);
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_CROSS_THREAD_ROOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retained_by_cpp_cross_thread_root_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_CROSS_THREAD_ROOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"RetainedByCppCrossThreadRoot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 490)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 490), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 490), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest>::new_unified_heap_snapshot_test_retained_by_cpp_cross_thread_root_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_CROSS_THREAD_ROOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainedByCppCrossThreadRootTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByStackRootsTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestRetainedByStackRootsTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestRetainedByStackRootsTest {
    pub unsafe fn test_body(&self) {
        let mut gced: Ptr<GCed> = Ptr::null();
        rt::store_volatile(gced.p(), make_garbage_collected::<GCed>(self.allocation_handle()));
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            504
        );
        expect_true!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_STACK_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_g_ced(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppStackRootsName, GetExpectedName<GCed>()})", 507);
        expect_streq_2!(
            rt::load_volatile::<Ptr<GCed>>(gced.p()).get_human_readable_name(),
            get_expected_name_g_ced(),
            c"gced->GetHumanReadableName()",
            c"GetExpectedName<GCed>()",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            508
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_STACK_ROOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retained_by_stack_roots_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_STACK_ROOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"RetainedByStackRoots".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 500)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 500), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 500), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestRetainedByStackRootsTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestRetainedByStackRootsTest>::new_unified_heap_snapshot_test_retained_by_stack_roots_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestRetainedByStackRootsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_STACK_ROOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainedByStackRootsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest {
    pub unsafe fn test_body(&self) {
        // Keep keys alive in case we trigger GC during create_ephemeron_container.
        rt::scoped!(VectorEphemeronKey, keys = VectorEphemeronKey::new());
        let container = create_ephemeron_container(keys.p(), self.allocation_handle());
        let backing = container.backing();
        // Here we want to clear the vector of Persistents to demonstrate the keys are
        // kept alive just from the backing pointer on the stack.
        keys.clear_2();
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        assert_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            524
        );
        let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
        let backing_entry = get_entry_for(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            heap_snapshot,
            backing,
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            backing_entry.p(),
            HeapEntry,
            c"backing_entry",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            531
        );
        expect_true!(
            is_retained_by_cpp_stack_root(heap_snapshot, backing_entry),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsRetainedByCppStackRoot(heap_snapshot, *backing_entry)",
            532
        );
        // Because the backing is reachable from stack, the backing object has an edge
        // to each key in it, as well as an ephemeron edge to each value.
        expect_eq!(
            Ptr::to(&mut ((2 * EphemeronContainerBacking::EPHEMERON_COUNT) as i32)),
            Ptr::to(&mut backing_entry.children_count()),
            i32,
            i32,
            c"static_cast<int>(2 * EphemeronContainerBacking::kEphemeronCount)",
            c"backing_entry->children_count()",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            536
        );
        for i in 0..EphemeronContainerBacking::EPHEMERON_COUNT {
            let key_entry = get_entry_for(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                heap_snapshot,
                container.key(i),
            );
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                key_entry.p(),
                HeapEntry,
                c"key_entry",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                541
            );
            let value_entry = get_entry_for(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                heap_snapshot,
                container.value(i),
            );
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                value_entry.p(),
                HeapEntry,
                c"value_entry",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                544
            );
            // The ephemeron container backing is reachable from stack, so the container
            // has an edge to all keys.
            let backing_to_key = find_first_edge_to(backing_entry, key_entry);
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                backing_to_key.p(),
                HeapGraphEdge,
                c"backing_to_key",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                550
            );
            expect_eq!(
                Ptr::to(&mut HeapGraphEdgeType::Element),
                Ptr::to(&mut backing_to_key.type_()),
                HeapGraphEdgeType,
                HeapGraphEdgeType,
                c"HeapGraphEdge::kElement",
                c"backing_to_key->type()",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                551
            );
            rt::object!(expected_name = stringstream::construct());
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            expected_name.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c" / part of key (".p(),
                                        ),
                                        key_entry.name(),
                                    ),
                                    c" @".p(),
                                )
                                .shl_u32(key_entry.id()),
                                c") -> value (".p(),
                            ),
                            value_entry.name(),
                        ),
                        c" @".p(),
                    )
                    .shl_u32(value_entry.id()),
                    c") pair in WeakMap (table @".p(),
                )
                .shl_u32(backing_entry.id()),
                c")".p(),
            );
            // Each key has an edge to its linked ephemeron value.
            let key_to_value = find_first_edge_to(key_entry, value_entry);
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                key_to_value.p(),
                HeapGraphEdge,
                c"key_to_value",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                562
            );
            expect_eq!(
                Ptr::to(&mut HeapGraphEdgeType::Internal),
                Ptr::to(&mut key_to_value.type_()),
                HeapGraphEdgeType,
                HeapGraphEdgeType,
                c"HeapGraphEdge::kInternal",
                c"key_to_value->type()",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                563
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let a = string_view::from_value(key_to_value.name());
                        rt::temp!(t, string);
                        expected_name.str(t.p());
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(a.ends_with(t.live().to_basic_string_view())),
                            expected_result: true,
                        }
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"std::string_view(key_to_value->name()).ends_with(expected_name.str())".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            565,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            // The backing also has an edge to the linked ephemeron value.
            let backing_to_value = find_first_edge_to(backing_entry, value_entry);
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                backing_to_value.p(),
                HeapGraphEdge,
                c"backing_to_value",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                570
            );
            expect_eq!(
                Ptr::to(&mut HeapGraphEdgeType::Internal),
                Ptr::to(&mut backing_to_value.type_()),
                HeapGraphEdgeType,
                HeapGraphEdgeType,
                c"HeapGraphEdge::kInternal",
                c"backing_to_value->type()",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                571
            );
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let a = string_view::from_value(backing_to_value.name());
                    rt::temp!(t, string);
                    expected_name.str(t.p());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(a.ends_with(t.live().to_basic_string_view())),
                        expected_result: true,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"std::string_view(backing_to_value->name()) .ends_with(expected_name.str())".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        573,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_REACHABLE_FROM_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_ephemeron_container_reachable_from_stack_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_REACHABLE_FROM_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"EphemeronContainerReachableFromStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 511)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 511), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 511), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest>::new_unified_heap_snapshot_test_ephemeron_container_reachable_from_stack_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_REACHABLE_FROM_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestEphemeronContainerReachableFromStackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(VectorEphemeronKey, keys = VectorEphemeronKey::new());
        rt::object!(
            container = BasicPersistent::<EphemeronContainer, StrongPersistentPolicy>::construct_ephemeron_container(
                create_ephemeron_container(keys.p(), self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_333_VALUE.p() })
            )
        );
        let snapshot = self.take_heap_snapshot(EmbedderStackState::NoHeapPointers, HeapSnapshotMode::ExposeInternals);
        let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
        expect_eq_6!(
            Ptr::null(),
            get_entry_by_name(
                heap_snapshot,
                EXPECTED_CPP_STACK_ROOTS_NAME.p().cast(),
                optional_2::from_nullopt_t(NULLOPT)
            ),
            HeapEntry,
            c"GetEntryByName(heap_snapshot, kExpectedCppStackRootsName)",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            587
        );
        let backing_entry = get_entry_for(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            heap_snapshot,
            container.backing(),
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            backing_entry.p(),
            HeapEntry,
            c"backing_entry",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            591
        );
        // The ephemeron container backing now gets ephemeron edges to values even
        // when not reachable from stack.
        expect_eq!(
            Ptr::to(&mut (EphemeronContainerBacking::EPHEMERON_COUNT as i32)),
            Ptr::to(&mut backing_entry.children_count()),
            i32,
            i32,
            c"static_cast<int>(EphemeronContainerBacking::kEphemeronCount)",
            c"backing_entry->children_count()",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            595
        );
        for i in 0..EphemeronContainerBacking::EPHEMERON_COUNT {
            let key_entry = get_entry_for(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                heap_snapshot,
                container.key(i),
            );
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                key_entry.p(),
                HeapEntry,
                c"key_entry",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                600
            );
            let value_entry = get_entry_for(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                heap_snapshot,
                container.value(i),
            );
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                value_entry.p(),
                HeapEntry,
                c"value_entry",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                603
            );
            rt::object!(expected_name = stringstream::construct());
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            expected_name.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c" / part of key (".p(),
                                        ),
                                        key_entry.name(),
                                    ),
                                    c" @".p(),
                                )
                                .shl_u32(key_entry.id()),
                                c") -> value (".p(),
                            ),
                            value_entry.name(),
                        ),
                        c" @".p(),
                    )
                    .shl_u32(value_entry.id()),
                    c") pair in WeakMap (table @".p(),
                )
                .shl_u32(backing_entry.id()),
                c")".p(),
            );
            // Each key has an edge to its linked ephemeron value.
            let key_to_value = find_first_edge_to(key_entry, value_entry);
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                key_to_value.p(),
                HeapGraphEdge,
                c"key_to_value",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                614
            );
            expect_eq!(
                Ptr::to(&mut HeapGraphEdgeType::Internal),
                Ptr::to(&mut key_to_value.type_()),
                HeapGraphEdgeType,
                HeapGraphEdgeType,
                c"HeapGraphEdge::kInternal",
                c"key_to_value->type()",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                615
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let a = string_view::from_value(key_to_value.name());
                        rt::temp!(t, string);
                        expected_name.str(t.p());
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(a.ends_with(t.live().to_basic_string_view())),
                            expected_result: true,
                        }
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"std::string_view(key_to_value->name()).ends_with(expected_name.str())".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            617,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            // The backing also has an edge to the linked ephemeron value.
            let backing_to_value = find_first_edge_to(backing_entry, value_entry);
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                backing_to_value.p(),
                HeapGraphEdge,
                c"backing_to_value",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                622
            );
            expect_eq!(
                Ptr::to(&mut HeapGraphEdgeType::Internal),
                Ptr::to(&mut backing_to_value.type_()),
                HeapGraphEdgeType,
                HeapGraphEdgeType,
                c"HeapGraphEdge::kInternal",
                c"backing_to_value->type()",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                623
            );
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let a = string_view::from_value(backing_to_value.name());
                    rt::temp!(t, string);
                    expected_name.str(t.p());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(a.ends_with(t.live().to_basic_string_view())),
                        expected_result: true,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"std::string_view(backing_to_value->name()) .ends_with(expected_name.str())".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        625,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_NOT_REACHABLE_FROM_STACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_ephemeron_container_not_reachable_from_stack_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_NOT_REACHABLE_FROM_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"EphemeronContainerNotReachableFromStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 577)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 577), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 577), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest>::new_unified_heap_snapshot_test_ephemeron_container_not_reachable_from_stack_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_EPHEMERON_CONTAINER_NOT_REACHABLE_FROM_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestEphemeronContainerNotReachableFromStackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(
            traced = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self
                    )
                )
            )
        );
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            639
        );
        expect_true_2!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_STACK_TRACED_HANDLES_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(c"Object".p(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppStackTracedHandlesName, \"Object\"})", 642);
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_STACK_ROOT_TRACED_REFERENCE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retained_by_cpp_stack_root_traced_reference_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_STACK_ROOT_TRACED_REFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"RetainedByCppStackRootTracedReference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 629)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 629), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 629), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest>::new_unified_heap_snapshot_test_retained_by_cpp_stack_root_traced_reference_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_RETAINED_BY_CPP_STACK_ROOT_TRACED_REFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainedByCppStackRootTracedReferenceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithTracedReference {
    pub v8_object: TracedReference<Object>,
}

impl GCedWithTracedReference {
    #[inline]
    pub unsafe fn new() -> Self { Self { v8_object: TracedReference::new() } }
}

rt::forward!(GCedWithTracedReference as New: new() -> Self = Self::new);

impl GCedWithTracedReference {
    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {
        v.trace_object::<_, TraceTraitTracedReference<TracedReference<Object>>>(self.v8_object.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestNoWeakTracedReferenceTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestNoWeakTracedReferenceTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestNoWeakTracedReferenceTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let mut gced: Ptr<GCedWithTracedReference> = Ptr::null();
        rt::store_volatile(gced.p(), make_garbage_collected::<GCedWithTracedReference>(self.allocation_handle()));
        rt::load_volatile::<Ptr<GCedWithTracedReference>>(gced.p()).v8_object.reset(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::to(&mut Object::make(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))),
        );
        let snapshot = self.take_heap_snapshot(EmbedderStackState::NoHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            668
        );
        expect_false!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_STACK_TRACED_HANDLES_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(c"Object".p(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppStackTracedHandlesName, \"Object\"})", 671);
        expect_false_2!(
            contains_retaining_path(
                snapshot,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"(Traced handles)".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"Object".p(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                false
            ),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, \"(Traced handles)\", \"Object\"})",
            673
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_NO_WEAK_TRACED_REFERENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_no_weak_traced_reference_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_NO_WEAK_TRACED_REFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoWeakTracedReference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 657)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 657), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 657), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestNoWeakTracedReferenceTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestNoWeakTracedReferenceTest>::new_unified_heap_snapshot_test_no_weak_traced_reference_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestNoWeakTracedReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_NO_WEAK_TRACED_REFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestNoWeakTracedReferenceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            base_without_name = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(
                make_garbage_collected::<BaseWithoutName>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_132_VALUE.p() })
            )
        );
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            680
        );
        expect_true!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_base_without_name(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>()})", 683);
        check_size(snapshot, get_expected_name_base_without_name(), get_cpp_size(base_without_name.get()));
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_extra_native_bytes(snapshot)),
            u32,
            usize,
            c"0u",
            c"GetExtraNativeBytes(snapshot)",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            686
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITH_INTERNAL_DETAILS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retaining_unnamed_type_with_internal_details_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITH_INTERNAL_DETAILS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"RetainingUnnamedTypeWithInternalDetails".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 676)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 676), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 676), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest>::new_unified_heap_snapshot_test_retaining_unnamed_type_with_internal_details_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITH_INTERNAL_DETAILS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainingUnnamedTypeWithInternalDetailsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            base_without_name = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(
                make_garbage_collected::<BaseWithoutName>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_23_VALUE.p() })
            )
        );
        let snapshot = self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::Regular);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            695
        );
        expect_true!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_base_without_name(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>()})", 698);
        check_size(snapshot, get_expected_name_base_without_name(), get_cpp_size(base_without_name.get()));
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_extra_native_bytes(snapshot)),
            u32,
            usize,
            c"0u",
            c"GetExtraNativeBytes(snapshot)",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            701
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITHOUT_INTERNAL_DETAILS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retaining_unnamed_type_without_internal_details_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITHOUT_INTERNAL_DETAILS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"RetainingUnnamedTypeWithoutInternalDetails".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 689)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 689), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 689), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest>::new_unified_heap_snapshot_test_retaining_unnamed_type_without_internal_details_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_UNNAMED_TYPE_WITHOUT_INTERNAL_DETAILS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainingUnnamedTypeWithoutInternalDetailsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            base_without_name = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(
                make_garbage_collected::<BaseWithoutName>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_35_VALUE.p() })
            )
        );
        let a = make_garbage_collected::<GCed>(self.allocation_handle()).cast::<BaseWithoutName>();
        base_without_name.next.assign_ptr(a);
        let snapshot = self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::Regular);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            712
        );
        expect_true!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_base_without_name(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_g_ced(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>(), GetExpectedName<GCed>()})", 716);
        check_size(snapshot, get_expected_name_base_without_name(), get_cpp_size(base_without_name.get()));
        check_size(snapshot, get_expected_name_g_ced(), get_cpp_size(base_without_name.next.get()));
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_extra_native_bytes(snapshot)),
            u32,
            usize,
            c"0u",
            c"GetExtraNativeBytes(snapshot)",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            721
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_NAMED_THROUGH_UNNAMED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_retaining_named_through_unnamed_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_NAMED_THROUGH_UNNAMED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"RetainingNamedThroughUnnamed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 704)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 704), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 704), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest>::new_unified_heap_snapshot_test_retaining_named_through_unnamed_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_RETAINING_NAMED_THROUGH_UNNAMED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestRetainingNamedThroughUnnamedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestPendingCallStackTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestPendingCallStackTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestPendingCallStackTest {
    pub unsafe fn test_body(&self) {
        // Test ensures that the algorithm handles references into the current call
        // stack.
        //
        // Graph:
        //   Persistent -> BaseWithoutName (2) <-> BaseWithoutName (1) -> GCed (3)
        //
        // Visitation order is (1)->(2)->(3) which is a corner case, as when following
        // back from (2)->(1) the object in (1) is already visited and will only later
        // be marked as visible.
        let first = make_garbage_collected::<BaseWithoutName>(self.allocation_handle());
        let second = make_garbage_collected::<BaseWithoutName>(self.allocation_handle());
        first.next.assign_ptr(second);
        first.next.next.assign_ptr(first);
        let third = make_garbage_collected::<GCed>(self.allocation_handle());
        first.next2.assign_ptr(third.cast());
        rt::object!(
            holder = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(
                second,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_182_VALUE.p() })
            )
        );
        let snapshot = self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::Regular);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            747
        );
        expect_true!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_base_without_name(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_base_without_name(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_g_ced(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>(), GetExpectedName<BaseWithoutName>(), GetExpectedName<GCed>()})", 752);
        check_size(snapshot, get_expected_name_base_without_name(), get_cpp_size(first));
        check_size(snapshot, get_expected_name_g_ced(), get_cpp_size(third));
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_extra_native_bytes(snapshot)),
            u32,
            usize,
            c"0u",
            c"GetExtraNativeBytes(snapshot)",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            755
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_PENDING_CALL_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_pending_call_stack_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_PENDING_CALL_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"PendingCallStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 724)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 724), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 724), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestPendingCallStackTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestPendingCallStackTest>::new_unified_heap_snapshot_test_pending_call_stack_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestPendingCallStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_PENDING_CALL_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestPendingCallStackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestReferenceToFinishedSCCTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestReferenceToFinishedSCCTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestReferenceToFinishedSCCTest {
    pub unsafe fn test_body(&self) {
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
        rt::object!(
            hidden_holder = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(
                make_garbage_collected::<BaseWithoutName>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_344_VALUE.p() })
            )
        );
        let first = make_garbage_collected::<BaseWithoutName>(self.allocation_handle());
        let second = make_garbage_collected::<BaseWithoutName>(self.allocation_handle());
        first.next.assign_ptr(second);
        {
            rt::local!(t, BasicMember<BaseWithoutName, StrongMemberTag, DijkstraWriteBarrierPolicy>);
            second.next.assign_move({
                t.construct_from_base_without_name((*hidden_holder).deref());
                t
            });
        }
        second.next2.assign_ptr(first);
        first.next2.assign_ptr(make_garbage_collected::<GCed>(self.allocation_handle()).cast());
        rt::object!(
            holder = BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::construct_base_without_name(
                first,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_121_VALUE.p() })
            )
        );
        let snapshot = self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::Regular);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            787
        );
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = {
                rt::temp!(t, [string; 6]);
                let a = t.p().cast::<string>();
                *a.m() = string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>));
                *a.add(1).m() = string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>));
                *a.add(2).m() = string::with_value(get_expected_name_base_without_name(), rt::zeroed!(allocator<i8>));
                *a.add(3).m() = string::with_value(get_expected_name_base_without_name(), rt::zeroed!(allocator<i8>));
                *a.add(4).m() = string::with_value(get_expected_name_base_without_name(), rt::zeroed!(allocator<i8>));
                *a.add(5).m() = string::with_value(get_expected_name_g_ced(), rt::zeroed!(allocator<i8>));
                rt::temp!(t_2, vector<string, allocator<string>>);
                *t_2.p().m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(contains_retaining_path(snapshot, t_2.live(), false)),
                    expected_result: true,
                }
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc");
            rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>(), GetExpectedName<BaseWithoutName>(), GetExpectedName<BaseWithoutName>(), GetExpectedName<GCed>()})".p(), c"false".p(), c"true".p()));
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    792,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_REFERENCE_TO_FINISHED_SCC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_reference_to_finished_scc_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_REFERENCE_TO_FINISHED_SCC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReferenceToFinishedSCC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 758)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 758), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 758), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestReferenceToFinishedSCCTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestReferenceToFinishedSCCTest>::new_unified_heap_snapshot_test_reference_to_finished_scc_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestReferenceToFinishedSCCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_REFERENCE_TO_FINISHED_SCC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestReferenceToFinishedSCCTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithJSRef {
    pub vptr: Ptr<rt::Table>,
    pub v8_object: TracedReference<Object>,
    pub detachedness: NodeDetachedness,
}

impl GCedWithJSRef {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(G_CED_WITH_JS_REF_VTABLE)),
            v8_object: TracedReference::new(),
            detachedness: NodeDetachedness::Unknown,
        }
    }
}

rt::forward!(GCedWithJSRef as New: new() -> Self = Self::new);

pub static G_CED_WITH_JS_REF_EXPECTED_NAME: rt::Const<[i8; 51]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::GCedWithJSRef"));

impl GCedWithJSRef {
    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {
        v.trace_object::<_, TraceTraitTracedReference<TracedReference<Object>>>(self.v8_object.p());
    }

    #[inline]
    pub unsafe fn set_v8_object(&self, isolate: Ptr<Isolate>, object: Local<Object>) {
        self.v8_object.reset(isolate, object.p());
    }

    #[inline]
    pub unsafe fn wrapper(&self) -> Ptr<TracedReference<Object>> { self.v8_object.p() }

    #[inline]
    pub unsafe fn set_detachedness(&self, detachedness: NodeDetachedness) { self.m().detachedness = detachedness; }

    #[inline]
    pub unsafe fn detachedness(&self) -> NodeDetachedness { self.detachedness }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithJSRefVtable {
    pub trace: unsafe fn(*const GCedWithJSRef, *mut Visitor),
}

pub static G_CED_WITH_JS_REF_VTABLE: rt::Const<(rt::VTable<GCedWithJSRefVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedWithJSRefVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::derives!(GCedWithJSRef as GarbageCollected<GCedWithJSRef>);

rt::forward!(GCedWithJSRef as Trace: trace(&self, v: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsTestingScope {
    pub isolate: Ptr<Isolate>,
    pub handle_scope: HandleScope,
    pub context: Local<Context>,
    pub context_scope: ContextScope,
}

impl JsTestingScope {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.context_scope.destroy();
        self.handle_scope.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().handle_scope = HandleScope::new(isolate);
        self.m().context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.context_scope.construct(self.context);
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn context(&self) -> Local<Context> { self.context }
}

impl rt::Destroy for JsTestingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsTestingScope) { JsTestingScope::destroy(&*this) }
}

pub unsafe fn setup_wrapper_wrappable_pair(
    ret: Ptr<BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>>,
    testing_scope: Ptr<JsTestingScope>,
    allocation_handle: Ptr<AllocationHandle>,
    name: Ptr<i8>,
    detachedness: NodeDetachedness,
) {
    ret.construct_g_ced_with_js_ref(
        make_garbage_collected::<GCedWithJSRef>(allocation_handle),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_161_VALUE.p() }),
    );
    let _gc_w_js_ref = rt::guard(ret);
    let wrapper_object = WrapperHelper::create_wrapper(testing_scope.context(), ret.get().cast(), name);
    ret.set_v8_object(testing_scope.isolate(), wrapper_object);
    ret.set_detachedness(detachedness);
    core::mem::forget(_gc_w_js_ref);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest {
    pub unsafe fn test_body(&self) {
        // Test ensures that a C++->JS reference forces an object to be visible in the
        // snapshot.
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))
        );
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, self.allocation_handle(), c"LeafJSObject".p(), NodeDetachedness::Unknown));
        // Reset the JS->C++ ref or otherwise the nodes would be merged.
        WrapperHelper::reset_wrappable_connection(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            gc_w_js_ref.wrapper().get(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)),
        );
        let snapshot = self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::Regular);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            871
        );
        expect_true_2!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_g_ced_with_js_ref(), rt::zeroed!(allocator<i8>)), string::with_value(c"LeafJSObject".p(), rt::zeroed!(allocator<i8>))]).0))).0), true), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath(*snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), \"LeafJSObject\"}, true)", 876);
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_JS_REFERENCE_FORCES_VISIBLE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_js_reference_forces_visible_object_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_JS_REFERENCE_FORCES_VISIBLE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSReferenceForcesVisibleObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 859)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 859), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 859), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest>::new_unified_heap_snapshot_test_js_reference_forces_visible_object_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_JS_REFERENCE_FORCES_VISIBLE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestJSReferenceForcesVisibleObjectTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest {
    pub unsafe fn test_body(&self) { self.test_merged_wrapper_node(HeapSnapshotMode::ExposeInternals); }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITH_INTERNAL_DETAILS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_merged_wrapper_node_with_internal_details_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITH_INTERNAL_DETAILS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergedWrapperNodeWithInternalDetails".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 915)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 915), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 915), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest>::new_unified_heap_snapshot_test_merged_wrapper_node_with_internal_details_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITH_INTERNAL_DETAILS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestMergedWrapperNodeWithInternalDetailsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest {
    pub unsafe fn test_body(&self) { self.test_merged_wrapper_node(HeapSnapshotMode::Regular); }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITHOUT_INTERNAL_DETAILS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_merged_wrapper_node_without_internal_details_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITHOUT_INTERNAL_DETAILS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergedWrapperNodeWithoutInternalDetails".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 919)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 919), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 919), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest>::new_unified_heap_snapshot_test_merged_wrapper_node_without_internal_details_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_WRAPPER_NODE_WITHOUT_INTERNAL_DETAILS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestMergedWrapperNodeWithoutInternalDetailsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
        isolate: Ptr<Isolate>,
        v8_value: Ptr<Local<Value>>,
        p3: u16,
        p4: Ptr<rt::c_void>,
    ) -> NodeDetachedness {
        *CALLBACK_COUNT.p().m() = (*CALLBACK_COUNT.p()).wrapping_add(1);
        WrapperHelper::unwrap_as::<GCedWithJSRef>(isolate, v8_value.as_()).detachedness()
    }

    pub unsafe fn get_detachedness_plain(
        p0: *mut Isolate,
        p1: *const Local<Value>,
        p2: u16,
        p3: *mut rt::c_void,
    ) -> u8 {
        Self::get_detachedness(Ptr::new(p0), Ptr::new(p1), p2, Ptr::new(p3)) as u8
    }

    #[inline]
    pub unsafe fn reset() { *CALLBACK_COUNT.p().m() = 0; }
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
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest {
    pub unsafe fn test_body(&self) {
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let heap_profiler = isolate.get_heap_profiler();
        heap_profiler.set_get_detachedness_callback(Some(DetachednessHandler::get_detachedness_plain), Ptr::null());
        // Test ensures that objects that are retained by a JS reference are obtained
        // by the get_detached_js_wrapper_objects() function
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))
        );
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, self.allocation_handle(), c"Obj".p(), NodeDetachedness::Detached));
        // Ensure we are obtaining a Detached Wrapper
        let _cmp: bool = {
            rt::temp!(t, VectorValueLocal);
            heap_profiler.get_detached_js_wrapper_objects(t.p());
            cmp_eq_impl_i32_usize(1, t.live().size())
        };
        rt::check!(_cmp, v8_fatal, c"1 == heap_profiler->GetDetachedJSWrapperObjects().size()");
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref_not_detached = setup_wrapper_wrappable_pair(testing_scope, self.allocation_handle(), c"Obj".p(), NodeDetachedness::Attached));
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref_unknown = setup_wrapper_wrappable_pair(testing_scope, self.allocation_handle(), c"Obj".p(), NodeDetachedness::Unknown));
        // Ensure we are only obtaining Wrappers that are Detached
        let _cmp: bool = {
            rt::temp!(t, VectorValueLocal);
            heap_profiler.get_detached_js_wrapper_objects(t.p());
            cmp_eq_impl_i32_usize(1, t.live().size())
        };
        rt::check!(_cmp, v8_fatal, c"1 == heap_profiler->GetDetachedJSWrapperObjects().size()");
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref2 = setup_wrapper_wrappable_pair(testing_scope, self.allocation_handle(), c"Obj".p(), NodeDetachedness::Detached));
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref3 = setup_wrapper_wrappable_pair(testing_scope, self.allocation_handle(), c"Obj".p(), NodeDetachedness::Detached));
        // Ensure we are obtaining all Detached Wrappers
        let _cmp: bool = {
            rt::temp!(t, VectorValueLocal);
            heap_profiler.get_detached_js_wrapper_objects(t.p());
            cmp_eq_impl_i32_usize(3, t.live().size())
        };
        rt::check!(_cmp, v8_fatal, c"3 == heap_profiler->GetDetachedJSWrapperObjects().size()");
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_DETACHED_OBJECTS_RETAINED_BY_JS_REFERENCE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_detached_objects_retained_by_js_reference_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_DETACHED_OBJECTS_RETAINED_BY_JS_REFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"DetachedObjectsRetainedByJSReference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 952)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 952), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 952), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest>::new_unified_heap_snapshot_test_detached_objects_retained_by_js_reference_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_DETACHED_OBJECTS_RETAINED_BY_JS_REFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestDetachedObjectsRetainedByJSReferenceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest {
    pub unsafe fn test_body(&self) {
        // Test ensures that C++ objects with TracedReference have their V8 objects
        // not merged and queried for detachedness if the backreference is invalid.
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))
        );
        // Marking the object as attached. The check below queries for unknown, making
        // sure that the state is not propagated.
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, self.allocation_handle(), c"MergedObject".p(), NodeDetachedness::Attached));
        DetachednessHandler::reset();
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .get_heap_profiler()
            .set_get_detachedness_callback(Some(DetachednessHandler::get_detachedness_plain), Ptr::null());
        WrapperHelper::reset_wrappable_connection(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            gc_w_js_ref.wrapper().get(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)),
        );
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_eq!(
            Ptr::to(&mut 0),
            CALLBACK_COUNT.p(),
            u32,
            usize,
            c"0u",
            c"DetachednessHandler::callback_count",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1003
        );
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1004
        );
        expect_true!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_g_ced_with_js_ref(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath(*snapshot, { kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), })", 1010);
        for_each_entry_with_name(snapshot, get_expected_name_g_ced_with_js_ref(), |entry: Ptr<HeapEntry>| {
            expect_eq_2!(
                EXPECTED_DETACHED_VALUE_FOR_UNKNOWN_STATIC.p(),
                Ptr::to(&mut entry.detachedness()),
                u8,
                u8,
                c"kExpectedDetachedValueForUnknown",
                c"entry.detachedness()",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                1013
            );
        });
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_NO_TRIGGER_FOR_STAND_ALONE_TRACED_REFERENCE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_no_trigger_for_stand_alone_traced_reference_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_NO_TRIGGER_FOR_STAND_ALONE_TRACED_REFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoTriggerForStandAloneTracedReference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 988)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 988), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 988), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest>::new_unified_heap_snapshot_test_no_trigger_for_stand_alone_traced_reference_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_NO_TRIGGER_FOR_STAND_ALONE_TRACED_REFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestNoTriggerForStandAloneTracedReferenceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest {
    pub unsafe fn test_body(&self) {
        // Test ensures that objects with JS references that have a valid back
        // reference set do have their detachedness state queried and set (attached
        // version).
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))
        );
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, self.allocation_handle(), c"MergedObject".p(), NodeDetachedness::Attached));
        DetachednessHandler::reset();
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .get_heap_profiler()
            .set_get_detachedness_callback(Some(DetachednessHandler::get_detachedness_plain), Ptr::null());
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_eq!(
            Ptr::to(&mut 1),
            CALLBACK_COUNT.p(),
            u32,
            usize,
            c"1u",
            c"DetachednessHandler::callback_count",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1029
        );
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1030
        );
        expect_true!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_g_ced_with_js_ref(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath(*snapshot, { kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), })", 1036);
        for_each_entry_with_name(snapshot, get_expected_name_g_ced_with_js_ref(), |entry: Ptr<HeapEntry>| {
            expect_eq_2!(
                EXPECTED_DETACHED_VALUE_FOR_ATTACHED_STATIC.p(),
                Ptr::to(&mut entry.detachedness()),
                u8,
                u8,
                c"kExpectedDetachedValueForAttached",
                c"entry.detachedness()",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                1039
            );
        });
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_ATTACHED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_trigger_detachedness_callback_setting_attached_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_ATTACHED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"TriggerDetachednessCallbackSettingAttached".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1017)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1017), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1017), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest>::new_unified_heap_snapshot_test_trigger_detachedness_callback_setting_attached_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_ATTACHED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingAttachedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest {
    pub unsafe fn test_body(&self) {
        // Test ensures that objects with JS references that have a valid back
        // reference set do have their detachedness state queried and set (detached
        // version).
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))
        );
        rt::object!(BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>, gc_w_js_ref = setup_wrapper_wrappable_pair(testing_scope, self.allocation_handle(), c"MergedObject".p(), NodeDetachedness::Detached));
        DetachednessHandler::reset();
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .get_heap_profiler()
            .set_get_detachedness_callback(Some(DetachednessHandler::get_detachedness_plain), Ptr::null());
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_eq!(
            Ptr::to(&mut 1),
            CALLBACK_COUNT.p(),
            u32,
            usize,
            c"1u",
            c"DetachednessHandler::callback_count",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1055
        );
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1056
        );
        expect_true!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_g_ced_with_js_ref(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath(*snapshot, { kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), })", 1062);
        for_each_entry_with_name(snapshot, get_expected_name_g_ced_with_js_ref(), |entry: Ptr<HeapEntry>| {
            expect_eq_2!(
                EXPECTED_DETACHED_VALUE_FOR_DETACHED_STATIC.p(),
                Ptr::to(&mut entry.detachedness()),
                u8,
                u8,
                c"kExpectedDetachedValueForDetached",
                c"entry.detachedness()",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                1065
            );
        });
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_DETACHED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_trigger_detachedness_callback_setting_detached_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_DETACHED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"TriggerDetachednessCallbackSettingDetached".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1043)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1043), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1043), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest>::new_unified_heap_snapshot_test_trigger_detachedness_callback_setting_detached_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_TRIGGER_DETACHEDNESS_CALLBACK_SETTING_DETACHED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestTriggerDetachednessCallbackSettingDetachedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedContext {
    pub base: NameProvider,
    /// This is needed to merge the nodes in the heap snapshot.
    pub object: TracedReference<Object>,
    pub context: TracedReference<Context>,
    pub detachedness: NodeDetachedness,
}

rt::derives!(WrappedContext, base: NameProvider);

impl WrappedContext {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<WrappedContextVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { NameProvider::destroy(self); }
}

pub static WRAPPED_CONTEXT_EXPECTED_NAME: rt::Const<[i8; 21]> = rt::Const::new(rt::chars(b"cppgc WrappedContext"));

impl WrappedContext {
    /// Cycle:
    /// Context -> EmbdderData -> WrappedContext JS object -> WrappedContext cppgc
    /// object -> Context
    #[inline]
    pub unsafe fn make(ret: Ptr<BasicPersistent<Self, StrongPersistentPolicy>>, mut isolate: Ptr<Isolate>) {
        let mut context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let mut obj = WrapperHelper::create_wrapper(context, Ptr::null(), c"js WrappedContext".p());
        context.set_embedder_data_v3(Self::CONTEXT_DATA_INDEX, Local::from_local_object(obj));
        ret.construct_wrapped_context(
            make_garbage_collected_3::<Self, _, _, _, _, _>(
                isolate.get_cpp_heap().get_allocation_handle(),
                isolate.p(),
                obj.p(),
                context.p(),
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_549_VALUE.p() }),
        );
        let _ref = rt::guard(ret);
        WrapperHelper::set_wrappable_connection(isolate, obj, ret.get().cast());
        core::mem::forget(_ref);
    }

    #[inline]
    pub unsafe fn get_detachedness(
        isolate: Ptr<Isolate>,
        v8_value: Local<Value>,
        p3: u16,
        p4: Ptr<rt::c_void>,
    ) -> NodeDetachedness {
        WrapperHelper::unwrap_as::<Self>(isolate, v8_value.as_()).detachedness()
    }

    pub unsafe fn get_detachedness_plain(
        p0: *mut Isolate,
        p1: *const Local<Value>,
        p2: u16,
        p3: *mut rt::c_void,
    ) -> u8 {
        Self::get_detachedness(Ptr::new(p0), *p1, p2, Ptr::new(p3)) as u8
    }

    #[inline]
    pub unsafe fn get_human_readable_name(&self) -> Ptr<i8> { WRAPPED_CONTEXT_EXPECTED_NAME.p().cast() }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {
        v.trace_object::<_, TraceTraitTracedReference<TracedReference<Object>>>(self.object.p());
        v.trace_object::<_, TraceTraitTracedReference<TracedReference<Context>>>(self.context.p());
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, object: Local<Object>, context: Local<Context>) {
        *self.p().cast::<NameProvider>().m() = NameProvider::new();
        self.m().vptr = Ptr::new(rt::table!(WRAPPED_CONTEXT_VTABLE));
        self.m().object = TracedReference::<Object>::new();
        self.m().context = TracedReference::<Context>::new();
        self.m().detachedness = NodeDetachedness::Unknown;
        self.object.reset(isolate, object.p());
        self.context.reset(isolate, context.p());
    }

    #[inline]
    pub unsafe fn set_detachedness(&self, detachedness: NodeDetachedness) { self.m().detachedness = detachedness; }

    #[inline]
    pub unsafe fn detachedness(&self) -> NodeDetachedness { self.detachedness }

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
    type_info: ptr::null(),
    slots: WrappedContextVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<WrappedContext>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_human_readable_name: |p0| unsafe { (*p0).get_human_readable_name().raw() as *const i8 },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

rt::forward!(WrappedContext as Trace: trace(&self, v: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestWrappedContextTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestWrappedContextTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestWrappedContextTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            testing_scope = JsTestingScope::construct(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))
        );
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .get_heap_profiler()
            .set_get_detachedness_callback(Some(WrappedContext::get_detachedness_plain), Ptr::null());
        rt::object!(BasicPersistent<WrappedContext, StrongPersistentPolicy>, mut wrapped = WrappedContext::make(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)));
        let mut snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1139
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [string; 6]);
                    let a = t.p().cast::<string>();
                    *a.m() = string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>));
                    *a.add(1).m() = string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>));
                    *a.add(2).m() = string::with_value(wrapped.get_human_readable_name(), rt::zeroed!(allocator<i8>));
                    *a.add(3).m() = string::with_value(c"system / NativeContext".p(), rt::zeroed!(allocator<i8>));
                    *a.add(4).m() = string::with_value(c"system / EmbedderDataArray".p(), rt::zeroed!(allocator<i8>));
                    *a.add(5).m() = string::with_value(wrapped.get_human_readable_name(), rt::zeroed!(allocator<i8>));
                    rt::temp!(t_2, vector<string, allocator<string>>);
                    *t_2.p().m() =
                        vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()));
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc");
                rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, wrapped->GetHumanReadableName(), \"system / NativeContext\", \"system / EmbedderDataArray\", wrapped->GetHumanReadableName()}, true)".p(), c"false".p(), c"true".p()));
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        1145,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        wrapped.set_detachedness(NodeDetachedness::Detached);
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .get_heap_profiler()
            .delete_all_heap_snapshots();
        snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1150
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, [string; 6]);
                    let a = t.p().cast::<string>();
                    *a.m() = string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>));
                    *a.add(1).m() = string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>));
                    *a.add(2).m() = string::with_value(wrapped.get_human_readable_name(), rt::zeroed!(allocator<i8>));
                    *a.add(3).m() = string::with_value(c"system / NativeContext".p(), rt::zeroed!(allocator<i8>));
                    *a.add(4).m() = string::with_value(c"system / EmbedderDataArray".p(), rt::zeroed!(allocator<i8>));
                    *a.add(5).m() = string::with_value(wrapped.get_human_readable_name(), rt::zeroed!(allocator<i8>));
                    rt::temp!(t_2, vector<string, allocator<string>>);
                    *t_2.p().m() =
                        vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()));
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc");
                rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, wrapped->GetHumanReadableName(), \"system / NativeContext\", \"system / EmbedderDataArray\", wrapped->GetHumanReadableName()}, true)".p(), c"false".p(), c"true".p()));
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        1156,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        for_each_entry_with_name(snapshot, wrapped.get_human_readable_name(), |entry: Ptr<HeapEntry>| {
            expect_eq_2!(
                EXPECTED_DETACHED_VALUE_FOR_DETACHED_STATIC.p(),
                Ptr::to(&mut entry.detachedness()),
                u8,
                u8,
                c"kExpectedDetachedValueForDetached",
                c"entry.detachedness()",
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
                1159
            );
        });
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_WRAPPED_CONTEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_wrapped_context_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_WRAPPED_CONTEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"WrappedContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1133)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1133), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1133), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestWrappedContextTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestWrappedContextTest>::new_unified_heap_snapshot_test_wrapped_context_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestWrappedContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_WRAPPED_CONTEXT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestWrappedContextTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithDynamicName {
    pub base: NameProvider,
    pub value: i32,
}

rt::derives!(GCedWithDynamicName, base: NameProvider);

impl GCedWithDynamicName {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NameProvider::new(), value: 0 };
        this.vptr = Ptr::new(rt::table!(G_CED_WITH_DYNAMIC_NAME_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<GCedWithDynamicNameVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { NameProvider::destroy(self); }
}

rt::forward!(GCedWithDynamicName as New: new() -> Self = Self::new);

impl GCedWithDynamicName {
    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {}

    #[inline]
    pub unsafe fn set_value(&self, value: i32) { self.m().value = value; }

    #[inline]
    pub unsafe fn get_human_readable_name(&self) -> Ptr<i8> {
        let heap_profiler = Isolate::get_current().get_heap_profiler();
        if heap_profiler.is_taking_snapshot() {
            let mut name = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string(t.p().raw(), self.value);
                add_str(name.p(), c"dynamic name ".p(), t.live());
            }
            let _name = rt::guard(name.p());
            return heap_profiler.copy_name_for_heap_snapshot(name.c_str());
        }
        c"static name".p()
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
        type_info: ptr::null(),
        slots: GCedWithDynamicNameVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                GarbageCollected::<GCedWithDynamicName>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_human_readable_name: |p0| unsafe { (*p0).get_human_readable_name().raw() as *const i8 },
            trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
        },
    },));

rt::forward!(GCedWithDynamicName as Trace: trace(&self, v: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestDynamicNameTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestDynamicNameTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestDynamicNameTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            object_zero =
                BasicPersistent::<GCedWithDynamicName, StrongPersistentPolicy>::construct_g_ced_with_dynamic_name(
                    make_garbage_collected::<GCedWithDynamicName>(self.allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_266_VALUE.p() })
                )
        );
        rt::object!(
            object_one =
                BasicPersistent::<GCedWithDynamicName, StrongPersistentPolicy>::construct_g_ced_with_dynamic_name(
                    make_garbage_collected::<GCedWithDynamicName>(self.allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_14_VALUE.p() })
                )
        );
        object_one.set_value(1);
        rt::scoped!(
            string,
            static_name = string::with_value(
                HeapObjectHeader::from_object_mut(object_one.get().cast()).get_name().value,
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_string(c"static_name".p(), c"std::string(\"static name\")".p(), static_name.p(), Ptr::to(&mut rt::scoped(string::with_value(c"static name".p(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(),
                        1198,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1200
        );
        expect_true!(
            contains_retaining_path(
                snapshot,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)),
                            string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"dynamic name 0".p(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                false
            ),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, \"dynamic name 0\"})",
            1203
        );
        expect_true!(
            contains_retaining_path(
                snapshot,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)),
                            string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"dynamic name 1".p(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                false
            ),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, \"dynamic name 1\"})",
            1206
        );
        expect_false_2!(
            contains_retaining_path(
                snapshot,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)),
                            string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"static name".p(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                false
            ),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, \"static name\"})",
            1208
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_DYNAMIC_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_dynamic_name_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_DYNAMIC_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"DynamicName".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1188)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1188), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1188), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestDynamicNameTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestDynamicNameTest>::new_unified_heap_snapshot_test_dynamic_name_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestDynamicNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_DYNAMIC_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestDynamicNameTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    pub unsafe fn new() -> Self { Self { wrapper: TracedReference::new() } }
}

rt::forward!(ExternalDataWithJSRef as New: new() -> Self = Self::new);

impl ExternalDataWithJSRef {
    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {
        v.trace_object::<_, TraceTraitTracedReference<TracedReference<Object>>>(self.wrapper.p());
    }

    #[inline]
    pub unsafe fn set_wrapper(&self, isolate: Ptr<Isolate>, wrapper: Local<Object>) {
        self.wrapper.reset(isolate, wrapper.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCppHeapExternalJSRef {
    pub v8_cpp_heap_external: TracedReference<CppHeapExternal>,
}

impl GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { v8_cpp_heap_external: TracedReference::new() } }
}

rt::forward!(GCedWithCppHeapExternalJSRef as New: new() -> Self = Self::new);

pub static G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF_EXPECTED_NAME: rt::Const<[i8; 66]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::GCedWithCppHeapExternalJSRef"));

impl GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {
        v.trace_object::<_, TraceTraitTracedReference<TracedReference<CppHeapExternal>>>(self.v8_cpp_heap_external.p());
    }

    #[inline]
    pub unsafe fn set_cpp_heap_external(&self, isolate: Ptr<Isolate>, object: Local<CppHeapExternal>) {
        self.v8_cpp_heap_external.reset(isolate, object.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestCppHeapExternalTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestCppHeapExternalTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestCppHeapExternalTest {
    pub unsafe fn test_body(&self) {
        let cpp_object = make_garbage_collected::<ExternalData>(self.allocation_handle());
        rt::scoped!(
            Global<CppHeapExternal>,
            cpp_heap_external = Global::with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                CppHeapExternal::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self
                    ),
                    cpp_object,
                    TAG_FOR_TESTING
                )
            )
        );
        let snapshot = self.take_heap_snapshot(EmbedderStackState::NoHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1262
        );
        expect_true_2!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(c"(Global handles)".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"system / CppHeapExternal".p(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_external_data(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, \"(Global handles)\", \"system / CppHeapExternal\", GetExpectedName<ExternalData>()})", 1266);
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_cpp_heap_external_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"CppHeapExternal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1253)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1253), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1253), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestCppHeapExternalTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestCppHeapExternalTest>::new_unified_heap_snapshot_test_cpp_heap_external_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestCppHeapExternalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestCppHeapExternalTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestJSApiWrapperObjectTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestJSApiWrapperObjectTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestJSApiWrapperObjectTest {
    pub unsafe fn test_body(&self) {
        let cpp_object = make_garbage_collected::<ExternalData>(self.allocation_handle());
        rt::scoped!(
            Global<Object>,
            wrapper = Global::with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                WrapperHelper::create_wrapper(
                    TestWithHeapInternalsAndContext::v8_context_test_with_heap_internals(self),
                    cpp_object.cast(),
                    c"MyJSApiWrapper".p()
                )
            )
        );
        let snapshot = self.take_heap_snapshot(EmbedderStackState::NoHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1278
        );
        expect_true!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(c"(Global handles)".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"MyJSApiWrapper".p(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_external_data(), rt::zeroed!(allocator<i8>))]).0))).0), true), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath(*snapshot, {kExpectedGCRootsName, \"(Global handles)\", \"MyJSApiWrapper\", GetExpectedName<ExternalData>()}, true)", 1283);
        let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
        let id =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
                .get_heap_profiler()
                .get_object_id(Local::from_local_object(wrapper.get(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(self))));
        let wrapper_entry = heap_snapshot.get_entry_by_id(id);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            wrapper_entry.p(),
            HeapEntry,
            c"wrapper_entry",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1290
        );
        expect_streq!(
            c"MyJSApiWrapper".p(),
            wrapper_entry.name(),
            c"\"MyJSApiWrapper\"",
            c"wrapper_entry->name()",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1291
        );
        let edge = get_named_edge(wrapper_entry, c"cppgc_object".p());
        assert_true_4!(edge, c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"edge", 1294);
        expect_streq_2!(
            edge.to().name(),
            get_expected_name_external_data(),
            c"edge->to()->name()",
            c"GetExpectedName<ExternalData>()",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1295
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_JS_API_WRAPPER_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_js_api_wrapper_object_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_JS_API_WRAPPER_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSApiWrapperObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1269)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1269), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1269), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestJSApiWrapperObjectTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestJSApiWrapperObjectTest>::new_unified_heap_snapshot_test_js_api_wrapper_object_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestJSApiWrapperObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_JS_API_WRAPPER_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestJSApiWrapperObjectTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            cpp_object =
                BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::construct_external_data_with_js_ref(
                    make_garbage_collected::<ExternalDataWithJSRef>(self.allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_283_VALUE.p() })
                )
        );
        rt::scoped!(
            Global<Object>,
            wrapper = Global::with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                WrapperHelper::create_wrapper(
                    TestWithHeapInternalsAndContext::v8_context_test_with_heap_internals(self),
                    cpp_object.get().cast(),
                    c"MergedJSApiWrapper".p()
                )
            )
        );
        cpp_object.set_wrapper(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            wrapper.get(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        wrapper.get(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)).set(TestWithHeapInternalsAndContext::v8_context_test_with_heap_internals(self), Local::from_local(Ptr::to(&mut String::new_from_utf8(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"link".p(), NewStringType::Normal, -1)).to_local_checked()), Local::from_local_object(Object::make(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)))).to_checked();
        let snapshot = self.take_heap_snapshot(EmbedderStackState::NoHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1313
        );
        let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
        let wrapper_id =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
                .get_heap_profiler()
                .get_object_id(Local::from_local_object(wrapper.get(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(self))));
        let wrapper_entry = heap_snapshot.get_entry_by_id(wrapper_id);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            wrapper_entry.p(),
            HeapEntry,
            c"wrapper_entry",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1320
        );
        expect_false!(
            has_named_edge(wrapper_entry, c"cppgc_object".p()),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"HasNamedEdge(*wrapper_entry, \"cppgc_object\")",
            1321
        );
        expect_true_2!(
            has_named_edge(wrapper_entry, c"link".p()),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"HasNamedEdge(*wrapper_entry, \"link\")",
            1322
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGE_NODE_DOES_NOT_HAVE_CPPGC_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_merge_node_does_not_have_cppgc_object_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_MERGE_NODE_DOES_NOT_HAVE_CPPGC_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeNodeDoesNotHaveCppgcObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1298)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1298), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1298), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest>::new_unified_heap_snapshot_test_merge_node_does_not_have_cppgc_object_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_MERGE_NODE_DOES_NOT_HAVE_CPPGC_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestMergeNodeDoesNotHaveCppgcObjectTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            cpp_object =
                BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::construct_external_data_with_js_ref(
                    make_garbage_collected::<ExternalDataWithJSRef>(self.allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_158_VALUE.p() })
                )
        );
        rt::scoped!(
            Global<Object>,
            merged_wrapper = Global::with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                WrapperHelper::create_wrapper(
                    TestWithHeapInternalsAndContext::v8_context_test_with_heap_internals(self),
                    cpp_object.get().cast(),
                    c"MergedJSApiWrapper".p()
                )
            )
        );
        rt::scoped!(
            Global<Object>,
            non_merged_wrapper = Global::with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                WrapperHelper::create_wrapper(
                    TestWithHeapInternalsAndContext::v8_context_test_with_heap_internals(self),
                    cpp_object.get().cast(),
                    c"NonMergedJSApiWrapper".p()
                )
            )
        );
        cpp_object.set_wrapper(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            merged_wrapper.get(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        let snapshot = self.take_heap_snapshot(EmbedderStackState::NoHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1338
        );
        let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
        let merged_wrapper_entry = get_entry_for_heap_object(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self), heap_snapshot, Utils::open_direct_handle_object(merged_wrapper.get(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)).deref()).deref().base);
        let non_merged_wrapper_entry = get_entry_for_heap_object(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self), heap_snapshot, Utils::open_direct_handle_object(non_merged_wrapper.get(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)).deref()).deref().base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            merged_wrapper_entry.p(),
            HeapEntry,
            c"merged_wrapper_entry",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1348
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            non_merged_wrapper_entry.p(),
            HeapEntry,
            c"non_merged_wrapper_entry",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1349
        );
        expect_false!(
            has_named_edge(merged_wrapper_entry, c"cppgc_object".p()),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"HasNamedEdge(*merged_wrapper_entry, \"cppgc_object\")",
            1351
        );
        // Multiple JS objects may point to the same cppgc object, e.g. with
        // non-main-world wrapper pairs. The main world will be a proper merged
        // wrapper pair but non-main world wrapper (those that lack the direct back
        // reference from cppgc) should point to the merged node.
        let edge = get_named_edge(non_merged_wrapper_entry, c"cppgc_object".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            edge.p(),
            HeapGraphEdge,
            c"edge",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1358
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapEntry>, Ptr<HeapEntry>, ()>(c"merged_wrapper_entry".p(), c"edge->to()".p(), merged_wrapper_entry.p(), Ptr::to(&mut edge.to())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(),
                    1359,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_NON_MERGED_WRAPPER_POINTS_TO_MERGED_NODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_non_merged_wrapper_points_to_merged_node_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_NON_MERGED_WRAPPER_POINTS_TO_MERGED_NODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonMergedWrapperPointsToMergedNode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1325)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1325), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1325), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest>::new_unified_heap_snapshot_test_non_merged_wrapper_points_to_merged_node_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_NON_MERGED_WRAPPER_POINTS_TO_MERGED_NODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestNonMergedWrapperPointsToMergedNodeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest {
    pub unsafe fn test_body(&self) {
        let mut cpp_object: Ptr<ExternalDataWithJSRef> = Ptr::null();
        rt::store_volatile(cpp_object.p(), make_garbage_collected::<ExternalDataWithJSRef>(self.allocation_handle()));
        rt::scoped!(
            Global<Object>,
            wrapper = Global::with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                WrapperHelper::create_wrapper(
                    TestWithHeapInternalsAndContext::v8_context_test_with_heap_internals(self),
                    rt::load_volatile::<Ptr<ExternalDataWithJSRef>>(cpp_object.p()).cast(),
                    c"MergedStackJSApiWrapper".p()
                )
            )
        );
        rt::load_volatile::<Ptr<ExternalDataWithJSRef>>(cpp_object.p()).set_wrapper(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            wrapper.get(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1372
        );
        let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
        let wrapper_entry = get_entry_for_heap_object(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self), heap_snapshot, Utils::open_direct_handle_object(wrapper.get(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)).deref()).deref().base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            wrapper_entry.p(),
            HeapEntry,
            c"wrapper_entry",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1379
        );
        expect_false!(
            has_named_edge(wrapper_entry, c"cppgc_object".p()),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"HasNamedEdge(*wrapper_entry, \"cppgc_object\")",
            1381
        );
        // Stack iteration already knows about wrappers, so reaching the cppgc object
        // from the stack must retain the merged wrapper entry.
        expect_true_2!(
            is_retained_by_cpp_stack_root(heap_snapshot, wrapper_entry),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsRetainedByCppStackRoot(heap_snapshot, *wrapper_entry)",
            1384
        );
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_NODE_RETAINED_BY_CPP_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_merged_node_retained_by_cpp_stack_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_NODE_RETAINED_BY_CPP_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergedNodeRetainedByCppStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1362)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1362), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1362), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest>::new_unified_heap_snapshot_test_merged_node_retained_by_cpp_stack_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_MERGED_NODE_RETAINED_BY_CPP_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestMergedNodeRetainedByCppStackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(root = BasicPersistent::<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>::construct_g_ced_with_cpp_heap_external_js_ref(make_garbage_collected::<GCedWithCppHeapExternalJSRef>(self.allocation_handle()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_51_VALUE.p() })));
        root.set_cpp_heap_external(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            CppHeapExternal::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                make_garbage_collected::<ExternalData>(self.allocation_handle()),
                TAG_FOR_TESTING,
            ),
        );
        let snapshot = self.take_heap_snapshot(EmbedderStackState::NoHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1399
        );
        expect_true_2!(contains_retaining_path(snapshot, Ptr::to(&mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(EXPECTED_GC_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(EXPECTED_CPP_ROOTS_NAME.p().cast(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_g_ced_with_cpp_heap_external_js_ref(), rt::zeroed!(allocator<i8>)), string::with_value(c"system / CppHeapExternal".p(), rt::zeroed!(allocator<i8>)), string::with_value(get_expected_name_external_data(), rt::zeroed!(allocator<i8>))]).0))).0), false), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc", c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithCppHeapExternalJSRef>(), \"system / CppHeapExternal\", GetExpectedName<ExternalData>()})", 1404);
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TRACED_REFERENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_cpp_heap_external_traced_reference_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TRACED_REFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"CppHeapExternalTracedReference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1387)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1387), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1387), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest>::new_unified_heap_snapshot_test_cpp_heap_external_traced_reference_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_CPP_HEAP_EXTERNAL_TRACED_REFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestCppHeapExternalTracedReferenceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithWeakMember {
    pub base: NameProvider,
    pub weak_member: BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>,
}

rt::derives!(GCedWithWeakMember, base: NameProvider);

impl GCedWithWeakMember {
    #[inline]
    pub unsafe fn destroy(&self) { NameProvider::destroy(self); }

    #[inline]
    pub unsafe fn new(allocation_handle: AllocationHandle) -> Self {
        let mut this = Self { base: NameProvider::new(), weak_member: BasicMember::new() };
        this.vptr = Ptr::new(rt::table!(G_CED_WITH_WEAK_MEMBER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) { v.trace_g_ced_5(self.weak_member.p()); }

    #[inline]
    pub unsafe fn get_human_readable_name(&self) -> Ptr<i8> { c"GCedWithWeakMember".p() }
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
        type_info: ptr::null(),
        slots: GCedWithWeakMemberVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                GarbageCollected::<GCedWithWeakMember>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_human_readable_name: |p0| unsafe { (*p0).get_human_readable_name().raw() as *const i8 },
        },
    },));

rt::forward!(GCedWithWeakMember as NewWithAllocationHandle<AllocationHandle>: new(allocation_handle: AllocationHandle) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTestWeakMemberTest {
    pub base: UnifiedHeapSnapshotTest,
}

rt::derives!(UnifiedHeapSnapshotTestWeakMemberTest, base: UnifiedHeapSnapshotTest);

impl UnifiedHeapSnapshotTestWeakMemberTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            holder = BasicPersistent::<GCedWithWeakMember, StrongPersistentPolicy>::construct_g_ced_with_weak_member(
                make_garbage_collected_ref::<GCedWithWeakMember, _>(self.allocation_handle(), self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_130_VALUE.p() })
            )
        );
        rt::object!(
            target = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_445_VALUE.p() })
            )
        );
        holder.weak_member.assign_ptr(target.get());
        let snapshot =
            self.take_heap_snapshot(EmbedderStackState::MayContainHeapPointers, HeapSnapshotMode::ExposeInternals);
        expect_true!(
            is_valid_snapshot(snapshot, 3),
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            c"IsValidSnapshot(snapshot)",
            1433
        );
        let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
        let holder_entry = get_entry_for(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            heap_snapshot,
            holder.get(),
        );
        let target_entry = get_entry_for(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            heap_snapshot,
            target.get(),
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            holder_entry.p(),
            HeapEntry,
            c"holder_entry",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1443
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            target_entry.p(),
            HeapEntry,
            c"target_entry",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1444
        );
        let edge = get_named_edge(holder_entry, c"1".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            edge.p(),
            HeapGraphEdge,
            c"edge",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1447
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::Weak),
            Ptr::to(&mut edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kWeak",
            c"edge->type()",
            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc",
            1448
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapEntry>, Ptr<HeapEntry>, ()>(c"target_entry".p(), c"edge->to()".p(), target_entry.p(), Ptr::to(&mut edge.to())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(),
                    1449,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static UNIFIED_HEAP_SNAPSHOT_TEST_WEAK_MEMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_snapshot_test_weak_member_test_test_info() {
    *UNIFIED_HEAP_SNAPSHOT_TEST_WEAK_MEMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakMember".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1423)).0), get_type_id_unified_heap_snapshot_test(), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1423), SuiteApiResolver::<UnifiedHeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".p(), 1423), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapSnapshotTestWeakMemberTest>(TestFactoryImpl::<UnifiedHeapSnapshotTestWeakMemberTest>::new_unified_heap_snapshot_test_weak_member_test())).0).release().cast())
    };
}

impl UnifiedHeapSnapshotTestWeakMemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_SNAPSHOT_TEST_WEAK_MEMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapSnapshotTestWeakMemberTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
