// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::{stderr, strcmp};
use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::pointer_policies::{StrongCrossThreadPersistentPolicy, StrongPersistentPolicy};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMember_6146, BasicMember_BaseWithoutName_a71d, BasicMember_CompactableGCed_056e,
    BasicMember_EphemeronKey_9bf4, BasicMember_EphemeronValue_a9bb, BasicMember_GCed_4522,
};
use crate::include::cppgc::name_provider::{NameProvider, NameProvider_kHiddenName, NameProvider_vtable};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::{EphemeronPair, Visitor};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_profiler::{
    EmbedderGraph_Node_Detachedness, HeapProfiler, HeapProfiler_HeapSnapshotMode, HeapProfiler_HeapSnapshotOptions,
    HeapSnapshot, embedder_graph_node_detachedness, heap_profiler_heap_snapshot_mode, heap_profiler_numerics_mode,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference};
use crate::include::v8_value::Value;
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__hash_table::__Cr_op_eq_T_T_6fbb5;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1398_f9e2ec84a4451398, __Cr_unique_ptr_3040_73040, __Cr_unique_ptr_3201_33201,
    __Cr_unique_ptr_402a_2402a, __Cr_unique_ptr_94cd_b94cd, __Cr_unique_ptr_a140_fa140, __Cr_unique_ptr_a67d_aa67d,
    __Cr_unique_ptr_f2be_4f2be, make_unique_T_712, unique_ptr_15cf, unique_ptr_1829, unique_ptr_1e9c, unique_ptr_2819,
    unique_ptr_3a41, unique_ptr_46ad, unique_ptr_511c, unique_ptr_53a7, unique_ptr_5b6c, unique_ptr_5dc7,
    unique_ptr_6221, unique_ptr_7945, unique_ptr_7fb3, unique_ptr_8212, unique_ptr_950c, unique_ptr_97a1,
    unique_ptr_a24a, unique_ptr_b017, unique_ptr_b15a, unique_ptr_d45b, unique_ptr_ec6f, unique_ptr_f115,
    unique_ptr_f850,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::swap::swap;
use crate::lib::__vector::vector::{
    vector_BigO, vector_HeapEntry_ptr, vector_Local_Value, vector_c9e5, vector_string,
    vector_unique_ptr_CustomSpaceBase,
};
use crate::lib::array::array_100a;
use crate::lib::deque::{
    __Cr_deque_04573, __Cr_op_eq_T_T_74c59, __deque_iterator_HeapEntry_feb1, __deque_iterator_HeapGraphEdge_df9b,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::sstream::stringstream;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_3740, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_const_HeapEntry_ptr;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap, gc_flag};
use crate::src::init::v8::V8;
use crate::src::objects::heap_object::HeapObject;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge};
use crate::src::sandbox::cppheap_pointer_tag::kTagForTesting;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_46b8, MakeGarbageCollected_963d, MakeGarbageCollected_BaseWithoutName,
    MakeGarbageCollected_EphemeronContainerBacking, MakeGarbageCollected_EphemeronKey,
    MakeGarbageCollected_EphemeronValue, MakeGarbageCollected_ExternalData, MakeGarbageCollected_ExternalDataWithJSRef,
    MakeGarbageCollected_GCedWithCppHeapExternalJSRef, MakeGarbageCollected_GCedWithDynamicName,
    MakeGarbageCollected_GCedWithJSRef, MakeGarbageCollected_GCedWithTracedReference,
    MakeGarbageCollected_WrappedContext_6b32, MakeGarbageCollected_edf4,
    cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_bd0ca,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_107b6, __Cr_source_location___impl_value_1fb97,
    __Cr_source_location___impl_value_391da, __Cr_source_location___impl_value_5410a,
    __Cr_source_location___impl_value_5c94a, __Cr_source_location___impl_value_7ae21,
    __Cr_source_location___impl_value_848b7, __Cr_source_location___impl_value_902e7,
    __Cr_source_location___impl_value_a2206, __Cr_source_location___impl_value_a5b32,
    __Cr_source_location___impl_value_ab51a, __Cr_source_location___impl_value_ae9ce,
    __Cr_source_location___impl_value_b4e77, __Cr_source_location___impl_value_b8f10,
    __Cr_source_location___impl_value_be909, __Cr_source_location___impl_value_bf7c9,
    __Cr_source_location___impl_value_ceba8, __Cr_source_location___impl_value_cf86a,
    __Cr_source_location___impl_value_d0a07, __Cr_source_location___impl_value_eb8eb,
    __Cr_source_location___impl_value_f9173,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_void_ptr_CompactableGCed_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_UnifiedHeapSnapshotTest, GetTypeId_df4b,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::{WithUnifiedHeap, WithUnifiedHeap_89ff, WrapperHelper};
use crate::test_::unittests::heap::heap_utils::{InvokeMajorGC_GCFlag, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::profiler::heap_snapshot_utils::{
    FindFirstEdgeTo, GetEntryByName, GetEntryFor_T, GetEntryFor_Tagged_HeapObject, GetNamedEdge, HasNamedEdge,
    IsRetainedByCppStackRoot,
};
use crate::test_::unittests::test_utils::{
    IsolateWrapper, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
    WithInternalIsolateMixin_b23e, WithIsolateMixin, WithIsolateMixin_WithCppHeap_TestWithPlatform,
    WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    CmpHelperSTREQ, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::libc__::src::src::string::to_string_i32;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace {
    pub base: CustomSpace<CompactableCustomSpace>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace_vtable {
    pub destroy: unsafe fn(*mut CompactableCustomSpace),
    pub delete: unsafe fn(*mut CompactableCustomSpace),
    pub GetCustomSpaceIndex: unsafe fn(*const CompactableCustomSpace) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CompactableCustomSpace) -> bool,
}

pub static CompactableCustomSpace_VTABLE: rt::Const<(rt::VTable<CompactableCustomSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompactableCustomSpace_vtable {
            destroy: CompactableCustomSpace::dtor,
            delete: |p0| unsafe {
                CompactableCustomSpace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::cppgc_GetCustomSpaceIndex_const_b0951(
                    p0 as *const CustomSpace<CompactableCustomSpace>,
                )
            },
            IsCompactable: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::cppgc_IsCompactable_const_e3d63(
                    p0 as *const CustomSpace<CompactableCustomSpace>,
                )
            },
        },
    },));

impl CompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::cppgc_new_9973e() };
        this.base.base.vptr = &raw const CompactableCustomSpace_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpace::<Self>::cppgc_dtor_87f4d(this as *mut CustomSpace<Self>); }

    pub const kSpaceIndex: usize = 0;

    pub const kSupportsCompaction: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableGCed {
    pub base: NameProvider,
    pub data: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableGCed_vtable {
    pub destroy: unsafe fn(*mut CompactableGCed),
    pub delete: unsafe fn(*mut CompactableGCed),
    pub GetHumanReadableName: unsafe fn(*const CompactableGCed) -> *const i8,
}

pub static CompactableGCed_VTABLE: rt::Const<(rt::VTable<CompactableGCed_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactableGCed_vtable {
        destroy: CompactableGCed::dtor,
        delete: |p0| unsafe {
            CompactableGCed::dtor(p0);
            GarbageCollected::<CompactableGCed>::op_delete(p0 as *mut rt::c_void);
        },
        GetHumanReadableName: CompactableGCed::GetHumanReadableName,
    },
},));

impl CompactableGCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NameProvider::new(), data: 0 };
        this.base.vptr = &raw const CompactableGCed_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameProvider::dtor(this as *mut NameProvider); }
}

pub static CompactableGCed_kExpectedName: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"CompactableGCed"));

impl CompactableGCed {
    #[inline]
    pub unsafe fn GetHumanReadableName(this: *const Self) -> *const i8 { c"CompactableGCed".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableHolder {
    pub object: BasicMember_CompactableGCed_056e,
}

impl CompactableHolder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        (*this).object =
            BasicMember_CompactableGCed_056e::internal_new_mutrtcvoid_b0961(std::ptr::null_mut::<rt::c_void>());
        BasicMember_CompactableGCed_056e::internal_op_assign_T_4d667(
            &raw mut (*this).object,
            cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_bd0ca(allocation_handle),
        );
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_CompactableGCed(visitor, &raw const (*this).object);
        Visitor::RegisterMovableReference::<CompactableGCed>(
            visitor,
            BasicMember_CompactableGCed_056e::GetSlotForTesting(&raw const (*this).object),
        );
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
    pub ephemeron_pairs_: array_100a,
}

impl EphemeronContainerBacking {
    pub const kEphemeronCount: usize = 3;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EphemeronPair::<EphemeronKey, EphemeronValue>::ctor(
            &raw mut (*this).ephemeron_pairs_.__elems_ as *mut EphemeronPair<EphemeronKey, EphemeronValue>,
            std::ptr::null_mut::<EphemeronKey>(),
            std::ptr::null_mut::<EphemeronValue>(),
        );
        EphemeronPair::<EphemeronKey, EphemeronValue>::ctor(
            (&raw mut (*this).ephemeron_pairs_.__elems_ as *mut EphemeronPair<EphemeronKey, EphemeronValue>).add(1),
            std::ptr::null_mut::<EphemeronKey>(),
            std::ptr::null_mut::<EphemeronValue>(),
        );
        EphemeronPair::<EphemeronKey, EphemeronValue>::ctor(
            (&raw mut (*this).ephemeron_pairs_.__elems_ as *mut EphemeronPair<EphemeronKey, EphemeronValue>).add(2),
            std::ptr::null_mut::<EphemeronKey>(),
            std::ptr::null_mut::<EphemeronValue>(),
        );
    }

    #[inline]
    pub unsafe fn SetEphemeronPair(this: *mut Self, index: usize, key: *mut EphemeronKey, value: *mut EphemeronValue) {
        let _cmp = CmpLTImpl_usize_usize(index, Self::kEphemeronCount);
        rt::check!(_cmp, V8_Fatal, c"index < kEphemeronCount");
        BasicMember_EphemeronKey_9bf4::internal_op_assign_T_b2b1d(
            &raw mut (*array_100a::op_index(&raw mut (*this).ephemeron_pairs_, index)).key,
            key,
        );
        BasicMember_EphemeronValue_a9bb::internal_op_assign_T_b2b1d(
            &raw mut (*array_100a::op_index(&raw mut (*this).ephemeron_pairs_, index)).value,
            value,
        );
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) { Self::TraceStrongifiedEphemerons(this, visitor); }

    #[inline]
    pub unsafe fn TraceStrong(visitor: *mut Visitor, self_: *const rt::c_void) {
        Self::Trace(self_ as *const Self, visitor);
    }

    #[inline]
    pub unsafe fn TraceWeak(visitor: *mut Visitor, self_: *const rt::c_void) {
        Self::TraceWeakEphemerons(self_ as *const Self, visitor);
    }

    #[inline]
    pub unsafe fn key(this: *const Self, index: usize) -> *mut EphemeronKey {
        BasicMember_EphemeronKey_9bf4::internal_Get_const_8bca7(
            &raw const (*array_100a::op_index_const(&raw const (*this).ephemeron_pairs_, index)).key,
        )
    }

    #[inline]
    pub unsafe fn value(this: *const Self, index: usize) -> *mut EphemeronValue {
        BasicMember_EphemeronValue_a9bb::internal_Get_const_8bca7(
            &raw const (*array_100a::op_index_const(&raw const (*this).ephemeron_pairs_, index)).value,
        )
    }

    #[inline]
    pub unsafe fn ClearCallback(broker: *const LivenessBroker, data: *const rt::c_void) {
        let backing = data as *mut Self;
        for ephemeron_pair in rt::each(
            array_100a::begin(&raw mut (*backing).ephemeron_pairs_).__i_,
            array_100a::end(&raw mut (*backing).ephemeron_pairs_).__i_,
        ) {
            EphemeronPair::<EphemeronKey, EphemeronValue>::cppgc_ClearKeyAndValueIfKeyIsDead_LivenessBroker_ref_54ff0(
                ephemeron_pair,
                broker,
            );
        }
    }

    #[inline]
    pub unsafe fn TraceStrongifiedEphemerons(this: *const Self, visitor: *mut Visitor) {
        for ephemeron_pair in rt::each(
            array_100a::begin_const(&raw const (*this).ephemeron_pairs_).__i_,
            array_100a::end_const(&raw const (*this).ephemeron_pairs_).__i_,
        ) {
            Visitor::TraceStrongly_EphemeronKey(visitor, &raw const (*ephemeron_pair).key);
            Visitor::TraceEphemeron_EphemeronKey_EphemeronValue(
                visitor,
                &raw const (*ephemeron_pair).key,
                &raw const (*ephemeron_pair).value,
            );
        }
    }

    #[inline]
    pub unsafe fn TraceWeakEphemerons(this: *const Self, visitor: *mut Visitor) {
        for ephemeron_pair in rt::each(
            array_100a::begin_const(&raw const (*this).ephemeron_pairs_).__i_,
            array_100a::end_const(&raw const (*this).ephemeron_pairs_).__i_,
        ) {
            Visitor::Trace_EphemeronKey_EphemeronValue(visitor, ephemeron_pair);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronContainer {
    pub backing_: BasicMember_6146,
}

impl EphemeronContainer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, backing: *mut EphemeronContainerBacking) {
        BasicMember_6146::internal_ctor_T_5f805(&raw mut (*this).backing_, backing);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::TraceWeakContainer_EphemeronContainerBacking(
            visitor,
            BasicMember_6146::internal_Get_const_8bca7(&raw const (*this).backing_),
            Some(EphemeronContainerBacking::ClearCallback),
            BasicMember_6146::internal_Get_const_8bca7(&raw const (*this).backing_) as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn backing(this: *const Self) -> *mut EphemeronContainerBacking {
        BasicMember_6146::internal_Get_const_8bca7(&raw const (*this).backing_)
    }

    #[inline]
    pub unsafe fn key(this: *const Self, index: usize) -> *mut EphemeronKey {
        EphemeronContainerBacking::key(
            BasicMember_6146::internal_op_arrow_const_48e79(&raw const (*this).backing_),
            index,
        )
    }

    #[inline]
    pub unsafe fn value(this: *const Self, index: usize) -> *mut EphemeronValue {
        EphemeronContainerBacking::value(
            BasicMember_6146::internal_op_arrow_const_48e79(&raw const (*this).backing_),
            index,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait_EphemeronContainerBacking {
    pub _empty: u8,
}

impl TraceTrait_EphemeronContainerBacking {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(EphemeronContainerBacking::TraceStrong) }
    }

    #[inline]
    pub unsafe fn GetWeakTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(EphemeronContainerBacking::TraceWeak) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest),
    pub Setup: unsafe fn(*mut UnifiedHeapSnapshotTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_VTABLE: rt::Const<(rt::VTable<UnifiedHeapSnapshotTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapSnapshotTest_vtable {
            destroy: UnifiedHeapSnapshotTest::dtor,
            delete: |p0| unsafe {
                UnifiedHeapSnapshotTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UnifiedHeapSnapshotTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) = &raw const UnifiedHeapSnapshotTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }

    #[inline]
    pub unsafe fn TakeHeapSnapshot(
        this: *mut Self,
        stack_state: EmbedderStackState,
        snapshot_mode: HeapProfiler_HeapSnapshotMode,
    ) -> *const HeapSnapshot {
        let heap_profiler = Isolate::GetHeapProfiler(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        let mut options = HeapProfiler_HeapSnapshotOptions::new();
        options.snapshot_mode = snapshot_mode;
        options.numerics_mode = heap_profiler_numerics_mode::kHideNumericValues;
        options.stack_state = stack_state;
        HeapProfiler::TakeHeapSnapshot(heap_profiler, &raw const options)
    }

    pub unsafe fn TestMergedWrapperNode(this: *mut Self, snapshot_mode: HeapProfiler_HeapSnapshotMode) {
        // Test ensures that the snapshot sets a wrapper node for C++->JS references
        // that have a valid back reference and that object nodes are merged. In
        // practice, the C++ node is merged into the existing JS node.
        rt::local!(testing_scope, JsTestingScope);
        JsTestingScope::ctor(
            testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(testing_scope);
        rt::local!(gc_w_js_ref, BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>);
        SetupWrapperWrappablePair(
            gc_w_js_ref,
            testing_scope,
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
            c"MergedObject".as_ptr(),
            embedder_graph_node_detachedness::kUnknown,
        );
        let _gc_w_js_ref = rt::guard(gc_w_js_ref);
        let next_object = WrapperHelper::CreateWrapper(
            JsTestingScope::context(testing_scope),
            std::ptr::null_mut::<rt::c_void>(),
            c"NextObject".as_ptr(),
        );
        let wrapper_object = BasicTracedReference::<Object>::Get(
            GCedWithJSRef::wrapper(BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::op_arrow(gc_w_js_ref))
                as *const BasicTracedReference<Object>,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        // Chain another object to `wrapper_object`. Since `wrapper_object` should be
        // merged into `GCedWithJSRef`, the additional object must show up as direct
        // child from `GCedWithJSRef`.
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const wrapper_object),
            JsTestingScope::context(testing_scope),
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                Isolate::GetCurrent(),
                c"link".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            Local::<Value>::new_T_373::<Object>(next_object),
        ));
        let snapshot = Self::TakeHeapSnapshot(this, embedder_stack_state::kMayContainHeapPointers, snapshot_mode);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        903,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let kExpectedName = GetExpectedName_GCedWithJSRef();
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 4]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_7.add(2), kExpectedName, rt::zeroed!(allocator<i8>));
                            <basic_string<i8>>::ctor_0(a_7.add(3), c"NextObject".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 4,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // GCedWithJSRef is merged into MergedObject, replacing its name.
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        909,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, kExpectedName, \"NextObject\"})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let js_size = HeapObject::Size(
            Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const wrapper_object), false)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const HeapObject,
        ) as usize;
        let cpp_size = GetCppSize::<GCedWithJSRef>(
            BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::internal_Get_const_4bcfd(gc_w_js_ref),
        );
        CheckSize(snapshot, kExpectedName, cpp_size.wrapping_add(js_size));
    }
}

pub unsafe fn IsValidSnapshot(snapshot: *const HeapSnapshot, depth: i32) -> bool {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let mut visited = unordered_set_const_HeapEntry_ptr::new();
    let _visited = rt::guard(&raw mut visited);
    let range_1 = crate::src::profiler::heap_snapshot_generator::HeapSnapshot::edges_const(heap_snapshot);
    let mut begin_1 = __Cr_deque_04573::<HeapGraphEdge>::begin_const::<21>(range_1);
    let end_1 = __Cr_deque_04573::<HeapGraphEdge>::end_const::<21>(range_1);
    while !__Cr_op_eq_T_T_74c59::<HeapGraphEdge>(begin_1, end_1) {
        let edge = begin_1.op_deref();
        unordered_set_const_HeapEntry_ptr::__Cr_insert_T_c8969(
            &raw mut visited,
            &mut (HeapGraphEdge::to(edge) as *const HeapEntry),
        );
        __deque_iterator_HeapGraphEdge_df9b::__Cr_op_inc_7c36d::<21>(&raw mut begin_1);
    }
    let mut unretained_entries_count: usize = 0;
    let range_2 = crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_2 = __Cr_deque_04573::<HeapEntry>::begin_const::<12>(range_2);
    let end_2 = __Cr_deque_04573::<HeapEntry>::end_const::<12>(range_2);
    while !__Cr_op_eq_T_T_74c59::<HeapEntry>(begin_2, end_2) {
        let entry = begin_2.op_deref();
        if __Cr_op_eq_T_T_6fbb5::<*const HeapEntry, *const HeapEntry>(
            unordered_set_const_HeapEntry_ptr::__Cr_find_T_dff57(&raw mut visited, &{ entry }),
            unordered_set_const_HeapEntry_ptr::__Cr_end_58833(&raw mut visited),
        ) && HeapEntry::id(entry) != 1
        {
            HeapEntry::Print(entry, c"entry with no retainer".as_ptr(), rt::EMPTY.as_ptr(), depth, 0);
            unretained_entries_count = unretained_entries_count.wrapping_add(1);
        }
        __deque_iterator_HeapEntry_feb1::__Cr_op_inc_7c36d::<12>(&raw mut begin_2);
    }
    unretained_entries_count == 0
}

/// Returns the IDs of all entries in the snapshot with the given name.
pub unsafe fn GetIds(ret: *mut vector_BigO, snapshot: *const HeapSnapshot, name: *mut basic_string<i8>) {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    *ret = vector_BigO::new();
    let _result = rt::guard(ret);
    let range_1 = crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = __Cr_deque_04573::<HeapEntry>::begin_const::<12>(range_1);
    let end_1 = __Cr_deque_04573::<HeapEntry>::end_const::<12>(range_1);
    while !__Cr_op_eq_T_T_74c59::<HeapEntry>(begin_1, end_1) {
        let entry = begin_1.op_deref();
        if op_eq_i8_char_traits_i8_allocator_i8(name, HeapEntry::name(entry)) {
            vector_BigO::__Cr_push_back_T_780bf(ret, HeapEntry::id(entry));
        }
        __deque_iterator_HeapEntry_feb1::__Cr_op_inc_7c36d::<12>(&raw mut begin_1);
    }
    core::mem::forget(_result);
}

pub unsafe fn ContainsRetainingPath(
    snapshot: *const HeapSnapshot,
    retaining_path: *mut vector_string,
    debug_retaining_path: bool,
) -> bool {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    rt::local!(haystack, vector_HeapEntry_ptr);
    vector_HeapEntry_ptr::__Cr_ctor_T_494ed(
        haystack,
        initializer_list::<*mut HeapEntry> {
            __begin_: &[crate::src::profiler::heap_snapshot_generator::HeapSnapshot::root(heap_snapshot)]
                as *const [*mut HeapEntry; 1] as *const *mut HeapEntry,
            __size_: 1,
        },
    );
    let _haystack = rt::guard(haystack);
    let mut i: usize = 0;
    while i < vector_string::size(retaining_path) {
        {
            let needle = vector_string::op_index_const(retaining_path, i);
            let mut new_haystack = vector_HeapEntry_ptr::new();
            let _new_haystack = rt::guard(&raw mut new_haystack);
            for parent in
                rt::values(vector_HeapEntry_ptr::begin(haystack).__i_, vector_HeapEntry_ptr::end(haystack).__i_)
            {
                let mut j: i32 = 0;
                while j < HeapEntry::children_count(parent) {
                    let child = HeapGraphEdge::to(HeapEntry::child(parent, j));
                    if 0 == strcmp(HeapEntry::name(child), <basic_string<i8>>::__Cr_c_str_const_e0295(needle)) {
                        vector_HeapEntry_ptr::__Cr_push_back_T_7444b(&raw mut new_haystack, child);
                    }
                    j += 1;
                }
            }
            if vector_HeapEntry_ptr::empty(&raw const new_haystack) {
                if debug_retaining_path {
                    rt::fprintf(
                        *stderr.p(),
                        c"#\n# Could not find object with name '%s'\n#\n# Path:\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(needle)),
                    );
                    let mut j: usize = 0;
                    while j < vector_string::size(retaining_path) {
                        rt::fprintf(
                            *stderr.p(),
                            c"# - '%s'%s\n".as_ptr(),
                            rt::va!(
                                <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index_const(
                                    retaining_path,
                                    j
                                )),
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

pub unsafe fn CreateEphemeronContainer(
    keys: *mut vector_c9e5,
    allocation_handle: *mut AllocationHandle,
) -> *mut EphemeronContainer {
    let mut backing = MakeGarbageCollected_EphemeronContainerBacking(allocation_handle);
    vector_c9e5::__Cr_reserve_usize_8f9d8(keys, EphemeronContainerBacking::kEphemeronCount);
    for i in 0..EphemeronContainerBacking::kEphemeronCount {
        let mut key = MakeGarbageCollected_EphemeronKey(allocation_handle);
        let value = MakeGarbageCollected_EphemeronValue(allocation_handle);
        vector_c9e5::emplace_back_EphemeronKey_ptr_ref(keys, &raw mut key);
        EphemeronContainerBacking::SetEphemeronPair(backing, i, key, value);
    }
    MakeGarbageCollected_963d(allocation_handle, &raw mut backing)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithoutName_vtable {
    pub Trace: unsafe fn(*const BaseWithoutName, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithoutName {
    pub vptr: *const rt::Table,
    pub next: BasicMember_BaseWithoutName_a71d,
    pub next2: BasicMember_BaseWithoutName_a71d,
}

pub static BaseWithoutName_VTABLE: rt::Const<(rt::VTable<BaseWithoutName_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaseWithoutName_vtable { Trace: BaseWithoutName::Trace },
},));

impl BaseWithoutName {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const BaseWithoutName_VTABLE.0.0.slots as *const rt::Table,
            next: BasicMember_BaseWithoutName_a71d::internal_new_0c6a5(),
            next2: BasicMember_BaseWithoutName_a71d::internal_new_0c6a5(),
        }
    }
}

pub static BaseWithoutName_kExpectedName: rt::Const<[i8; 53]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::BaseWithoutName"));

impl BaseWithoutName {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_BaseWithoutName(v, &raw const (*this).next);
        Visitor::Trace_BaseWithoutName(v, &raw const (*this).next2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_vtable {
    pub Trace: unsafe fn(*const GCed, *mut Visitor),
    pub GetHumanReadableName: unsafe fn(*const GCed) -> *const i8,
    pub destroy: unsafe fn(*mut GCed),
    pub delete: unsafe fn(*mut GCed),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub base_BaseWithoutName: BaseWithoutName,
    pub base_NameProvider: NameProvider,
}

pub static GCed_VTABLE: rt::Const<(rt::VTable<GCed_vtable>, rt::VTable<NameProvider_vtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCed_vtable {
            Trace: GCed::Trace,
            GetHumanReadableName: GCed::GetHumanReadableName,
            destroy: GCed::dtor,
            delete: |p0| unsafe {
                GCed::dtor(p0);
                GarbageCollected::<BaseWithoutName>::op_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCed, base_NameProvider) as isize),
        type_info: std::ptr::null(),
        slots: NameProvider_vtable {
            destroy: |p0| unsafe { GCed::dtor((p0 as *mut u8).sub(offset_of!(GCed, base_NameProvider)) as *mut GCed) },
            delete: |p0| unsafe {
                GCed::dtor((p0 as *mut u8).sub(offset_of!(GCed, base_NameProvider)) as *mut GCed);
                GarbageCollected::<BaseWithoutName>::op_delete(
                    (p0 as *mut u8).sub(offset_of!(GCed, base_NameProvider)) as *mut rt::c_void,
                );
            },
            GetHumanReadableName: |p0| unsafe {
                GCed::GetHumanReadableName((p0 as *const u8).sub(offset_of!(GCed, base_NameProvider)) as *const GCed)
            },
        },
    },
));

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_BaseWithoutName: BaseWithoutName::new(), base_NameProvider: NameProvider::new() };
        this.base_BaseWithoutName.vptr = &raw const GCed_VTABLE.0.0.slots as *const rt::Table;
        this.base_NameProvider.vptr = &raw const GCed_VTABLE.0.1.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameProvider::dtor(&raw mut (*this).base_NameProvider); }
}

pub static GCed_kExpectedName: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"GCed"));

impl GCed {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        BaseWithoutName::Trace(this as *const BaseWithoutName, v);
    }

    #[inline]
    pub unsafe fn GetHumanReadableName(this: *const Self) -> *const i8 { c"GCed".as_ptr() }
}

pub static kExpectedGCRootsName: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"(GC roots)"));

pub static kExpectedCppRootsName: rt::Const<[i8; 21]> = rt::Const::new(rt::chars(b"C++ Persistent roots"));

pub static kExpectedCppCrossThreadRootsName: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"C++ CrossThreadPersistent roots"));

pub static kExpectedCppStackRootsName: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"C++ native stack roots"));

pub static kExpectedCppStackTracedHandlesName: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"C++ native stack traced handles"));

#[inline]
pub unsafe fn GetExpectedName_BaseWithoutName() -> *const i8 {
    if NameProvider::SupportsCppClassNamesAsObjectNames() {
        BaseWithoutName_kExpectedName.p() as *const i8
    } else {
        NameProvider_kHiddenName.p() as *const i8
    }
}

#[inline]
pub unsafe fn GetExpectedName_ExternalData() -> *const i8 {
    if NameProvider::SupportsCppClassNamesAsObjectNames() {
        ExternalData_kExpectedName.p() as *const i8
    } else {
        NameProvider_kHiddenName.p() as *const i8
    }
}

#[inline]
pub unsafe fn GetExpectedName_GCed() -> *const i8 { GCed_kExpectedName.p() as *const i8 }

#[inline]
pub unsafe fn GetExpectedName_GCedWithCppHeapExternalJSRef() -> *const i8 {
    if NameProvider::SupportsCppClassNamesAsObjectNames() {
        GCedWithCppHeapExternalJSRef_kExpectedName.p() as *const i8
    } else {
        NameProvider_kHiddenName.p() as *const i8
    }
}

#[inline]
pub unsafe fn GetExpectedName_GCedWithJSRef() -> *const i8 {
    if NameProvider::SupportsCppClassNamesAsObjectNames() {
        GCedWithJSRef_kExpectedName.p() as *const i8
    } else {
        NameProvider_kHiddenName.p() as *const i8
    }
}

#[inline]
pub unsafe fn GetExpectedName_CompactableGCed() -> *const i8 { CompactableGCed_kExpectedName.p() as *const i8 }

pub unsafe fn GetExtraNativeBytes(snapshot: *const HeapSnapshot) -> usize {
    crate::src::profiler::heap_snapshot_generator::HeapSnapshot::extra_native_bytes(
        snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot,
    )
}

pub unsafe fn local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_e2ea0(
    snapshot: *const HeapSnapshot,
    name: *const i8,
    callback: UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_TestBody_Lambda,
) {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let range_1 = crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = __Cr_deque_04573::<HeapEntry>::begin_const::<12>(range_1);
    let end_1 = __Cr_deque_04573::<HeapEntry>::end_const::<12>(range_1);
    while !__Cr_op_eq_T_T_74c59::<HeapEntry>(begin_1, end_1) {
        let entry = begin_1.op_deref();
        if strcmp(HeapEntry::name(entry), name) == 0 {
            UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_TestBody_Lambda::call(
                &raw const callback,
                entry,
            );
        }
        __deque_iterator_HeapEntry_feb1::__Cr_op_inc_7c36d::<12>(&raw mut begin_1);
    }
}

pub unsafe fn local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_2f0c0(
    snapshot: *const HeapSnapshot,
    name: *const i8,
    callback: UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_TestBody_Lambda,
) {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let range_1 = crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = __Cr_deque_04573::<HeapEntry>::begin_const::<12>(range_1);
    let end_1 = __Cr_deque_04573::<HeapEntry>::end_const::<12>(range_1);
    while !__Cr_op_eq_T_T_74c59::<HeapEntry>(begin_1, end_1) {
        let entry = begin_1.op_deref();
        if strcmp(HeapEntry::name(entry), name) == 0 {
            UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_TestBody_Lambda::call(
                &raw const callback,
                entry,
            );
        }
        __deque_iterator_HeapEntry_feb1::__Cr_op_inc_7c36d::<12>(&raw mut begin_1);
    }
}

pub unsafe fn local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_0d170(
    snapshot: *const HeapSnapshot,
    name: *const i8,
    callback: UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_TestBody_Lambda,
) {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let range_1 = crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = __Cr_deque_04573::<HeapEntry>::begin_const::<12>(range_1);
    let end_1 = __Cr_deque_04573::<HeapEntry>::end_const::<12>(range_1);
    while !__Cr_op_eq_T_T_74c59::<HeapEntry>(begin_1, end_1) {
        let entry = begin_1.op_deref();
        if strcmp(HeapEntry::name(entry), name) == 0 {
            UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_TestBody_Lambda::call(
                &raw const callback,
                entry,
            );
        }
        __deque_iterator_HeapEntry_feb1::__Cr_op_inc_7c36d::<12>(&raw mut begin_1);
    }
}

pub unsafe fn local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_0da99(
    snapshot: *const HeapSnapshot,
    name: *const i8,
    callback: UnifiedHeapSnapshotTest_WrappedContext_Test_TestBody_Lambda,
) {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let range_1 = crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = __Cr_deque_04573::<HeapEntry>::begin_const::<12>(range_1);
    let end_1 = __Cr_deque_04573::<HeapEntry>::end_const::<12>(range_1);
    while !__Cr_op_eq_T_T_74c59::<HeapEntry>(begin_1, end_1) {
        let entry = begin_1.op_deref();
        if strcmp(HeapEntry::name(entry), name) == 0 {
            UnifiedHeapSnapshotTest_WrappedContext_Test_TestBody_Lambda::call(&raw const callback, entry);
        }
        __deque_iterator_HeapEntry_feb1::__Cr_op_inc_7c36d::<12>(&raw mut begin_1);
    }
}

pub unsafe fn local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_1bb3c(
    snapshot: *const HeapSnapshot,
    name: *const i8,
    callback: CheckSize_Lambda,
) {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let range_1 = crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = __Cr_deque_04573::<HeapEntry>::begin_const::<12>(range_1);
    let end_1 = __Cr_deque_04573::<HeapEntry>::end_const::<12>(range_1);
    while !__Cr_op_eq_T_T_74c59::<HeapEntry>(begin_1, end_1) {
        let entry = begin_1.op_deref();
        if strcmp(HeapEntry::name(entry), name) == 0 {
            CheckSize_Lambda::call(&raw const callback, entry);
        }
        __deque_iterator_HeapEntry_feb1::__Cr_op_inc_7c36d::<12>(&raw mut begin_1);
    }
}

pub unsafe fn CheckSize(snapshot: *const HeapSnapshot, name: *const i8, size: usize) {
    local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_1bb3c(
        snapshot,
        name,
        CheckSize_Lambda { size },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckSize_Lambda {
    pub size: usize,
}

impl CheckSize_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"size".as_ptr(),
                c"entry.self_size()".as_ptr(),
                &raw const (*this).size,
                &HeapEntry::self_size(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        354,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub unsafe fn GetCppSize<T: Copy>(object: *mut T) -> usize {
    HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_EmptySnapshot_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_EmptySnapshot_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_EmptySnapshot_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_EmptySnapshot_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_EmptySnapshot_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_EmptySnapshot_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_EmptySnapshot_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapSnapshotTest_EmptySnapshot_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_EmptySnapshot_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_EmptySnapshot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_EmptySnapshot_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_EmptySnapshot_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_EmptySnapshot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_EmptySnapshot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_EmptySnapshot_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        367,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_EmptySnapshot_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_EmptySnapshot_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_EmptySnapshot_Test_test_info_() {
    *UnifiedHeapSnapshotTest_EmptySnapshot_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_511c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptySnapshot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                365,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                365,
            ),
            unique_ptr_511c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_EmptySnapshot_Test>>(
                    TestFactoryImpl::<UnifiedHeapSnapshotTest_EmptySnapshot_Test>::internal_new_66297(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_EmptySnapshot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainedByCppRoot_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainedByCppRoot_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppRoot_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppRoot_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppRoot_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppRoot_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppRoot_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppRoot_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_RetainedByCppRoot_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_RetainedByCppRoot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_RetainedByCppRoot_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_RetainedByCppRoot_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_RetainedByCppRoot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_RetainedByCppRoot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_RetainedByCppRoot_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(gced, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_1c99a(
            gced,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(WithUnifiedHeap::<
                WithContextMixin<TestWithHeapInternals>,
            >::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ceba8.p() }),
        );
        let _gced = rt::guard(gced);
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        374,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_7.add(2), GetExpectedName_GCed(), rt::zeroed!(allocator<i8>));
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_RetainedByCppRoot_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_RetainedByCppRoot_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_RetainedByCppRoot_Test_test_info_() {
    *UnifiedHeapSnapshotTest_RetainedByCppRoot_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d45b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainedByCppRoot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                370,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                370,
            ),
            unique_ptr_d45b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_RetainedByCppRoot_Test>>(
                    TestFactoryImpl::<UnifiedHeapSnapshotTest_RetainedByCppRoot_Test>::internal_new_a9c5f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_RetainedByCppRoot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_ConsistentId_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_ConsistentId_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_ConsistentId_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_ConsistentId_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_ConsistentId_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_ConsistentId_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_ConsistentId_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapSnapshotTest_ConsistentId_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_ConsistentId_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_ConsistentId_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_ConsistentId_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_ConsistentId_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_ConsistentId_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_ConsistentId_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_ConsistentId_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(gced, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_1c99a(
            gced,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(WithUnifiedHeap::<
                WithContextMixin<TestWithHeapInternals>,
            >::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a5b32.p() }),
        );
        let _gced = rt::guard(gced);
        let snapshot1 = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot1, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        384,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let snapshot2 = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot2, 3)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        386,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        rt::local!(ids1, vector_BigO);
        {
            rt::temp!(t_9, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_9.p(), GetExpectedName_GCed(), rt::zeroed!(allocator<i8>));
            GetIds(ids1, snapshot1, t_9.live());
        }
        let _ids1 = rt::guard(ids1);
        rt::local!(ids2, vector_BigO);
        {
            rt::temp!(t_10, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_10.p(), GetExpectedName_GCed(), rt::zeroed!(allocator<i8>));
            GetIds(ids2, snapshot2, t_10.live());
        }
        let _ids2 = rt::guard(ids2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"ids1.size()".as_ptr(),
                c"size_t{1}".as_ptr(),
                &vector_BigO::size(ids1),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        391,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"ids2.size()".as_ptr(),
                c"size_t{1}".as_ptr(),
                &vector_BigO::size(ids2),
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        392,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"ids1[0]".as_ptr(),
                c"ids2[0]".as_ptr(),
                vector_BigO::op_index(ids1, 0),
                vector_BigO::op_index(ids2, 0),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        393,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_ConsistentId_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_ConsistentId_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_ConsistentId_Test_test_info_() {
    *UnifiedHeapSnapshotTest_ConsistentId_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5dc7);
            <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ConsistentId".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_UnifiedHeapSnapshotTest(),
                SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                    380,
                ),
                SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                    380,
                ),
                unique_ptr_5dc7::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_ConsistentId_Test>>(
                        TestFactoryImpl::<UnifiedHeapSnapshotTest_ConsistentId_Test>::internal_new_41081(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl UnifiedHeapSnapshotTest_ConsistentId_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithCustomSpace_TestWithPlatform {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithCustomSpace_TestWithPlatform_vtable {
    pub destroy: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform),
    pub delete: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform),
    pub SetUp: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform),
    pub TearDown: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform),
    pub TestBody: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform),
    pub Setup: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithCppHeapWithCustomSpace_TestWithPlatform_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapWithCustomSpace_TestWithPlatform_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapWithCustomSpace_TestWithPlatform_vtable {
        destroy: WithCppHeapWithCustomSpace_TestWithPlatform::dtor,
        delete: |p0| unsafe {
            WithCppHeapWithCustomSpace_TestWithPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithCppHeapWithCustomSpace_TestWithPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn GetCustomSpaces(ret: *mut vector_unique_ptr_CustomSpaceBase) {
        *ret = vector_unique_ptr_CustomSpaceBase::new();
        let _custom_spaces = rt::guard(ret);
        vector_unique_ptr_CustomSpaceBase::emplace_back_8ba5(
            ret,
            &mut rt::scoped(make_unique_T_712::<CompactableCustomSpace>(CompactableCustomSpace::new())).0,
        );
        core::mem::forget(_custom_spaces);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const WithCppHeapWithCustomSpace_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, vector_unique_ptr_CustomSpaceBase);
            rt::temp!(t_2, CppHeapCreateParams);
            IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::Create(V8::GetCurrentPlatform(), {
                Self::GetCustomSpaces(t_1.p());
                *t_2.p() = CppHeapCreateParams::new(t_1.live());
                t_2.live()
            }));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceSnapshotTest {
    pub base: WithUnifiedHeap_89ff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceSnapshotTest_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest),
    pub delete: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest),
    pub SetUp: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest),
    pub TearDown: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest),
    pub TestBody: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest),
    pub Setup: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapWithCustomSpaceSnapshotTest_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapWithCustomSpaceSnapshotTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapWithCustomSpaceSnapshotTest_vtable {
        destroy: UnifiedHeapWithCustomSpaceSnapshotTest::dtor,
        delete: |p0| unsafe {
            UnifiedHeapWithCustomSpaceSnapshotTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapWithCustomSpaceSnapshotTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap_89ff::internal_ctor_080dc(this as *mut WithUnifiedHeap_89ff);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapWithCustomSpaceSnapshotTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap_89ff::internal_dtor_3b2fa(this as *mut WithUnifiedHeap_89ff);
    }

    #[inline]
    pub unsafe fn TakeHeapSnapshot(
        this: *mut Self,
        stack_state: EmbedderStackState,
        snapshot_mode: HeapProfiler_HeapSnapshotMode,
    ) -> *const HeapSnapshot {
        let heap_profiler =
            Isolate::GetHeapProfiler(<WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform>>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform>,
            ));
        let mut options = HeapProfiler_HeapSnapshotOptions::new();
        options.snapshot_mode = snapshot_mode;
        options.numerics_mode = heap_profiler_numerics_mode::kHideNumericValues;
        options.stack_state = stack_state;
        HeapProfiler::TakeHeapSnapshot(heap_profiler, &raw const options)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test {
    pub base: UnifiedHeapWithCustomSpaceSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test),
    pub delete: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test_vtable {
        destroy: UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Ensure that only things held by Persistent handles will remain after GC.
        rt::local!(no_css, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_css,
            crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin_b23e::isolate::<
                WithCppHeapWithCustomSpace_TestWithPlatform,
                0,
            >(this as *const WithInternalIsolateMixin_b23e)),
        );
        let _no_css = rt::guard(no_css);
        // Allocate an object that will be thrown away by the GC, so that there's
        // somewhere for the compactor to move stuff to.
        rt::local!(trash, BasicPersistent<CompactableGCed, StrongPersistentPolicy>);
        BasicPersistent::<CompactableGCed, StrongPersistentPolicy>::ctor_CompactableGCed_ptr(
            trash,
            cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_bd0ca(
                WithUnifiedHeap_89ff::allocation_handle(this as *mut WithUnifiedHeap_89ff),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9173.p() }),
        );
        let _trash = rt::guard(trash);
        // Create the object which we'll actually test.
        rt::local!(gced, BasicPersistent<CompactableHolder, StrongPersistentPolicy>);
        BasicPersistent::<CompactableHolder, StrongPersistentPolicy>::ctor_CompactableHolder_ptr(
            gced,
            MakeGarbageCollected_edf4(
                WithUnifiedHeap_89ff::allocation_handle(this as *mut WithUnifiedHeap_89ff),
                WithUnifiedHeap_89ff::allocation_handle(this as *mut WithUnifiedHeap_89ff),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1fb97.p() }),
        );
        let _gced = rt::guard(gced);
        // Release the persistent reference to the other object.
        BasicPersistent::<CompactableGCed, StrongPersistentPolicy>::internal_Release_c007d(trash);
        let original_pointer = BasicMember_CompactableGCed_056e::internal_Get_const_669eb(
            &raw const (*BasicPersistent::<CompactableHolder, StrongPersistentPolicy>::op_arrow(gced)).object,
        ) as *mut rt::c_void;
        // This first snapshot should not trigger compaction of the cppgc heap because
        // the heap is still very small.
        let snapshot1 = UnifiedHeapWithCustomSpaceSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapWithCustomSpaceSnapshotTest,
            embedder_stack_state::kNoHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot1, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        462,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_ref::<CompactableGCed>(
                &raw mut gtest_ar,
                c"original_pointer".as_ptr(),
                c"gced->object.Get()".as_ptr(),
                &raw const original_pointer,
                &BasicMember_CompactableGCed_056e::internal_Get_const_669eb(
                    &raw const (*BasicPersistent::<CompactableHolder, StrongPersistentPolicy>::op_arrow(gced)).object,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        463,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Manually run a GC with compaction. The GCed object should move.
        Compactor::EnableForNextGCForTesting(HeapBase::compactor(crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(
            Heap::cpp_heap(crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin_b23e::isolate::<
                WithCppHeapWithCustomSpace_TestWithPlatform,
                0,
            >(
                this as *const WithInternalIsolateMixin_b23e,
            ))),
        ) as *mut HeapBase));
        InvokeMajorGC_GCFlag(
            WithInternalIsolateMixin_b23e::isolate::<WithCppHeapWithCustomSpace_TestWithPlatform, 0>(
                this as *const WithInternalIsolateMixin_b23e,
            ),
            gc_flag::kReduceMemoryFootprint,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_CompactableGCed_ptr(
                &raw mut gtest_ar,
                c"original_pointer".as_ptr(),
                c"gced->object.Get()".as_ptr(),
                &raw const original_pointer,
                &BasicMember_CompactableGCed_056e::internal_Get_const_669eb(
                    &raw const (*BasicPersistent::<CompactableHolder, StrongPersistentPolicy>::op_arrow(gced)).object,
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        470,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        // In the second heap snapshot, the moved object should still have the same
        // ID.
        let snapshot2 = UnifiedHeapWithCustomSpaceSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapWithCustomSpaceSnapshotTest,
            embedder_stack_state::kNoHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot2, 3)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        476,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        rt::local!(ids1, vector_BigO);
        {
            rt::temp!(t_15, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_15.p(), GetExpectedName_CompactableGCed(), rt::zeroed!(allocator<i8>));
            GetIds(ids1, snapshot1, t_15.live());
        }
        let _ids1 = rt::guard(ids1);
        rt::local!(ids2, vector_BigO);
        {
            rt::temp!(t_16, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_16.p(), GetExpectedName_CompactableGCed(), rt::zeroed!(allocator<i8>));
            GetIds(ids2, snapshot2, t_16.live());
        }
        let _ids2 = rt::guard(ids2);
        // Depending on build config, GetIds might have returned only the ID for the
        // CompactableGCed instance or it might have also returned the ID for the
        // CompactableHolder.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    vector_BigO::size(ids1) == 1 || vector_BigO::size(ids1) == 2,
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ids1.size() == 1 || ids1.size() == 2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        sort___wrap_iter_u32_ptr(vector_BigO::begin(ids1), vector_BigO::end(ids1));
        sort___wrap_iter_u32_ptr(vector_BigO::begin(ids2), vector_BigO::end(ids2));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_vector_u32_vector_u32(&raw mut gtest_ar, c"ids1".as_ptr(), c"ids2".as_ptr(), ids1, ids2);
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        487,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapWithCustomSpaceSnapshotTest::ctor(this as *mut UnifiedHeapWithCustomSpaceSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test_test_info_() {
    *UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b6c);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"UnifiedHeapWithCustomSpaceSnapshotTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(t_1.live(), c"ConsistentIdAfterCompaction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 439);
            t_2.live()
        }, GetTypeId_df4b(), SuiteApiResolver::<UnifiedHeapWithCustomSpaceSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(), 439), SuiteApiResolver::<UnifiedHeapWithCustomSpaceSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(), 439), unique_ptr_5b6c::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test>>(TestFactoryImpl::<UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test>::internal_new_5d7eb());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapWithCustomSpaceSnapshotTest_ConsistentIdAfterCompaction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UnifiedHeapWithCustomSpaceSnapshotTest::dtor(this as *mut UnifiedHeapWithCustomSpaceSnapshotTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(gced, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>);
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_fc58c(gced, cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>)), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b4e77.p() }));
        let _gced = rt::guard(gced);
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        494,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                kExpectedCppCrossThreadRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_7.add(2), GetExpectedName_GCed(), rt::zeroed!(allocator<i8>));
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        497,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppCrossThreadRootsName, GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test_test_info_() {
    *UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_15cf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainedByCppCrossThreadRoot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_15cf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test,
                >::internal_new_30cea());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_RetainedByCppCrossThreadRoot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainedByStackRoots_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainedByStackRoots_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByStackRoots_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByStackRoots_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByStackRoots_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByStackRoots_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByStackRoots_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByStackRoots_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_RetainedByStackRoots_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_RetainedByStackRoots_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_RetainedByStackRoots_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_RetainedByStackRoots_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_RetainedByStackRoots_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_RetainedByStackRoots_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_RetainedByStackRoots_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut gced: *mut GCed = std::ptr::null_mut::<GCed>();
        rt::store_volatile(
            &raw mut gced,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(WithUnifiedHeap::<
                WithContextMixin<TestWithHeapInternals>,
            >::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            )),
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                kExpectedCppStackRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_7.add(2), GetExpectedName_GCed(), rt::zeroed!(allocator<i8>));
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        507,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppStackRootsName, GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"gced->GetHumanReadableName()".as_ptr(),
                c"GetExpectedName<GCed>()".as_ptr(),
                GCed::GetHumanReadableName(rt::load_volatile::<*mut GCed>(&raw mut gced)),
                GetExpectedName_GCed(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        508,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_RetainedByStackRoots_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_RetainedByStackRoots_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_RetainedByStackRoots_Test_test_info_() {
    *UnifiedHeapSnapshotTest_RetainedByStackRoots_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a24a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainedByStackRoots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                500,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                500,
            ),
            unique_ptr_a24a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_RetainedByStackRoots_Test>>(
                    TestFactoryImpl::<UnifiedHeapSnapshotTest_RetainedByStackRoots_Test>::internal_new_8d89c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_RetainedByStackRoots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Keep keys alive in case we trigger GC during CreateEphemeronContainer.
        let mut keys = vector_c9e5::new();
        let _keys = rt::guard(&raw mut keys);
        let container = CreateEphemeronContainer(
            &raw mut keys,
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
        );
        let backing = EphemeronContainer::backing(container);
        // Here we want to clear the vector of Persistents to demonstrate the keys are
        // kept alive just from the backing pointer on the stack.
        vector_c9e5::__Cr_clear_ab82d(&raw mut keys);
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        524,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let heap_snapshot = snapshot as *mut crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
        let backing_entry = GetEntryFor_T::<EphemeronContainerBacking>(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            heap_snapshot,
            backing,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backing_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const backing_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        531,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsRetainedByCppStackRoot(heap_snapshot, backing_entry)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        532,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsRetainedByCppStackRoot(heap_snapshot, *backing_entry)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        // Because the backing is reachable from stack, the backing object has an edge
        // to each key in it, as well as an ephemeron edge to each value.
        {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"static_cast<int>(2 * EphemeronContainerBacking::kEphemeronCount)".as_ptr(),
                    c"backing_entry->children_count()".as_ptr(),
                    &((2 * EphemeronContainerBacking::kEphemeronCount) as i32),
                    &HeapEntry::children_count(backing_entry),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            536,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
        for i in 0..EphemeronContainerBacking::kEphemeronCount {
            let key_entry = GetEntryFor_T::<EphemeronKey>(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), heap_snapshot, EphemeronContainer::key(container, i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"key_entry".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const key_entry,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            541,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                    return;
                }
            }
            let value_entry = GetEntryFor_T::<EphemeronValue>(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), heap_snapshot, EphemeronContainer::value(container, i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"value_entry".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const value_entry,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor(
                            t_20.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            544,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                    return;
                }
            }
            // The ephemeron container backing is reachable from stack, so the container
            // has an edge to all keys.
            let backing_to_key = FindFirstEdgeTo(backing_entry, key_entry);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"backing_to_key".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const backing_to_key,
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor(
                            t_23.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            550,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kElement".as_ptr(),
                    c"backing_to_key->type()".as_ptr(),
                    &HeapGraphEdge::kElement,
                    &HeapGraphEdge::type_(backing_to_key),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_24, Message);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor(
                            t_26.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            551,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_26.live(), a_25);
                    }
                }
            }
            rt::local!(expected_name, stringstream);
            stringstream::ctor(expected_name);
            let _expected_name = rt::guard(expected_name);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_u32(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        (expected_name as *mut u8)
                                                            .add(offset_of!(stringstream, vptr_16))
                                                            as *mut ostream,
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
            let key_to_value = FindFirstEdgeTo(key_entry, value_entry);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"key_to_value".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const key_to_value,
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = t_27.live() as *const Message;
                        AssertHelper::ctor(
                            t_29.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            562,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kInternal".as_ptr(),
                    c"key_to_value->type()".as_ptr(),
                    &HeapGraphEdge::kInternal,
                    &HeapGraphEdge::type_(key_to_value),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_30, Message);
                        rt::temp!(t_32, AssertHelper);
                        Message::ctor(t_30.p());
                        let a_31 = t_30.live() as *const Message;
                        AssertHelper::ctor(
                            t_32.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            563,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_32.live(), a_31);
                    }
                }
            }
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    rt::temp!(t_33, basic_string<i8>);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(HeapGraphEdge::name(
                                key_to_value,
                            ))
                            .ends_with_string_view(<basic_string<i8>>::to_string_view({
                                stringstream::str__const(t_33.p(), expected_name);
                                t_33.live()
                            })),
                        ),
                        expected_result: true,
                    }
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_37, basic_string<i8>);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size_: 68,
                                _of: std::marker::PhantomData,
                            },
                            565,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_37.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"std::string_view(key_to_value->name()).ends_with(expected_name.str())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_37.live()
                            }),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
            // The backing also has an edge to the linked ephemeron value.
            let backing_to_value = FindFirstEdgeTo(backing_entry, value_entry);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"backing_to_value".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const backing_to_value,
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_38, Message);
                        rt::temp!(t_40, AssertHelper);
                        Message::ctor(t_38.p());
                        let a_39 = t_38.live() as *const Message;
                        AssertHelper::ctor(
                            t_40.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            570,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_40.live(), a_39);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kInternal".as_ptr(),
                    c"backing_to_value->type()".as_ptr(),
                    &HeapGraphEdge::kInternal,
                    &HeapGraphEdge::type_(backing_to_value),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_41, Message);
                        rt::temp!(t_43, AssertHelper);
                        Message::ctor(t_41.p());
                        let a_42 = t_41.live() as *const Message;
                        AssertHelper::ctor(
                            t_43.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            571,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_43.live(), a_42);
                    }
                }
            }
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    rt::temp!(t_44, basic_string<i8>);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(HeapGraphEdge::name(
                                backing_to_value,
                            ))
                            .ends_with_string_view(<basic_string<i8>>::to_string_view({
                                stringstream::str__const(t_44.p(), expected_name);
                                t_44.live()
                            })),
                        ),
                        expected_result: true,
                    }
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_45, Message);
                        rt::temp!(t_48, basic_string<i8>);
                        rt::temp!(t_47, AssertHelper);
                        Message::ctor(t_45.p());
                        let a_46 = t_45.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_47.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size_: 68,
                                _of: std::marker::PhantomData,
                            },
                            573,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_48.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"std::string_view(backing_to_value->name()) .ends_with(expected_name.str())"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_48.live()
                            }),
                        );
                        AssertHelper::op_assign(t_47.live(), a_46);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test_test_info_() {
    *UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7945);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EphemeronContainerReachableFromStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                511,
            ),
            unique_ptr_7945::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test,
                >::internal_new_51ee6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_EphemeronContainerReachableFromStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut keys = vector_c9e5::new();
        let _keys = rt::guard(&raw mut keys);
        rt::local!(container, BasicPersistent<EphemeronContainer, StrongPersistentPolicy>);
        BasicPersistent::<EphemeronContainer, StrongPersistentPolicy>::ctor_EphemeronContainer_ptr(
            container,
            CreateEphemeronContainer(
                &raw mut keys,
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a2206.p() }),
        );
        let _container = rt::guard(container);
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kNoHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        let heap_snapshot = snapshot as *mut crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"GetEntryByName(heap_snapshot, kExpectedCppStackRootsName)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                GetEntryByName(
                    heap_snapshot,
                    kExpectedCppStackRootsName.p() as *const i8,
                    __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        587,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let backing_entry = GetEntryFor_T::<EphemeronContainerBacking>(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            heap_snapshot,
            EphemeronContainer::backing(BasicPersistent::<EphemeronContainer, StrongPersistentPolicy>::op_arrow(
                container,
            )),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backing_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const backing_entry,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        591,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        // The ephemeron container backing now gets ephemeron edges to values even
        // when not reachable from stack.
        {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"static_cast<int>(EphemeronContainerBacking::kEphemeronCount)".as_ptr(),
                    c"backing_entry->children_count()".as_ptr(),
                    &(EphemeronContainerBacking::kEphemeronCount as i32),
                    &HeapEntry::children_count(backing_entry),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            595,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        for i in 0..EphemeronContainerBacking::kEphemeronCount {
            let key_entry = GetEntryFor_T::<EphemeronKey>(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), heap_snapshot, EphemeronContainer::key(BasicPersistent::<EphemeronContainer, StrongPersistentPolicy>::op_arrow(container), i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"key_entry".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const key_entry,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            600,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                    return;
                }
            }
            let value_entry = GetEntryFor_T::<EphemeronValue>(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), heap_snapshot, EphemeronContainer::value(BasicPersistent::<EphemeronContainer, StrongPersistentPolicy>::op_arrow(container), i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"value_entry".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const value_entry,
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            603,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                    return;
                }
            }
            rt::local!(expected_name, stringstream);
            stringstream::ctor(expected_name);
            let _expected_name = rt::guard(expected_name);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_u32(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        (expected_name as *mut u8)
                                                            .add(offset_of!(stringstream, vptr_16))
                                                            as *mut ostream,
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
            let key_to_value = FindFirstEdgeTo(key_entry, value_entry);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"key_to_value".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const key_to_value,
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            614,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kInternal".as_ptr(),
                    c"key_to_value->type()".as_ptr(),
                    &HeapGraphEdge::kInternal,
                    &HeapGraphEdge::type_(key_to_value),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            615,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    rt::temp!(t_22, basic_string<i8>);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(HeapGraphEdge::name(
                                key_to_value,
                            ))
                            .ends_with_string_view(<basic_string<i8>>::to_string_view({
                                stringstream::str__const(t_22.p(), expected_name);
                                t_22.live()
                            })),
                        ),
                        expected_result: true,
                    }
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_23, Message);
                        rt::temp!(t_26, basic_string<i8>);
                        rt::temp!(t_25, AssertHelper);
                        Message::ctor(t_23.p());
                        let a_24 = t_23.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_25.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size_: 68,
                                _of: std::marker::PhantomData,
                            },
                            617,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_26.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"std::string_view(key_to_value->name()).ends_with(expected_name.str())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_26.live()
                            }),
                        );
                        AssertHelper::op_assign(t_25.live(), a_24);
                    }
                }
            }
            // The backing also has an edge to the linked ephemeron value.
            let backing_to_value = FindFirstEdgeTo(backing_entry, value_entry);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"backing_to_value".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const backing_to_value,
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = t_27.live() as *const Message;
                        AssertHelper::ctor(
                            t_29.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            622,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kInternal".as_ptr(),
                    c"backing_to_value->type()".as_ptr(),
                    &HeapGraphEdge::kInternal,
                    &HeapGraphEdge::type_(backing_to_value),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_30, Message);
                        rt::temp!(t_32, AssertHelper);
                        Message::ctor(t_30.p());
                        let a_31 = t_30.live() as *const Message;
                        AssertHelper::ctor(
                            t_32.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            623,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_32.live(), a_31);
                    }
                }
            }
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    rt::temp!(t_33, basic_string<i8>);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(HeapGraphEdge::name(
                                backing_to_value,
                            ))
                            .ends_with_string_view(<basic_string<i8>>::to_string_view({
                                stringstream::str__const(t_33.p(), expected_name);
                                t_33.live()
                            })),
                        ),
                        expected_result: true,
                    }
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_37, basic_string<i8>);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size_: 68,
                                _of: std::marker::PhantomData,
                            },
                            625,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_37.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"std::string_view(backing_to_value->name()) .ends_with(expected_name.str())"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_37.live()
                            }),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test_test_info_() {
    *UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_53a7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EphemeronContainerNotReachableFromStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                577,
            ),
            unique_ptr_53a7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test,
                >::internal_new_1b02f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_EphemeronContainerNotReachableFromStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::local!(traced, TracedReference<Object>);
        TracedReference::<Object>::ctor_Isolate_ptr(
            traced,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        639,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                kExpectedCppStackTracedHandlesName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_7.add(2), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        642,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppStackTracedHandlesName, \"Object\"})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test_test_info_() {
    *UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3040_73040);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainedByCppStackRootTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                629,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                629,
            ),
            __Cr_unique_ptr_3040_73040::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test,
                >::internal_new_5b2a2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_RetainedByCppStackRootTracedReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithTracedReference {
    pub v8_object_: TracedReference<Object>,
}

impl GCedWithTracedReference {
    #[inline]
    pub unsafe fn new() -> Self { Self { v8_object_: TracedReference::<Object>::new() } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_172::<Object>(v, &raw const (*this).v8_object_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_NoWeakTracedReference_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_NoWeakTracedReference_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_NoWeakTracedReference_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_NoWeakTracedReference_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_NoWeakTracedReference_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_NoWeakTracedReference_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_NoWeakTracedReference_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapSnapshotTest_NoWeakTracedReference_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_NoWeakTracedReference_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_NoWeakTracedReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_NoWeakTracedReference_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_NoWeakTracedReference_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_NoWeakTracedReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_NoWeakTracedReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_NoWeakTracedReference_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let mut gced: *mut GCedWithTracedReference = std::ptr::null_mut::<GCedWithTracedReference>();
        rt::store_volatile(
            &raw mut gced,
            MakeGarbageCollected_GCedWithTracedReference(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
        );
        TracedReference::<Object>::v8_Reset_Isolate_ptr_T_358_bf12d(
            &raw mut (*rt::load_volatile::<*mut GCedWithTracedReference>(&raw mut gced)).v8_object_,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            &Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kNoHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        668,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                kExpectedCppStackTracedHandlesName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_7.add(2), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), false)),
                    expected_result: false,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        671,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppStackTracedHandlesName, \"Object\"})".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_13, [basic_string<i8>; 3]);
                rt::temp!(t_12, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_12.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_14 = t_13.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_14,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_14.add(1),
                                c"(Traced handles)".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_14.add(2), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_13.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_12.live(), false)),
                    expected_result: false,
                }
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        673,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_18.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, \"(Traced handles)\", \"Object\"})".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_NoWeakTracedReference_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_NoWeakTracedReference_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_NoWeakTracedReference_Test_test_info_() {
    *UnifiedHeapSnapshotTest_NoWeakTracedReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e9c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoWeakTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                657,
            ),
            unique_ptr_1e9c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_NoWeakTracedReference_Test>>(
                    TestFactoryImpl::<UnifiedHeapSnapshotTest_NoWeakTracedReference_Test>::internal_new_5442c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_NoWeakTracedReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(base_without_name, BasicPersistent<BaseWithoutName, StrongPersistentPolicy>);
        BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::ctor_BaseWithoutName_ptr(
            base_without_name,
            MakeGarbageCollected_BaseWithoutName(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b8f10.p() }),
        );
        let _base_without_name = rt::guard(base_without_name);
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        680,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(2),
                                GetExpectedName_BaseWithoutName(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        683,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        CheckSize(
            snapshot,
            GetExpectedName_BaseWithoutName(),
            GetCppSize::<BaseWithoutName>(
                BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::internal_Get_const_4bcfd(base_without_name),
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GetExtraNativeBytes(snapshot)".as_ptr(),
                &0,
                &GetExtraNativeBytes(snapshot),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        686,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test_test_info_() {
    *UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a41);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainingUnnamedTypeWithInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                676,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                676,
            ),
            unique_ptr_3a41::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test,
                >::internal_new_78f64());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithInternalDetails_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(base_without_name, BasicPersistent<BaseWithoutName, StrongPersistentPolicy>);
        BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::ctor_BaseWithoutName_ptr(
            base_without_name,
            MakeGarbageCollected_BaseWithoutName(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eb8eb.p() }),
        );
        let _base_without_name = rt::guard(base_without_name);
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kRegular,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        695,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(2),
                                GetExpectedName_BaseWithoutName(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        698,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        CheckSize(
            snapshot,
            GetExpectedName_BaseWithoutName(),
            GetCppSize::<BaseWithoutName>(
                BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::internal_Get_const_4bcfd(base_without_name),
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GetExtraNativeBytes(snapshot)".as_ptr(),
                &0,
                &GetExtraNativeBytes(snapshot),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        701,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test_test_info_() {
    *UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f115);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainingUnnamedTypeWithoutInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                689,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                689,
            ),
            unique_ptr_f115::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test,
                >::internal_new_af34c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_RetainingUnnamedTypeWithoutInternalDetails_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(base_without_name, BasicPersistent<BaseWithoutName, StrongPersistentPolicy>);
        BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::ctor_BaseWithoutName_ptr(
            base_without_name,
            MakeGarbageCollected_BaseWithoutName(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7ae21.p() }),
        );
        let _base_without_name = rt::guard(base_without_name);
        let a_1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(WithUnifiedHeap::<
            WithContextMixin<TestWithHeapInternals>,
        >::allocation_handle(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        )) as *mut BaseWithoutName;
        BasicMember_BaseWithoutName_a71d::internal_op_assign_T_b2b1d(
            &raw mut (*BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::op_arrow(base_without_name)).next,
            a_1,
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kRegular,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        712,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_7, [basic_string<i8>; 4]);
                rt::temp!(t_6, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_6.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_8 = t_7.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_8,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_8.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_8.add(2),
                                GetExpectedName_BaseWithoutName(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_8.add(3), GetExpectedName_GCed(), rt::zeroed!(allocator<i8>));
                            t_7.live()
                        } as *const basic_string<i8>,
                        __size_: 4,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_6.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        716,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>(), GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        CheckSize(
            snapshot,
            GetExpectedName_BaseWithoutName(),
            GetCppSize::<BaseWithoutName>(
                BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::internal_Get_const_4bcfd(base_without_name),
            ),
        );
        CheckSize(
            snapshot,
            GetExpectedName_GCed(),
            GetCppSize::<BaseWithoutName>(BasicMember_BaseWithoutName_a71d::internal_Get_const_8bca7(
                &raw const (*BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::op_arrow(base_without_name))
                    .next,
            )),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GetExtraNativeBytes(snapshot)".as_ptr(),
                &0,
                &GetExtraNativeBytes(snapshot),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        721,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test_test_info_() {
    *UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a140_fa140);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainingNamedThroughUnnamed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                704,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                704,
            ),
            __Cr_unique_ptr_a140_fa140::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test,
                >::internal_new_ff0b7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_RetainingNamedThroughUnnamed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_PendingCallStack_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_PendingCallStack_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_PendingCallStack_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_PendingCallStack_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_PendingCallStack_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_PendingCallStack_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_PendingCallStack_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapSnapshotTest_PendingCallStack_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_PendingCallStack_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_PendingCallStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_PendingCallStack_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_PendingCallStack_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_PendingCallStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_PendingCallStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_PendingCallStack_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test ensures that the algorithm handles references into the current call
        // stack.
        //
        // Graph:
        //   Persistent -> BaseWithoutName (2) <-> BaseWithoutName (1) -> GCed (3)
        //
        // Visitation order is (1)->(2)->(3) which is a corner case, as when following
        // back from (2)->(1) the object in (1) is already visited and will only later
        // be marked as visible.
        let first = MakeGarbageCollected_BaseWithoutName(
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
        );
        let second = MakeGarbageCollected_BaseWithoutName(
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
        );
        BasicMember_BaseWithoutName_a71d::internal_op_assign_T_b2b1d(&raw mut (*first).next, second);
        BasicMember_BaseWithoutName_a71d::internal_op_assign_T_b2b1d(
            &raw mut (*BasicMember_BaseWithoutName_a71d::internal_op_arrow_const_48e79(&raw const (*first).next)).next,
            first,
        );
        let third = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(WithUnifiedHeap::<
            WithContextMixin<TestWithHeapInternals>,
        >::allocation_handle(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        ));
        BasicMember_BaseWithoutName_a71d::internal_op_assign_T_b2b1d(
            &raw mut (*first).next2,
            third as *mut BaseWithoutName,
        );
        rt::local!(holder, BasicPersistent<BaseWithoutName, StrongPersistentPolicy>);
        BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::ctor_BaseWithoutName_ptr(
            holder,
            second,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_848b7.p() }),
        );
        let _holder = rt::guard(holder);
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kRegular,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        747,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 5]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(2),
                                GetExpectedName_BaseWithoutName(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(3),
                                GetExpectedName_BaseWithoutName(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_7.add(4), GetExpectedName_GCed(), rt::zeroed!(allocator<i8>));
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 5,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        752,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>(), GetExpectedName<BaseWithoutName>(), GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        CheckSize(snapshot, GetExpectedName_BaseWithoutName(), GetCppSize::<BaseWithoutName>(first));
        CheckSize(snapshot, GetExpectedName_GCed(), GetCppSize::<GCed>(third));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GetExtraNativeBytes(snapshot)".as_ptr(),
                &0,
                &GetExtraNativeBytes(snapshot),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        755,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_PendingCallStack_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_PendingCallStack_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_PendingCallStack_Test_test_info_() {
    *UnifiedHeapSnapshotTest_PendingCallStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_94cd_b94cd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PendingCallStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                724,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                724,
            ),
            __Cr_unique_ptr_94cd_b94cd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_PendingCallStack_Test>>(
                    TestFactoryImpl::<UnifiedHeapSnapshotTest_PendingCallStack_Test>::internal_new_82fa9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_PendingCallStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test {
    pub unsafe fn TestBody(this: *mut Self) {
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
        rt::local!(hidden_holder, BasicPersistent<BaseWithoutName, StrongPersistentPolicy>);
        BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::ctor_BaseWithoutName_ptr(
            hidden_holder,
            MakeGarbageCollected_BaseWithoutName(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ae9ce.p() }),
        );
        let _hidden_holder = rt::guard(hidden_holder);
        let first = MakeGarbageCollected_BaseWithoutName(
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
        );
        let second = MakeGarbageCollected_BaseWithoutName(
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
        );
        BasicMember_BaseWithoutName_a71d::internal_op_assign_T_b2b1d(&raw mut (*first).next, second);
        {
            rt::local!(t_1, BasicMember_BaseWithoutName_a71d);
            BasicMember_BaseWithoutName_a71d::ctor_BaseWithoutName_ref(
                t_1,
                BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::op_deref(hidden_holder),
            );
            BasicMember_BaseWithoutName_a71d::internal_op_assign_T_99281(&raw mut (*second).next, t_1);
        }
        BasicMember_BaseWithoutName_a71d::internal_op_assign_T_b2b1d(&raw mut (*second).next2, first);
        BasicMember_BaseWithoutName_a71d::internal_op_assign_T_b2b1d(
            &raw mut (*first).next2,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(WithUnifiedHeap::<
                WithContextMixin<TestWithHeapInternals>,
            >::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            )) as *mut BaseWithoutName,
        );
        rt::local!(holder, BasicPersistent<BaseWithoutName, StrongPersistentPolicy>);
        BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::ctor_BaseWithoutName_ptr(
            holder,
            first,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5410a.p() }),
        );
        let _holder = rt::guard(holder);
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kRegular,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        787,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_7, [basic_string<i8>; 6]);
                rt::temp!(t_6, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_6.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_8 = t_7.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_8,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_8.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_8.add(2),
                                GetExpectedName_BaseWithoutName(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_8.add(3),
                                GetExpectedName_BaseWithoutName(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_8.add(4),
                                GetExpectedName_BaseWithoutName(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_8.add(5), GetExpectedName_GCed(), rt::zeroed!(allocator<i8>));
                            t_7.live()
                        } as *const basic_string<i8>,
                        __size_: 6,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_6.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        792,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>(), GetExpectedName<BaseWithoutName>(), GetExpectedName<BaseWithoutName>(), GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test_test_info_() {
    *UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a67d_aa67d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReferenceToFinishedSCC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                758,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                758,
            ),
            __Cr_unique_ptr_a67d_aa67d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test>>(
                    TestFactoryImpl::<UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test>::internal_new_1bab7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_ReferenceToFinishedSCC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithJSRef_vtable {
    pub Trace: unsafe fn(*const GCedWithJSRef, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithJSRef {
    pub vptr: *const rt::Table,
    pub v8_object_: TracedReference<Object>,
    pub detachedness_: EmbedderGraph_Node_Detachedness,
}

pub static GCedWithJSRef_VTABLE: rt::Const<(rt::VTable<GCedWithJSRef_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithJSRef_vtable { Trace: GCedWithJSRef::Trace },
},));

impl GCedWithJSRef {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const GCedWithJSRef_VTABLE.0.0.slots as *const rt::Table,
            v8_object_: TracedReference::<Object>::new(),
            detachedness_: embedder_graph_node_detachedness::kUnknown,
        }
    }
}

pub static GCedWithJSRef_kExpectedName: rt::Const<[i8; 51]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::GCedWithJSRef"));

impl GCedWithJSRef {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_172::<Object>(v, &raw const (*this).v8_object_);
    }

    #[inline]
    pub unsafe fn SetV8Object(this: *mut Self, isolate: *mut Isolate, object: Local<Object>) {
        TracedReference::<Object>::v8_Reset_Isolate_ptr_T_358_bf12d(
            &raw mut (*this).v8_object_,
            isolate,
            &raw const object,
        );
    }

    #[inline]
    pub unsafe fn wrapper(this: *mut Self) -> *mut TracedReference<Object> { &raw mut (*this).v8_object_ }

    #[inline]
    pub unsafe fn set_detachedness(this: *mut Self, detachedness: EmbedderGraph_Node_Detachedness) {
        (*this).detachedness_ = detachedness;
    }

    #[inline]
    pub unsafe fn detachedness(this: *const Self) -> EmbedderGraph_Node_Detachedness { (*this).detachedness_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsTestingScope {
    pub isolate_: *mut Isolate,
    pub handle_scope_: HandleScope,
    pub context_: Local<Context>,
    pub context_scope_: Context_Scope,
}

impl rt::Destroy for JsTestingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsTestingScope) { JsTestingScope::dtor(this) }
}

impl JsTestingScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Context_Scope::dtor(&raw mut (*this).context_scope_);
        HandleScope::dtor(&raw mut (*this).handle_scope_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).handle_scope_ = HandleScope::new(isolate);
        (*this).context_ = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context_Scope::ctor(&raw mut (*this).context_scope_, (*this).context_);
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Local<Context> { (*this).context_ }
}

pub unsafe fn SetupWrapperWrappablePair(
    ret: *mut BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>,
    testing_scope: *mut JsTestingScope,
    allocation_handle: *mut AllocationHandle,
    name: *const i8,
    detachedness: EmbedderGraph_Node_Detachedness,
) {
    BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::ctor_GCedWithJSRef_ptr(
        ret,
        MakeGarbageCollected_GCedWithJSRef(allocation_handle),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d0a07.p() }),
    );
    let _gc_w_js_ref = rt::guard(ret);
    let wrapper_object = WrapperHelper::CreateWrapper(
        JsTestingScope::context(testing_scope),
        BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::internal_Get_const_4bcfd(ret) as *mut rt::c_void,
        name,
    );
    GCedWithJSRef::SetV8Object(
        BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::op_arrow(ret),
        JsTestingScope::isolate(testing_scope),
        wrapper_object,
    );
    GCedWithJSRef::set_detachedness(
        BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::op_arrow(ret),
        detachedness,
    );
    core::mem::forget(_gc_w_js_ref);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test ensures that a C++->JS reference forces an object to be visible in the
        // snapshot.
        rt::local!(testing_scope, JsTestingScope);
        JsTestingScope::ctor(
            testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(testing_scope);
        rt::local!(gc_w_js_ref, BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>);
        SetupWrapperWrappablePair(
            gc_w_js_ref,
            testing_scope,
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
            c"LeafJSObject".as_ptr(),
            embedder_graph_node_detachedness::kUnknown,
        );
        let _gc_w_js_ref = rt::guard(gc_w_js_ref);
        // Reset the JS->C++ ref or otherwise the nodes would be merged.
        WrapperHelper::ResetWrappableConnection(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            BasicTracedReference::<Object>::Get(
                GCedWithJSRef::wrapper(BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::op_arrow(gc_w_js_ref))
                    as *const BasicTracedReference<Object>,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            ),
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kRegular,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        871,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 4]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(2),
                                GetExpectedName_GCedWithJSRef(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(3),
                                c"LeafJSObject".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 4,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), true)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        876,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath(*snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), \"LeafJSObject\"}, true)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test_test_info_() {
    *UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_950c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSReferenceForcesVisibleObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                859,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                859,
            ),
            unique_ptr_950c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test,
                >::internal_new_c4fa8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        UnifiedHeapSnapshotTest::TestMergedWrapperNode(
            this as *mut UnifiedHeapSnapshotTest,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test_test_info_() {
    *UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7fb3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergedWrapperNodeWithInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                915,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                915,
            ),
            unique_ptr_7fb3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test,
                >::internal_new_f6cdd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_MergedWrapperNodeWithInternalDetails_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        UnifiedHeapSnapshotTest::TestMergedWrapperNode(
            this as *mut UnifiedHeapSnapshotTest,
            heap_profiler_heap_snapshot_mode::kRegular,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test_test_info_() {
    *UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6221);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergedWrapperNodeWithoutInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                919,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                919,
            ),
            unique_ptr_6221::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test,
                >::internal_new_945b6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_MergedWrapperNodeWithoutInternalDetails_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachednessHandler {
    pub _empty: u8,
}

impl DetachednessHandler {
    #[inline]
    pub unsafe fn GetDetachedness(
        isolate: *mut Isolate,
        v8_value: *const Local<Value>,
        p3: u16,
        p4: *mut rt::c_void,
    ) -> EmbedderGraph_Node_Detachedness {
        *DetachednessHandler_callback_count.p() = (*DetachednessHandler_callback_count.p()).wrapping_add(1);
        GCedWithJSRef::detachedness(WrapperHelper::UnwrapAs::<GCedWithJSRef>(
            isolate,
            (*v8_value).v8_As_const_432_fa655::<Object>(),
        ))
    }

    #[inline]
    pub unsafe fn Reset() { *DetachednessHandler_callback_count.p() = 0; }
}

pub static DetachednessHandler_callback_count: rt::Global<usize> = rt::Global::new(0);

pub const kExpectedDetachedValueForUnknown: u8 = embedder_graph_node_detachedness::kUnknown;

pub static kExpectedDetachedValueForUnknown_: rt::Const<u8> = rt::Const::new(kExpectedDetachedValueForUnknown);

pub const kExpectedDetachedValueForAttached: u8 = embedder_graph_node_detachedness::kAttached;

pub static kExpectedDetachedValueForAttached_: rt::Const<u8> = rt::Const::new(kExpectedDetachedValueForAttached);

pub const kExpectedDetachedValueForDetached: u8 = embedder_graph_node_detachedness::kDetached;

pub static kExpectedDetachedValueForDetached_: rt::Const<u8> = rt::Const::new(kExpectedDetachedValueForDetached);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let heap_profiler = Isolate::GetHeapProfiler(isolate);
        HeapProfiler::SetGetDetachednessCallback(
            heap_profiler,
            Some(DetachednessHandler::GetDetachedness),
            std::ptr::null_mut::<rt::c_void>(),
        );
        // Test ensures that objects that are retained by a JS reference are obtained
        // by the GetDetachedJSWrapperObjects() function
        rt::local!(testing_scope, JsTestingScope);
        JsTestingScope::ctor(
            testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(testing_scope);
        rt::local!(gc_w_js_ref, BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>);
        SetupWrapperWrappablePair(
            gc_w_js_ref,
            testing_scope,
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
            c"Obj".as_ptr(),
            embedder_graph_node_detachedness::kDetached,
        );
        let _gc_w_js_ref = rt::guard(gc_w_js_ref);
        // Ensure we are obtaining a Detached Wrapper
        let _cmp: bool = {
            rt::temp!(t_1, vector_Local_Value);
            HeapProfiler::GetDetachedJSWrapperObjects(t_1.p(), heap_profiler);
            CmpEQImpl_i32_usize(1, vector_Local_Value::size(t_1.live()))
        };
        rt::check!(_cmp, V8_Fatal, c"1 == heap_profiler->GetDetachedJSWrapperObjects().size()");
        rt::local!(gc_w_js_ref_not_detached, BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>);
        SetupWrapperWrappablePair(
            gc_w_js_ref_not_detached,
            testing_scope,
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
            c"Obj".as_ptr(),
            embedder_graph_node_detachedness::kAttached,
        );
        let _gc_w_js_ref_not_detached = rt::guard(gc_w_js_ref_not_detached);
        rt::local!(gc_w_js_ref_unknown, BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>);
        SetupWrapperWrappablePair(
            gc_w_js_ref_unknown,
            testing_scope,
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
            c"Obj".as_ptr(),
            embedder_graph_node_detachedness::kUnknown,
        );
        let _gc_w_js_ref_unknown = rt::guard(gc_w_js_ref_unknown);
        // Ensure we are only obtaining Wrappers that are Detached
        let _cmp: bool = {
            rt::temp!(t_2, vector_Local_Value);
            HeapProfiler::GetDetachedJSWrapperObjects(t_2.p(), heap_profiler);
            CmpEQImpl_i32_usize(1, vector_Local_Value::size(t_2.live()))
        };
        rt::check!(_cmp, V8_Fatal, c"1 == heap_profiler->GetDetachedJSWrapperObjects().size()");
        rt::local!(gc_w_js_ref2, BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>);
        SetupWrapperWrappablePair(
            gc_w_js_ref2,
            testing_scope,
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
            c"Obj".as_ptr(),
            embedder_graph_node_detachedness::kDetached,
        );
        let _gc_w_js_ref2 = rt::guard(gc_w_js_ref2);
        rt::local!(gc_w_js_ref3, BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>);
        SetupWrapperWrappablePair(
            gc_w_js_ref3,
            testing_scope,
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
            c"Obj".as_ptr(),
            embedder_graph_node_detachedness::kDetached,
        );
        let _gc_w_js_ref3 = rt::guard(gc_w_js_ref3);
        // Ensure we are obtaining all Detached Wrappers
        let _cmp: bool = {
            rt::temp!(t_3, vector_Local_Value);
            HeapProfiler::GetDetachedJSWrapperObjects(t_3.p(), heap_profiler);
            CmpEQImpl_i32_usize(3, vector_Local_Value::size(t_3.live()))
        };
        rt::check!(_cmp, V8_Fatal, c"3 == heap_profiler->GetDetachedJSWrapperObjects().size()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test_test_info_() {
    *UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_97a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DetachedObjectsRetainedByJSReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                952,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                952,
            ),
            unique_ptr_97a1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test,
                >::internal_new_1928a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_DetachedObjectsRetainedByJSReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test ensures that C++ objects with TracedReference have their V8 objects
        // not merged and queried for detachedness if the backreference is invalid.
        rt::local!(testing_scope, JsTestingScope);
        JsTestingScope::ctor(
            testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(testing_scope);
        // Marking the object as attached. The check below queries for unknown, making
        // sure that the state is not propagated.
        rt::local!(gc_w_js_ref, BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>);
        SetupWrapperWrappablePair(
            gc_w_js_ref,
            testing_scope,
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
            c"MergedObject".as_ptr(),
            embedder_graph_node_detachedness::kAttached,
        );
        let _gc_w_js_ref = rt::guard(gc_w_js_ref);
        DetachednessHandler::Reset();
        HeapProfiler::SetGetDetachednessCallback(
            Isolate::GetHeapProfiler(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
            Some(DetachednessHandler::GetDetachedness),
            std::ptr::null_mut::<rt::c_void>(),
        );
        WrapperHelper::ResetWrappableConnection(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            BasicTracedReference::<Object>::Get(
                GCedWithJSRef::wrapper(BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::op_arrow(gc_w_js_ref))
                    as *const BasicTracedReference<Object>,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            ),
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"DetachednessHandler::callback_count".as_ptr(),
                &0,
                DetachednessHandler_callback_count.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1003,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1004,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_9, [basic_string<i8>; 3]);
                rt::temp!(t_8, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_8.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_10 = t_9.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_10,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_10.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_10.add(2),
                                GetExpectedName_GCedWithJSRef(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_9.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_8.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1010,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath(*snapshot, { kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), })".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_e2ea0(
            snapshot,
            GetExpectedName_GCedWithJSRef(),
            UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_TestBody_Lambda { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_test_info_() {
    *UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b017);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoTriggerForStandAloneTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                988,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                988,
            ),
            unique_ptr_b017::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test,
                >::internal_new_6c59a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"kExpectedDetachedValueForUnknown".as_ptr(),
                c"entry.detachedness()".as_ptr(),
                kExpectedDetachedValueForUnknown_.p(),
                &HeapEntry::detachedness(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1013,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test ensures that objects with JS references that have a valid back
        // reference set do have their detachedness state queried and set (attached
        // version).
        rt::local!(testing_scope, JsTestingScope);
        JsTestingScope::ctor(
            testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(testing_scope);
        rt::local!(gc_w_js_ref, BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>);
        SetupWrapperWrappablePair(
            gc_w_js_ref,
            testing_scope,
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
            c"MergedObject".as_ptr(),
            embedder_graph_node_detachedness::kAttached,
        );
        let _gc_w_js_ref = rt::guard(gc_w_js_ref);
        DetachednessHandler::Reset();
        HeapProfiler::SetGetDetachednessCallback(
            Isolate::GetHeapProfiler(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
            Some(DetachednessHandler::GetDetachedness),
            std::ptr::null_mut::<rt::c_void>(),
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"DetachednessHandler::callback_count".as_ptr(),
                &1,
                DetachednessHandler_callback_count.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1029,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1030,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_9, [basic_string<i8>; 3]);
                rt::temp!(t_8, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_8.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_10 = t_9.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_10,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_10.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_10.add(2),
                                GetExpectedName_GCedWithJSRef(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_9.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_8.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1036,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath(*snapshot, { kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), })".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_2f0c0(
            snapshot,
            GetExpectedName_GCedWithJSRef(),
            UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_TestBody_Lambda { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_test_info_() {
    *UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_46ad);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TriggerDetachednessCallbackSettingAttached".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1017,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1017,
            ),
            unique_ptr_46ad::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test,
                >::internal_new_44272());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"kExpectedDetachedValueForAttached".as_ptr(),
                c"entry.detachedness()".as_ptr(),
                kExpectedDetachedValueForAttached_.p(),
                &HeapEntry::detachedness(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1039,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test ensures that objects with JS references that have a valid back
        // reference set do have their detachedness state queried and set (detached
        // version).
        rt::local!(testing_scope, JsTestingScope);
        JsTestingScope::ctor(
            testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(testing_scope);
        rt::local!(gc_w_js_ref, BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>);
        SetupWrapperWrappablePair(
            gc_w_js_ref,
            testing_scope,
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
            c"MergedObject".as_ptr(),
            embedder_graph_node_detachedness::kDetached,
        );
        let _gc_w_js_ref = rt::guard(gc_w_js_ref);
        DetachednessHandler::Reset();
        HeapProfiler::SetGetDetachednessCallback(
            Isolate::GetHeapProfiler(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
            Some(DetachednessHandler::GetDetachedness),
            std::ptr::null_mut::<rt::c_void>(),
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"DetachednessHandler::callback_count".as_ptr(),
                &1,
                DetachednessHandler_callback_count.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1055,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1056,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_9, [basic_string<i8>; 3]);
                rt::temp!(t_8, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_8.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_10 = t_9.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_10,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_10.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_10.add(2),
                                GetExpectedName_GCedWithJSRef(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_9.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_8.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1062,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath(*snapshot, { kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithJSRef>(), })".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_0d170(
            snapshot,
            GetExpectedName_GCedWithJSRef(),
            UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_TestBody_Lambda { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_test_info_() {
    *UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1398_f9e2ec84a4451398);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TriggerDetachednessCallbackSettingDetached".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1043,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1043,
            ),
            __Cr_unique_ptr_1398_f9e2ec84a4451398::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test,
                >::internal_new_11449());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"kExpectedDetachedValueForDetached".as_ptr(),
                c"entry.detachedness()".as_ptr(),
                kExpectedDetachedValueForDetached_.p(),
                &HeapEntry::detachedness(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1065,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedContext {
    pub base: NameProvider,
    /// This is needed to merge the nodes in the heap snapshot.
    pub object_: TracedReference<Object>,
    pub context_: TracedReference<Context>,
    pub detachedness_: EmbedderGraph_Node_Detachedness,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedContext_vtable {
    pub destroy: unsafe fn(*mut WrappedContext),
    pub delete: unsafe fn(*mut WrappedContext),
    pub GetHumanReadableName: unsafe fn(*const WrappedContext) -> *const i8,
    pub Trace: unsafe fn(*const WrappedContext, *mut Visitor),
}

pub static WrappedContext_VTABLE: rt::Const<(rt::VTable<WrappedContext_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WrappedContext_vtable {
        destroy: WrappedContext::dtor,
        delete: |p0| unsafe {
            WrappedContext::dtor(p0);
            GarbageCollected::<WrappedContext>::op_delete(p0 as *mut rt::c_void);
        },
        GetHumanReadableName: WrappedContext::GetHumanReadableName,
        Trace: WrappedContext::Trace,
    },
},));

impl WrappedContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameProvider::dtor(this as *mut NameProvider); }
}

pub static WrappedContext_kExpectedName: rt::Const<[i8; 21]> = rt::Const::new(rt::chars(b"cppgc WrappedContext"));

impl WrappedContext {
    /// Cycle:
    /// Context -> EmbdderData -> WrappedContext JS object -> WrappedContext cppgc
    /// object -> Context
    #[inline]
    pub unsafe fn New(ret: *mut BasicPersistent<Self, StrongPersistentPolicy>, mut isolate: *mut Isolate) {
        let mut context = Context::New(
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
            WrapperHelper::CreateWrapper(context, std::ptr::null_mut::<rt::c_void>(), c"js WrappedContext".as_ptr());
        Context::SetEmbedderDataV3(
            Local::<Context>::op_arrow(&raw const context),
            Self::kContextDataIndex,
            Local::<Data>::new_T_373::<Object>(obj),
        );
        BasicPersistent::<Self, StrongPersistentPolicy>::ctor_WrappedContext_ptr(
            ret,
            MakeGarbageCollected_WrappedContext_6b32(
                CppHeap::GetAllocationHandle(Isolate::GetCppHeap(isolate)),
                &raw mut isolate,
                &raw mut obj,
                &raw mut context,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf7c9.p() }),
        );
        let _ref = rt::guard(ret);
        WrapperHelper::SetWrappableConnection(
            isolate,
            obj,
            BasicPersistent::<Self, StrongPersistentPolicy>::internal_Get_const_4bcfd(ret) as *mut rt::c_void,
        );
        core::mem::forget(_ref);
    }

    #[inline]
    pub unsafe fn GetDetachedness(
        isolate: *mut Isolate,
        v8_value: Local<Value>,
        p3: u16,
        p4: *mut rt::c_void,
    ) -> EmbedderGraph_Node_Detachedness {
        Self::detachedness(WrapperHelper::UnwrapAs::<Self>(isolate, v8_value.v8_As_const_432_fa655::<Object>()))
    }

    pub unsafe fn GetDetachedness_plain(
        p0: *mut Isolate,
        p1: *const Local<Value>,
        p2: u16,
        p3: *mut rt::c_void,
    ) -> EmbedderGraph_Node_Detachedness {
        Self::GetDetachedness(p0, *p1, p2, p3)
    }

    #[inline]
    pub unsafe fn GetHumanReadableName(this: *const Self) -> *const i8 { WrappedContext_kExpectedName.p() as *const i8 }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_172::<Object>(v, &raw const (*this).object_);
        Visitor::Trace_172::<Context>(v, &raw const (*this).context_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, object: Local<Object>, context: Local<Context>) {
        *(this as *mut NameProvider) = NameProvider::new();
        (*this).base.vptr = &raw const WrappedContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).object_ = TracedReference::<Object>::new();
        (*this).context_ = TracedReference::<Context>::new();
        (*this).detachedness_ = embedder_graph_node_detachedness::kUnknown;
        TracedReference::<Object>::v8_Reset_Isolate_ptr_T_358_bf12d(
            &raw mut (*this).object_,
            isolate,
            &raw const object,
        );
        TracedReference::<Context>::v8_Reset_Isolate_ptr_T_358_bf12d(
            &raw mut (*this).context_,
            isolate,
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn set_detachedness(this: *mut Self, detachedness: EmbedderGraph_Node_Detachedness) {
        (*this).detachedness_ = detachedness;
    }

    #[inline]
    pub unsafe fn detachedness(this: *const Self) -> EmbedderGraph_Node_Detachedness { (*this).detachedness_ }

    pub const kContextDataIndex: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_WrappedContext_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_WrappedContext_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_WrappedContext_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_WrappedContext_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_WrappedContext_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_WrappedContext_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_WrappedContext_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapSnapshotTest_WrappedContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_WrappedContext_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_WrappedContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_WrappedContext_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_WrappedContext_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_WrappedContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_WrappedContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_WrappedContext_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(testing_scope, JsTestingScope);
        JsTestingScope::ctor(
            testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(testing_scope);
        HeapProfiler::SetGetDetachednessCallback(
            Isolate::GetHeapProfiler(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
            Some(WrappedContext::GetDetachedness_plain),
            std::ptr::null_mut::<rt::c_void>(),
        );
        let mut wrapped = rt::room!(BasicPersistent<WrappedContext, StrongPersistentPolicy>);
        WrappedContext::New(
            &raw mut wrapped,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _wrapped = rt::guard(&raw mut wrapped);
        let mut snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1139,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 6]);
                rt::temp!(t_5, vector_string);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(
                        snapshot,
                        {
                            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                                t_5.p(),
                                initializer_list::<basic_string<i8>> {
                                    __begin_: {
                                        let a_7 = t_6.p() as *mut basic_string<i8>;
                                        <basic_string<i8>>::ctor_0(
                                            a_7,
                                            kExpectedGCRootsName.p() as *const i8,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        <basic_string<i8>>::ctor_0(
                                            a_7.add(1),
                                            kExpectedCppRootsName.p() as *const i8,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        <basic_string<i8>>::ctor_0(
                                            a_7.add(2),
                                            WrappedContext::GetHumanReadableName(BasicPersistent::<
                                                WrappedContext,
                                                StrongPersistentPolicy,
                                            >::op_arrow(
                                                &raw const wrapped
                                            )),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        <basic_string<i8>>::ctor_0(
                                            a_7.add(3),
                                            c"system / NativeContext".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        <basic_string<i8>>::ctor_0(
                                            a_7.add(4),
                                            c"system / EmbedderDataArray".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        <basic_string<i8>>::ctor_0(
                                            a_7.add(5),
                                            WrappedContext::GetHumanReadableName(BasicPersistent::<
                                                WrappedContext,
                                                StrongPersistentPolicy,
                                            >::op_arrow(
                                                &raw const wrapped
                                            )),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_6.live()
                                    } as *const basic_string<i8>,
                                    __size_: 6,
                                },
                            );
                            t_5.live()
                        },
                        true,
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1145,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, wrapped->GetHumanReadableName(), \"system / NativeContext\", \"system / EmbedderDataArray\", wrapped->GetHumanReadableName()}, true)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        WrappedContext::set_detachedness(
            BasicPersistent::<WrappedContext, StrongPersistentPolicy>::op_arrow(&raw const wrapped),
            embedder_graph_node_detachedness::kDetached,
        );
        HeapProfiler::DeleteAllHeapSnapshots(Isolate::GetHeapProfiler(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        ));
        snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1150,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_17, [basic_string<i8>; 6]);
                rt::temp!(t_16, vector_string);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(
                        snapshot,
                        {
                            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                                t_16.p(),
                                initializer_list::<basic_string<i8>> {
                                    __begin_: {
                                        let a_18 = t_17.p() as *mut basic_string<i8>;
                                        <basic_string<i8>>::ctor_0(
                                            a_18,
                                            kExpectedGCRootsName.p() as *const i8,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        <basic_string<i8>>::ctor_0(
                                            a_18.add(1),
                                            kExpectedCppRootsName.p() as *const i8,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        <basic_string<i8>>::ctor_0(
                                            a_18.add(2),
                                            WrappedContext::GetHumanReadableName(BasicPersistent::<
                                                WrappedContext,
                                                StrongPersistentPolicy,
                                            >::op_arrow(
                                                &raw const wrapped
                                            )),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        <basic_string<i8>>::ctor_0(
                                            a_18.add(3),
                                            c"system / NativeContext".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        <basic_string<i8>>::ctor_0(
                                            a_18.add(4),
                                            c"system / EmbedderDataArray".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        <basic_string<i8>>::ctor_0(
                                            a_18.add(5),
                                            WrappedContext::GetHumanReadableName(BasicPersistent::<
                                                WrappedContext,
                                                StrongPersistentPolicy,
                                            >::op_arrow(
                                                &raw const wrapped
                                            )),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_17.live()
                                    } as *const basic_string<i8>,
                                    __size_: 6,
                                },
                            );
                            t_16.live()
                        },
                        true,
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, basic_string<i8>);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1156,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_22.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, wrapped->GetHumanReadableName(), \"system / NativeContext\", \"system / EmbedderDataArray\", wrapped->GetHumanReadableName()}, true)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_0da99(
            snapshot,
            WrappedContext::GetHumanReadableName(BasicPersistent::<WrappedContext, StrongPersistentPolicy>::op_arrow(
                &raw const wrapped,
            )),
            UnifiedHeapSnapshotTest_WrappedContext_Test_TestBody_Lambda { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_WrappedContext_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_WrappedContext_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_WrappedContext_Test_test_info_() {
    *UnifiedHeapSnapshotTest_WrappedContext_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_402a_2402a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrappedContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1133,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1133,
            ),
            __Cr_unique_ptr_402a_2402a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_WrappedContext_Test>>(
                    TestFactoryImpl::<UnifiedHeapSnapshotTest_WrappedContext_Test>::internal_new_2df6b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_WrappedContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_WrappedContext_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl UnifiedHeapSnapshotTest_WrappedContext_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *const HeapEntry) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"kExpectedDetachedValueForDetached".as_ptr(),
                c"entry.detachedness()".as_ptr(),
                kExpectedDetachedValueForDetached_.p(),
                &HeapEntry::detachedness(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithDynamicName {
    pub base: NameProvider,
    pub value_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithDynamicName_vtable {
    pub destroy: unsafe fn(*mut GCedWithDynamicName),
    pub delete: unsafe fn(*mut GCedWithDynamicName),
    pub GetHumanReadableName: unsafe fn(*const GCedWithDynamicName) -> *const i8,
    pub Trace: unsafe fn(*const GCedWithDynamicName, *mut Visitor),
}

pub static GCedWithDynamicName_VTABLE: rt::Const<(rt::VTable<GCedWithDynamicName_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCedWithDynamicName_vtable {
            destroy: GCedWithDynamicName::dtor,
            delete: |p0| unsafe {
                GCedWithDynamicName::dtor(p0);
                GarbageCollected::<GCedWithDynamicName>::op_delete(p0 as *mut rt::c_void);
            },
            GetHumanReadableName: GCedWithDynamicName::GetHumanReadableName,
            Trace: GCedWithDynamicName::Trace,
        },
    },));

impl GCedWithDynamicName {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NameProvider::new(), value_: 0 };
        this.base.vptr = &raw const GCedWithDynamicName_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameProvider::dtor(this as *mut NameProvider); }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {}

    #[inline]
    pub unsafe fn SetValue(this: *mut Self, value: i32) { (*this).value_ = value; }

    #[inline]
    pub unsafe fn GetHumanReadableName(this: *const Self) -> *const i8 {
        let heap_profiler = Isolate::GetHeapProfiler(Isolate::GetCurrent());
        if HeapProfiler::IsTakingSnapshot(heap_profiler) {
            let mut name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut name, c"dynamic name ".as_ptr(), {
                    to_string_i32(t_1.p(), (*this).value_);
                    t_1.live()
                });
            }
            let _name = rt::guard(&raw mut name);
            return HeapProfiler::CopyNameForHeapSnapshot(
                heap_profiler,
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const name),
            );
        }
        c"static name".as_ptr()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_DynamicName_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_DynamicName_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_DynamicName_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_DynamicName_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_DynamicName_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_DynamicName_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_DynamicName_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapSnapshotTest_DynamicName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_DynamicName_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_DynamicName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_DynamicName_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_DynamicName_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_DynamicName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_DynamicName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_DynamicName_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(object_zero, BasicPersistent<GCedWithDynamicName, StrongPersistentPolicy>);
        BasicPersistent::<GCedWithDynamicName, StrongPersistentPolicy>::ctor_GCedWithDynamicName_ptr(
            object_zero,
            MakeGarbageCollected_GCedWithDynamicName(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cf86a.p() }),
        );
        let _object_zero = rt::guard(object_zero);
        rt::local!(object_one, BasicPersistent<GCedWithDynamicName, StrongPersistentPolicy>);
        BasicPersistent::<GCedWithDynamicName, StrongPersistentPolicy>::ctor_GCedWithDynamicName_ptr(
            object_one,
            MakeGarbageCollected_GCedWithDynamicName(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_107b6.p() }),
        );
        let _object_one = rt::guard(object_one);
        GCedWithDynamicName::SetValue(
            BasicPersistent::<GCedWithDynamicName, StrongPersistentPolicy>::op_arrow(object_one),
            1,
        );
        rt::local!(static_name, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            static_name,
            HeapObjectHeader::GetName(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(BasicPersistent::<
                GCedWithDynamicName,
                StrongPersistentPolicy,
            >::internal_Get_const_4bcfd(
                object_one
            )
                as *mut rt::c_void))
            .value,
            rt::zeroed!(allocator<i8>),
        );
        let _static_name = rt::guard(static_name);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, basic_string<i8>);
                EqHelper::Compare_string_string(
                    &raw mut gtest_ar,
                    c"static_name".as_ptr(),
                    c"std::string(\"static name\")".as_ptr(),
                    static_name,
                    {
                        <basic_string<i8>>::ctor_0(t_1.p(), c"static name".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1200,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_10, [basic_string<i8>; 3]);
                rt::temp!(t_9, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_9.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_11 = t_10.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_11,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_11.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_11.add(2),
                                c"dynamic name 0".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_10.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_9.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1203,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_15.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, \"dynamic name 0\"})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_17, [basic_string<i8>; 3]);
                rt::temp!(t_16, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_16.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_18 = t_17.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_18,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_18.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_18.add(2),
                                c"dynamic name 1".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_17.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_16.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, basic_string<i8>);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1206,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_22.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, \"dynamic name 1\"})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_24, [basic_string<i8>; 3]);
                rt::temp!(t_23, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_23.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_25 = t_24.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_25,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_25.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_25.add(2),
                                c"static name".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_24.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_23.live(), false)),
                    expected_result: false,
                }
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1208,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_29.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, \"static name\"})".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_DynamicName_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_DynamicName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_DynamicName_Test_test_info_() {
    *UnifiedHeapSnapshotTest_DynamicName_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b15a);
            <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DynamicName".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_UnifiedHeapSnapshotTest(),
                SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                    1188,
                ),
                SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                    1188,
                ),
                unique_ptr_b15a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_DynamicName_Test>>(
                        TestFactoryImpl::<UnifiedHeapSnapshotTest_DynamicName_Test>::internal_new_60496(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl UnifiedHeapSnapshotTest_DynamicName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalData {
    pub _empty: u8,
}

pub static ExternalData_kExpectedName: rt::Const<[i8; 50]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::ExternalData"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalDataWithJSRef {
    pub wrapper_: TracedReference<Object>,
}

impl ExternalDataWithJSRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { wrapper_: TracedReference::<Object>::new() } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_172::<Object>(v, &raw const (*this).wrapper_);
    }

    #[inline]
    pub unsafe fn SetWrapper(this: *mut Self, isolate: *mut Isolate, wrapper: Local<Object>) {
        TracedReference::<Object>::v8_Reset_Isolate_ptr_T_358_bf12d(
            &raw mut (*this).wrapper_,
            isolate,
            &raw const wrapper,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCppHeapExternalJSRef {
    pub v8_cpp_heap_external_: TracedReference<CppHeapExternal>,
}

impl GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { v8_cpp_heap_external_: TracedReference::<CppHeapExternal>::new() } }
}

pub static GCedWithCppHeapExternalJSRef_kExpectedName: rt::Const<[i8; 66]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::GCedWithCppHeapExternalJSRef"));

impl GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_172::<CppHeapExternal>(v, &raw const (*this).v8_cpp_heap_external_);
    }

    #[inline]
    pub unsafe fn SetCppHeapExternal(this: *mut Self, isolate: *mut Isolate, object: Local<CppHeapExternal>) {
        TracedReference::<CppHeapExternal>::v8_Reset_Isolate_ptr_T_358_bf12d(
            &raw mut (*this).v8_cpp_heap_external_,
            isolate,
            &raw const object,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_CppHeapExternal_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_CppHeapExternal_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_CppHeapExternal_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_CppHeapExternal_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_CppHeapExternal_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_CppHeapExternal_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_CppHeapExternal_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapSnapshotTest_CppHeapExternal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_CppHeapExternal_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_CppHeapExternal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_CppHeapExternal_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_CppHeapExternal_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_CppHeapExternal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_CppHeapExternal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_CppHeapExternal_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let cpp_object = MakeGarbageCollected_ExternalData(
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
        );
        let mut cpp_heap_external = Global::<CppHeapExternal>::new_Isolate_ptr_T_367(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            CppHeapExternal::New::<ExternalData>(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                cpp_object,
                kTagForTesting,
            ),
        );
        let _cpp_heap_external = rt::guard(&raw mut cpp_heap_external);
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kNoHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1262,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 4]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                c"(Global handles)".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(2),
                                c"system / CppHeapExternal".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(3),
                                GetExpectedName_ExternalData(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 4,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1266,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, \"(Global handles)\", \"system / CppHeapExternal\", GetExpectedName<ExternalData>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_CppHeapExternal_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_CppHeapExternal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_CppHeapExternal_Test_test_info_() {
    *UnifiedHeapSnapshotTest_CppHeapExternal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec6f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CppHeapExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1253,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1253,
            ),
            unique_ptr_ec6f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_CppHeapExternal_Test>>(
                    TestFactoryImpl::<UnifiedHeapSnapshotTest_CppHeapExternal_Test>::internal_new_e02bc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_CppHeapExternal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_JSApiWrapperObject_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_JSApiWrapperObject_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_JSApiWrapperObject_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_JSApiWrapperObject_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_JSApiWrapperObject_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_JSApiWrapperObject_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_JSApiWrapperObject_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapSnapshotTest_JSApiWrapperObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_JSApiWrapperObject_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_JSApiWrapperObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_JSApiWrapperObject_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_JSApiWrapperObject_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_JSApiWrapperObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_JSApiWrapperObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_JSApiWrapperObject_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let cpp_object = MakeGarbageCollected_ExternalData(
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
        );
        let mut wrapper = Global::<Object>::new_Isolate_ptr_T_367(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            WrapperHelper::CreateWrapper(
                WithContextMixin::<TestWithHeapInternals>::v8_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(
                    this as *const WithContextMixin<TestWithHeapInternals>,
                ),
                cpp_object as *mut rt::c_void,
                c"MyJSApiWrapper".as_ptr(),
            ),
        );
        let _wrapper = rt::guard(&raw mut wrapper);
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kNoHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1278,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 4]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                c"(Global handles)".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(2),
                                c"MyJSApiWrapper".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(3),
                                GetExpectedName_ExternalData(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 4,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), true)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1283,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath(*snapshot, {kExpectedGCRootsName, \"(Global handles)\", \"MyJSApiWrapper\", GetExpectedName<ExternalData>()}, true)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
        let id = HeapProfiler::GetObjectId_Local_Value(
            Isolate::GetHeapProfiler(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
            Local::<Value>::new_T_373::<Object>(PersistentBase::<Object>::Get(
                &raw const wrapper.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            )),
        );
        let wrapper_entry =
            crate::src::profiler::heap_snapshot_generator::HeapSnapshot::GetEntryById_const(heap_snapshot, id);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"wrapper_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const wrapper_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"MyJSApiWrapper\"".as_ptr(),
                c"wrapper_entry->name()".as_ptr(),
                c"MyJSApiWrapper".as_ptr(),
                HeapEntry::name(wrapper_entry),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        let edge = GetNamedEdge(wrapper_entry, c"cppgc_object".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_168_14993::<HeapGraphEdge>(edge),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1294,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"edge".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"edge->to()->name()".as_ptr(),
                c"GetExpectedName<ExternalData>()".as_ptr(),
                HeapEntry::name(HeapGraphEdge::to(edge)),
                GetExpectedName_ExternalData(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1295,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_JSApiWrapperObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_JSApiWrapperObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_JSApiWrapperObject_Test_test_info_() {
    *UnifiedHeapSnapshotTest_JSApiWrapperObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3201_33201);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSApiWrapperObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1269,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1269,
            ),
            __Cr_unique_ptr_3201_33201::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_JSApiWrapperObject_Test>>(
                    TestFactoryImpl::<UnifiedHeapSnapshotTest_JSApiWrapperObject_Test>::internal_new_176e6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_JSApiWrapperObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(cpp_object, BasicPersistent<ExternalDataWithJSRef, StrongPersistentPolicy>);
        BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::ctor_ExternalDataWithJSRef_ptr(
            cpp_object,
            MakeGarbageCollected_ExternalDataWithJSRef(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_be909.p() }),
        );
        let _cpp_object = rt::guard(cpp_object);
        let mut wrapper = Global::<Object>::new_Isolate_ptr_T_367(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            WrapperHelper::CreateWrapper(
                WithContextMixin::<TestWithHeapInternals>::v8_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(
                    this as *const WithContextMixin<TestWithHeapInternals>,
                ),
                BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::internal_Get_const_4bcfd(cpp_object)
                    as *mut rt::c_void,
                c"MergedJSApiWrapper".as_ptr(),
            ),
        );
        let _wrapper = rt::guard(&raw mut wrapper);
        ExternalDataWithJSRef::SetWrapper(
            BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::op_arrow(cpp_object),
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            PersistentBase::<Object>::Get(
                &raw const wrapper.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            ),
        );
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&PersistentBase::<Object>::Get(
                &raw const wrapper.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            )),
            WithContextMixin::<TestWithHeapInternals>::v8_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(
                this as *const WithContextMixin<TestWithHeapInternals>,
            ),
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                c"link".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            Local::<Value>::new_T_373::<Object>(Object::New(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            )),
        ));
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kNoHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1313,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
        let wrapper_id = HeapProfiler::GetObjectId_Local_Value(
            Isolate::GetHeapProfiler(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
            Local::<Value>::new_T_373::<Object>(PersistentBase::<Object>::Get(
                &raw const wrapper.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            )),
        );
        let wrapper_entry =
            crate::src::profiler::heap_snapshot_generator::HeapSnapshot::GetEntryById_const(heap_snapshot, wrapper_id);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"wrapper_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const wrapper_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasNamedEdge(wrapper_entry, c"cppgc_object".as_ptr())),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1321,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*wrapper_entry, \"cppgc_object\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasNamedEdge(wrapper_entry, c"link".as_ptr())),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1322,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*wrapper_entry, \"link\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test_test_info_() {
    *UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f2be_4f2be);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeNodeDoesNotHaveCppgcObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1298,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1298,
            ),
            __Cr_unique_ptr_f2be_4f2be::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test,
                >::internal_new_4fdb9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_MergeNodeDoesNotHaveCppgcObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(cpp_object, BasicPersistent<ExternalDataWithJSRef, StrongPersistentPolicy>);
        BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::ctor_ExternalDataWithJSRef_ptr(
            cpp_object,
            MakeGarbageCollected_ExternalDataWithJSRef(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_902e7.p() }),
        );
        let _cpp_object = rt::guard(cpp_object);
        let mut merged_wrapper = Global::<Object>::new_Isolate_ptr_T_367(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            WrapperHelper::CreateWrapper(
                WithContextMixin::<TestWithHeapInternals>::v8_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(
                    this as *const WithContextMixin<TestWithHeapInternals>,
                ),
                BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::internal_Get_const_4bcfd(cpp_object)
                    as *mut rt::c_void,
                c"MergedJSApiWrapper".as_ptr(),
            ),
        );
        let _merged_wrapper = rt::guard(&raw mut merged_wrapper);
        let mut non_merged_wrapper = Global::<Object>::new_Isolate_ptr_T_367(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            WrapperHelper::CreateWrapper(
                WithContextMixin::<TestWithHeapInternals>::v8_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(
                    this as *const WithContextMixin<TestWithHeapInternals>,
                ),
                BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::internal_Get_const_4bcfd(cpp_object)
                    as *mut rt::c_void,
                c"NonMergedJSApiWrapper".as_ptr(),
            ),
        );
        let _non_merged_wrapper = rt::guard(&raw mut non_merged_wrapper);
        ExternalDataWithJSRef::SetWrapper(
            BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::op_arrow(cpp_object),
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            PersistentBase::<Object>::Get(
                &raw const merged_wrapper.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            ),
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kNoHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1338,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let heap_snapshot = snapshot as *mut crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
        let merged_wrapper_entry = GetEntryFor_Tagged_HeapObject(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            heap_snapshot,
            Utils::OpenDirectHandle_Object_ptr(
                Local::<Object>::op_deref(&PersistentBase::<Object>::Get(
                    &raw const merged_wrapper.base,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                )),
                false,
            )
            .internal_op_deref_const_6bcd5()
            .base,
        );
        let non_merged_wrapper_entry = GetEntryFor_Tagged_HeapObject(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            heap_snapshot,
            Utils::OpenDirectHandle_Object_ptr(
                Local::<Object>::op_deref(&PersistentBase::<Object>::Get(
                    &raw const non_merged_wrapper.base,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                )),
                false,
            )
            .internal_op_deref_const_6bcd5()
            .base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"merged_wrapper_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const merged_wrapper_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1348,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"non_merged_wrapper_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const non_merged_wrapper_entry,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasNamedEdge(
                    merged_wrapper_entry,
                    c"cppgc_object".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1351,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*merged_wrapper_entry, \"cppgc_object\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        // Multiple JS objects may point to the same cppgc object, e.g. with
        // non-main-world wrapper pairs. The main world will be a proper merged
        // wrapper pair but non-main world wrapper (those that lack the direct back
        // reference from cppgc) should point to the merged node.
        let edge = GetNamedEdge(non_merged_wrapper_entry, c"cppgc_object".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const edge,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_1ea39::<HeapEntry>(
                &raw mut gtest_ar,
                c"merged_wrapper_entry".as_ptr(),
                c"edge->to()".as_ptr(),
                &raw const merged_wrapper_entry,
                &HeapGraphEdge::to(edge),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1359,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test_test_info_() {
    *UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8212);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonMergedWrapperPointsToMergedNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1325,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1325,
            ),
            unique_ptr_8212::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test,
                >::internal_new_c2a47());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_NonMergedWrapperPointsToMergedNode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut cpp_object: *mut ExternalDataWithJSRef = std::ptr::null_mut::<ExternalDataWithJSRef>();
        rt::store_volatile(
            &raw mut cpp_object,
            MakeGarbageCollected_ExternalDataWithJSRef(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
        );
        let mut wrapper = Global::<Object>::new_Isolate_ptr_T_367(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            WrapperHelper::CreateWrapper(
                WithContextMixin::<TestWithHeapInternals>::v8_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(
                    this as *const WithContextMixin<TestWithHeapInternals>,
                ),
                rt::load_volatile::<*mut ExternalDataWithJSRef>(&raw mut cpp_object) as *mut rt::c_void,
                c"MergedStackJSApiWrapper".as_ptr(),
            ),
        );
        let _wrapper = rt::guard(&raw mut wrapper);
        ExternalDataWithJSRef::SetWrapper(
            rt::load_volatile::<*mut ExternalDataWithJSRef>(&raw mut cpp_object),
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            PersistentBase::<Object>::Get(
                &raw const wrapper.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            ),
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1372,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let heap_snapshot = snapshot as *mut crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
        let wrapper_entry = GetEntryFor_Tagged_HeapObject(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            heap_snapshot,
            Utils::OpenDirectHandle_Object_ptr(
                Local::<Object>::op_deref(&PersistentBase::<Object>::Get(
                    &raw const wrapper.base,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                )),
                false,
            )
            .internal_op_deref_const_6bcd5()
            .base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"wrapper_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const wrapper_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasNamedEdge(wrapper_entry, c"cppgc_object".as_ptr())),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1381,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*wrapper_entry, \"cppgc_object\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        // Stack iteration already knows about wrappers, so reaching the cppgc object
        // from the stack must retain the merged wrapper entry.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsRetainedByCppStackRoot(heap_snapshot, wrapper_entry)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1384,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsRetainedByCppStackRoot(heap_snapshot, *wrapper_entry)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test_test_info_() {
    *UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2819);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergedNodeRetainedByCppStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1362,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1362,
            ),
            unique_ptr_2819::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test,
                >::internal_new_429e5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_MergedNodeRetainedByCppStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(root, BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>);
        BasicPersistent::<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>::internal_ctor_GCedWithCppHeapExternalJSRef_ptr_SourceLocation_26fe5(root, MakeGarbageCollected_GCedWithCppHeapExternalJSRef(WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>)), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_391da.p() }));
        let _root = rt::guard(root);
        GCedWithCppHeapExternalJSRef::SetCppHeapExternal(
            BasicPersistent::<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>::op_arrow(root),
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            CppHeapExternal::New::<ExternalData>(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                MakeGarbageCollected_ExternalData(
                    WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                        this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                    ),
                ),
                kTagForTesting,
            ),
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kNoHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1399,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_6, [basic_string<i8>; 5]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_7 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_7,
                                kExpectedGCRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(2),
                                GetExpectedName_GCedWithCppHeapExternalJSRef(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(3),
                                c"system / CppHeapExternal".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_7.add(4),
                                GetExpectedName_ExternalData(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size_: 5,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(snapshot, t_5.live(), false)),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1404,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<GCedWithCppHeapExternalJSRef>(), \"system / CppHeapExternal\", GetExpectedName<ExternalData>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test_test_info_() {
    *UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1829);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CppHeapExternalTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1387,
            ),
            SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1387,
            ),
            unique_ptr_1829::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test,
                >::internal_new_bc3a0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_CppHeapExternalTracedReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithWeakMember {
    pub base: NameProvider,
    pub weak_member: BasicMember_GCed_4522,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithWeakMember_vtable {
    pub destroy: unsafe fn(*mut GCedWithWeakMember),
    pub delete: unsafe fn(*mut GCedWithWeakMember),
    pub GetHumanReadableName: unsafe fn(*const GCedWithWeakMember) -> *const i8,
}

pub static GCedWithWeakMember_VTABLE: rt::Const<(rt::VTable<GCedWithWeakMember_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCedWithWeakMember_vtable {
            destroy: GCedWithWeakMember::dtor,
            delete: |p0| unsafe {
                GCedWithWeakMember::dtor(p0);
                GarbageCollected::<GCedWithWeakMember>::op_delete(p0 as *mut rt::c_void);
            },
            GetHumanReadableName: GCedWithWeakMember::GetHumanReadableName,
        },
    },));

impl GCedWithWeakMember {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameProvider::dtor(this as *mut NameProvider); }

    #[inline]
    pub unsafe fn new(allocation_handle: AllocationHandle) -> Self {
        let mut this = Self { base: NameProvider::new(), weak_member: BasicMember_GCed_4522::internal_new_0c6a5() };
        this.base.vptr = &raw const GCedWithWeakMember_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_GCed_BasicMember_GCed_4522_ref(v, &raw const (*this).weak_member);
    }

    #[inline]
    pub unsafe fn GetHumanReadableName(this: *const Self) -> *const i8 { c"GCedWithWeakMember".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_WeakMember_Test {
    pub base: UnifiedHeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapSnapshotTest_WeakMember_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapSnapshotTest_WeakMember_Test),
    pub delete: unsafe fn(*mut UnifiedHeapSnapshotTest_WeakMember_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapSnapshotTest_WeakMember_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapSnapshotTest_WeakMember_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapSnapshotTest_WeakMember_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapSnapshotTest_WeakMember_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapSnapshotTest_WeakMember_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapSnapshotTest_WeakMember_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapSnapshotTest_WeakMember_Test_vtable {
        destroy: UnifiedHeapSnapshotTest_WeakMember_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapSnapshotTest_WeakMember_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapSnapshotTest_WeakMember_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapSnapshotTest_WeakMember_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, BasicPersistent<GCedWithWeakMember, StrongPersistentPolicy>);
        BasicPersistent::<GCedWithWeakMember, StrongPersistentPolicy>::ctor_GCedWithWeakMember_ptr(
            holder,
            MakeGarbageCollected_46b8(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ab51a.p() }),
        );
        let _holder = rt::guard(holder);
        rt::local!(target, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_1c99a(
            target,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(WithUnifiedHeap::<
                WithContextMixin<TestWithHeapInternals>,
            >::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5c94a.p() }),
        );
        let _target = rt::guard(target);
        BasicMember_GCed_4522::internal_op_assign_T_b2b1d(
            &raw mut (*BasicPersistent::<GCedWithWeakMember, StrongPersistentPolicy>::op_arrow(holder)).weak_member,
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_Get_const_4bcfd(target),
        );
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kMayContainHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsValidSnapshot(snapshot, 3)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        1433,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsValidSnapshot(snapshot)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let heap_snapshot = snapshot as *mut crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
        let holder_entry = GetEntryFor_T::<GCedWithWeakMember>(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            heap_snapshot,
            BasicPersistent::<GCedWithWeakMember, StrongPersistentPolicy>::internal_Get_const_4bcfd(holder),
        );
        let target_entry = GetEntryFor_T::<GCed>(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            heap_snapshot,
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_Get_const_4bcfd(target),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"holder_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const holder_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"target_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const target_entry,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1444,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        let edge = GetNamedEdge(holder_entry, c"1".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const edge,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1447,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kWeak".as_ptr(),
                c"edge->type()".as_ptr(),
                &HeapGraphEdge::kWeak,
                &HeapGraphEdge::type_(edge),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1448,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_1ea39::<HeapEntry>(
                &raw mut gtest_ar,
                c"target_entry".as_ptr(),
                c"edge->to()".as_ptr(),
                &raw const target_entry,
                &HeapGraphEdge::to(edge),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                        1449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapSnapshotTest::ctor(this as *mut UnifiedHeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapSnapshotTest_WeakMember_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapSnapshotTest_WeakMember_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapSnapshotTest_WeakMember_Test_test_info_() {
    *UnifiedHeapSnapshotTest_WeakMember_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f850);
            <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WeakMember".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_UnifiedHeapSnapshotTest(),
                SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                    1423,
                ),
                SuiteApiResolver::<UnifiedHeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                    1423,
                ),
                unique_ptr_f850::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapSnapshotTest_WeakMember_Test>>(
                        TestFactoryImpl::<UnifiedHeapSnapshotTest_WeakMember_Test>::internal_new_eb94c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl UnifiedHeapSnapshotTest_WeakMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}
