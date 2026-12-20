// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc

use crate::imports::{stderr, strcmp};
use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::name_provider::{NameProvider, NameProvider_kHiddenName, NameProvider_vtable};
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_CppHeapExternal, Local_Data, Local_Object, Local_Value,
    MaybeLocal_ObjectTemplate, MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global_Object, PersistentBase_Object};
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_profiler::{
    EmbedderGraph_Node_Detachedness, HeapProfiler, HeapProfiler_HeapSnapshotMode, HeapProfiler_HeapSnapshotOptions,
    HeapSnapshot, embedder_graph_node_detachedness, heap_profiler_heap_snapshot_mode, heap_profiler_numerics_mode,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{BasicTracedReference_Object, TracedReference_Object};
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::source_location::source_location;
use crate::lib::sstream::stringstream;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_3740, op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::copies::lib::__optional::optional::__Cr_optional_Type_c62f1;
use crate::src::copies::lib::__vector::vector::{vector_Local_Value, vector_u32, vector_unique_ptr_CustomSpaceBase};
use crate::src::copies::lib::deque::{
    __deque_iterator_HeapEntry_feb1, deque_HeapEntry, deque_HeapGraphEdge, op_eq___deque_iterator_HeapEntry_feb1_ref,
};
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap, gc_flag};
use crate::src::init::v8::V8;
use crate::src::objects::heap_object::HeapObject;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge};
use crate::src::sandbox::cppheap_pointer_tag::kTagForTesting;
use crate::test_::shared::copies::lib::__vector::vector::vector_HeapEntry_ptr;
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
use crate::test_::unittests::copies::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent_GCed_74bc;
use crate::test_::unittests::copies::include::cppgc::custom_space::cppgc_CustomSpace_CompactableCustomSpace_af143;
use crate::test_::unittests::copies::include::cppgc::garbage_collected::{
    GarbageCollected_BaseWithoutName, GarbageCollected_CompactableGCed, GarbageCollected_GCedWithDynamicName,
    GarbageCollected_GCedWithWeakMember, GarbageCollected_WrappedContext,
};
use crate::test_::unittests::copies::include::cppgc::member::{
    BasicMember_6146, BasicMember_BaseWithoutName_a71d, BasicMember_CompactableGCed_056e,
    BasicMember_EphemeronKey_9bf4, BasicMember_EphemeronValue_a9bb, BasicMember_GCed_4522,
};
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_0f8f, BasicPersistent_397c, BasicPersistent_4efd, BasicPersistent_60cd, BasicPersistent_9d2d,
    BasicPersistent_9dcb, BasicPersistent_BaseWithoutName_a2f0, BasicPersistent_CompactableGCed_4370,
    BasicPersistent_GCedWithJSRef_5612, BasicPersistent_WrappedContext_97fb,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d,
};
use crate::test_::unittests::copies::include::cppgc::visitor::EphemeronPair_EphemeronKey_EphemeronValue;
use crate::test_::unittests::copies::include::v8_persistent_handle::Global_CppHeapExternal;
use crate::test_::unittests::copies::include::v8_traced_handle::{TracedReference_Context, TracedReference_CppHeapExternal};
use crate::test_::unittests::copies::lib::__hash_table::op_eq___hash_const_iterator_6a76_ref;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_2492_712_f2492, __Cr_make_unique_CompactableCustomSpace_0_712_f04c4,
    __Cr_make_unique_fb3e_712_8fb3e, __Cr_unique_ptr_1398_f9e2ec84a4451398, __Cr_unique_ptr_3040_73040,
    __Cr_unique_ptr_3201_33201, __Cr_unique_ptr_402a_2402a, __Cr_unique_ptr_94cd_b94cd, __Cr_unique_ptr_a140_fa140,
    __Cr_unique_ptr_a67d_aa67d, __Cr_unique_ptr_f2be_4f2be, make_unique_0e28, make_unique_1517, make_unique_2c1f,
    make_unique_37ec, make_unique_4901, make_unique_4a60, make_unique_58ec, make_unique_5f21, make_unique_5f98,
    make_unique_6e62, make_unique_74f6, make_unique_816e, make_unique_8a6d, make_unique_8c0e, make_unique_915a,
    make_unique_94e2, make_unique_978a, make_unique_a860, make_unique_aa30, make_unique_aec7, make_unique_b0a3,
    make_unique_d083, make_unique_da5c, make_unique_e57d, make_unique_f019, make_unique_f33a, make_unique_f4b2,
    make_unique_f7ff, make_unique_fc5b, unique_ptr_15cf, unique_ptr_1829, unique_ptr_1e9c, unique_ptr_2819,
    unique_ptr_3a41, unique_ptr_46ad, unique_ptr_511c, unique_ptr_53a7, unique_ptr_5b6c, unique_ptr_5dc7,
    unique_ptr_6221, unique_ptr_7945, unique_ptr_7fb3, unique_ptr_8212, unique_ptr_950c, unique_ptr_97a1,
    unique_ptr_a24a, unique_ptr_b017, unique_ptr_b15a, unique_ptr_d45b, unique_ptr_ec6f, unique_ptr_f115,
    unique_ptr_f850,
};
use crate::test_::unittests::copies::lib::__vector::swap::swap_HeapEntry_ptr_ec2d;
use crate::test_::unittests::copies::lib::__vector::vector::vector_c9e5;
use crate::test_::unittests::copies::lib::array::array_100a;
use crate::test_::unittests::copies::lib::deque::{
    __deque_iterator_HeapGraphEdge_df9b, op_eq___deque_iterator_HeapGraphEdge_df9b_ref,
};
use crate::test_::unittests::copies::lib::initializer_list::initializer_list_HeapEntry_ptr;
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
use crate::test_::unittests::copies::lib::unordered_set::unordered_set_const_HeapEntry_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_mutrtcvoid_033a, CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr, CmpHelperNE_void_ptr_CompactableGCed_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_UnifiedHeapSnapshotTest, GetTypeId_df4b, SuiteApiResolver_UnifiedHeapSnapshotTest, SuiteApiResolver_a0fc,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::{UnifiedHeapTest, WithUnifiedHeap_89ff, WrapperHelper};
use crate::test_::unittests::heap::heap_utils::InvokeMajorGC_GCFlag;
use crate::test_::unittests::profiler::heap_snapshot_utils::{
    FindFirstEdgeTo, GetEntryByName, GetEntryFor_EphemeronContainerBacking, GetEntryFor_EphemeronKey,
    GetEntryFor_EphemeronValue, GetEntryFor_GCed, GetEntryFor_GCedWithWeakMember, GetEntryFor_Tagged_HeapObject,
    GetNamedEdge, HasNamedEdge, IsRetainedByCppStackRoot,
};
use crate::test_::unittests::test_utils::{
    IsolateWrapper, TestWithHeapInternalsAndContext, TestWithPlatform, WithInternalIsolateMixin_091f,
    WithInternalIsolateMixin_b23e, WithIsolateMixin_3287, WithIsolateMixin_WithCppHeap_TestWithPlatform,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    CmpHelperSTREQ, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::libc__::src::src::string::to_string_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace {
    pub base: cppgc_CustomSpace_CompactableCustomSpace_af143,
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
                cppgc_CustomSpace_CompactableCustomSpace_af143::GetCustomSpaceIndex(
                    p0 as *const cppgc_CustomSpace_CompactableCustomSpace_af143,
                )
            },
            IsCompactable: |p0| unsafe {
                cppgc_CustomSpace_CompactableCustomSpace_af143::IsCompactable(
                    p0 as *const cppgc_CustomSpace_CompactableCustomSpace_af143,
                )
            },
        },
    },));

impl CompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: cppgc_CustomSpace_CompactableCustomSpace_af143::new() };
        this.base.base.vptr = &raw const CompactableCustomSpace_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        cppgc_CustomSpace_CompactableCustomSpace_af143::dtor(
            this as *mut cppgc_CustomSpace_CompactableCustomSpace_af143,
        );
    }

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
            GarbageCollected_CompactableGCed::op_delete(p0 as *mut rt::c_void);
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
        (*this).object = BasicMember_CompactableGCed_056e::new(std::ptr::null_mut::<rt::c_void>());
        BasicMember_CompactableGCed_056e::op_assign(
            &raw mut (*this).object,
            cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_bd0ca(allocation_handle),
        );
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_CompactableGCed(visitor, &raw const (*this).object);
        Visitor::cppgc_RegisterMovableReference_CompactableGCed_CompactableGCed_ptr_ptr_340_e3cbf(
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
        EphemeronPair_EphemeronKey_EphemeronValue::ctor(
            &raw mut (*this).ephemeron_pairs_.__elems_ as *mut EphemeronPair_EphemeronKey_EphemeronValue,
            std::ptr::null_mut::<EphemeronKey>(),
            std::ptr::null_mut::<EphemeronValue>(),
        );
        EphemeronPair_EphemeronKey_EphemeronValue::ctor(
            (&raw mut (*this).ephemeron_pairs_.__elems_ as *mut EphemeronPair_EphemeronKey_EphemeronValue).add(1),
            std::ptr::null_mut::<EphemeronKey>(),
            std::ptr::null_mut::<EphemeronValue>(),
        );
        EphemeronPair_EphemeronKey_EphemeronValue::ctor(
            (&raw mut (*this).ephemeron_pairs_.__elems_ as *mut EphemeronPair_EphemeronKey_EphemeronValue).add(2),
            std::ptr::null_mut::<EphemeronKey>(),
            std::ptr::null_mut::<EphemeronValue>(),
        );
    }

    #[inline]
    pub unsafe fn SetEphemeronPair(this: *mut Self, index: usize, key: *mut EphemeronKey, value: *mut EphemeronValue) {
        let _cmp = CmpLTImpl_usize_usize(index, Self::kEphemeronCount);
        rt::check!(_cmp, V8_Fatal, c"index < kEphemeronCount");
        BasicMember_EphemeronKey_9bf4::op_assign_EphemeronKey_ptr(
            &raw mut (*array_100a::op_index(&raw mut (*this).ephemeron_pairs_, index)).key,
            key,
        );
        BasicMember_EphemeronValue_a9bb::op_assign_EphemeronValue_ptr(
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
        BasicMember_EphemeronKey_9bf4::Get(
            &raw const (*array_100a::op_index_const(&raw const (*this).ephemeron_pairs_, index)).key,
        )
    }

    #[inline]
    pub unsafe fn value(this: *const Self, index: usize) -> *mut EphemeronValue {
        BasicMember_EphemeronValue_a9bb::Get(
            &raw const (*array_100a::op_index_const(&raw const (*this).ephemeron_pairs_, index)).value,
        )
    }

    #[inline]
    pub unsafe fn ClearCallback(broker: *const LivenessBroker, data: *const rt::c_void) {
        let backing = data as *mut Self;
        let range_1: *mut array_100a = &raw mut (*backing).ephemeron_pairs_;
        for ephemeron_pair in rt::each(array_100a::begin(range_1).__i_, array_100a::end(range_1).__i_) {
            EphemeronPair_EphemeronKey_EphemeronValue::ClearKeyAndValueIfKeyIsDead(ephemeron_pair, broker);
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
        BasicMember_6146::ctor(&raw mut (*this).backing_, backing);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::TraceWeakContainer_EphemeronContainerBacking(
            visitor,
            BasicMember_6146::Get(&raw const (*this).backing_),
            Some(EphemeronContainerBacking::ClearCallback),
            BasicMember_6146::Get(&raw const (*this).backing_) as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn backing(this: *const Self) -> *mut EphemeronContainerBacking {
        BasicMember_6146::Get(&raw const (*this).backing_)
    }

    #[inline]
    pub unsafe fn key(this: *const Self, index: usize) -> *mut EphemeronKey {
        EphemeronContainerBacking::key(BasicMember_6146::op_arrow(&raw const (*this).backing_), index)
    }

    #[inline]
    pub unsafe fn value(this: *const Self, index: usize) -> *mut EphemeronValue {
        EphemeronContainerBacking::value(BasicMember_6146::op_arrow(&raw const (*this).backing_), index)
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
    pub base: UnifiedHeapTest,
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
        UnifiedHeapTest::ctor(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = &raw const UnifiedHeapSnapshotTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapTest::dtor(this as *mut UnifiedHeapTest); }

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
}

pub unsafe fn IsValidSnapshot(snapshot: *const HeapSnapshot, depth: i32) -> bool {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let mut visited = unordered_set_const_HeapEntry_ptr::new();
    let _visited = rt::guard(&raw mut visited);
    let range_1: *const deque_HeapGraphEdge =
        crate::src::profiler::heap_snapshot_generator::HeapSnapshot::edges_const(heap_snapshot);
    let mut begin_1 = deque_HeapGraphEdge::begin_const(range_1);
    let end_1 = deque_HeapGraphEdge::end_const(range_1);
    while !op_eq___deque_iterator_HeapGraphEdge_df9b_ref(begin_1, end_1) {
        let edge: *const HeapGraphEdge = begin_1.op_deref();
        unordered_set_const_HeapEntry_ptr::insert(&raw mut visited, &mut (HeapGraphEdge::to(edge) as *const HeapEntry));
        __deque_iterator_HeapGraphEdge_df9b::op_inc(&raw mut begin_1);
    }
    let mut unretained_entries_count: usize = 0;
    let range_2: *const deque_HeapEntry =
        crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_2 = deque_HeapEntry::begin_const(range_2);
    let end_2 = deque_HeapEntry::end_const(range_2);
    while !op_eq___deque_iterator_HeapEntry_feb1_ref(begin_2, end_2) {
        let entry: *const HeapEntry = begin_2.op_deref();
        if op_eq___hash_const_iterator_6a76_ref(
            unordered_set_const_HeapEntry_ptr::find(&raw mut visited, &{ entry }),
            unordered_set_const_HeapEntry_ptr::end(&raw mut visited),
        ) && HeapEntry::id(entry) != 1
        {
            HeapEntry::Print(entry, c"entry with no retainer".as_ptr(), rt::EMPTY.as_ptr(), depth, 0);
            unretained_entries_count = unretained_entries_count.wrapping_add(1);
        }
        __deque_iterator_HeapEntry_feb1::op_inc(&raw mut begin_2);
    }
    unretained_entries_count == 0
}

// Returns the IDs of all entries in the snapshot with the given name.
pub unsafe fn GetIds(ret: *mut vector_u32, snapshot: *const HeapSnapshot, name: *mut string) {
    let heap_snapshot: *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot =
        snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    *ret = vector_u32::new();
    let _result = rt::guard(ret);
    let range_1: *const deque_HeapEntry =
        crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = deque_HeapEntry::begin_const(range_1);
    let end_1 = deque_HeapEntry::end_const(range_1);
    while !op_eq___deque_iterator_HeapEntry_feb1_ref(begin_1, end_1) {
        let entry: *const HeapEntry = begin_1.op_deref();
        if op_eq_i8_char_traits_i8_allocator_i8(name, HeapEntry::name(entry)) {
            vector_u32::__Cr_push_back_u32_ref_6578c(ret, &mut HeapEntry::id(entry));
        }
        __deque_iterator_HeapEntry_feb1::op_inc(&raw mut begin_1);
    }
    _result.forget();
}

pub unsafe fn ContainsRetainingPath(
    snapshot: *const HeapSnapshot,
    retaining_path: *mut vector_string,
    debug_retaining_path: bool,
) -> bool {
    let heap_snapshot: *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot =
        snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let mut haystack = rt::room!(vector_HeapEntry_ptr);
    vector_HeapEntry_ptr::ctor(
        &raw mut haystack,
        initializer_list_HeapEntry_ptr {
            __begin_: &[crate::src::profiler::heap_snapshot_generator::HeapSnapshot::root(heap_snapshot)]
                as *const [*mut HeapEntry; 1] as *const *mut HeapEntry,
            __size_: 1,
        },
    );
    let _haystack = rt::guard(&raw mut haystack);
    let mut i: usize = 0;
    while i < vector_string::__Cr_size_const_b1cb9(retaining_path) {
        {
            let needle: *const string = vector_string::__Cr_op_index_usize_const_b1690(retaining_path, i);
            let mut new_haystack = vector_HeapEntry_ptr::new();
            let _new_haystack = rt::guard(&raw mut new_haystack);
            for parent in rt::values(
                vector_HeapEntry_ptr::begin(&raw mut haystack).__i_,
                vector_HeapEntry_ptr::end(&raw mut haystack).__i_,
            ) {
                let mut j: i32 = 0;
                while j < HeapEntry::children_count(parent) {
                    let child = HeapGraphEdge::to(HeapEntry::child(parent, j));
                    if 0 == strcmp(HeapEntry::name(child), string::c_str(needle)) {
                        vector_HeapEntry_ptr::push_back(&raw mut new_haystack, &raw const child);
                    }
                    j = j.wrapping_add(1);
                }
            }
            if vector_HeapEntry_ptr::empty(&raw const new_haystack) {
                if debug_retaining_path {
                    rt::fprintf(
                        *stderr.p(),
                        c"#\n# Could not find object with name '%s'\n#\n# Path:\n".as_ptr(),
                        rt::va!(string::c_str(needle)),
                    );
                    let mut j: usize = 0;
                    while j < vector_string::__Cr_size_const_b1cb9(retaining_path) {
                        rt::fprintf(
                            *stderr.p(),
                            c"# - '%s'%s\n".as_ptr(),
                            rt::va!(
                                string::c_str(vector_string::__Cr_op_index_usize_const_b1690(retaining_path, j)),
                                if i == j { c"\t<--- not found".as_ptr() } else { rt::EMPTY.as_ptr() }
                            ),
                        );
                        j = j.wrapping_add(1);
                    }
                    rt::fprintf(*stderr.p(), c"#\n".as_ptr(), rt::va!());
                }
                return false;
            }
            swap_HeapEntry_ptr_ec2d(&raw mut haystack, &raw mut new_haystack);
        }
        i = i.wrapping_add(1);
    }
    true
}

pub unsafe fn CreateEphemeronContainer(
    keys: *mut vector_c9e5,
    allocation_handle: *mut AllocationHandle,
) -> *mut EphemeronContainer {
    let mut backing = MakeGarbageCollected_EphemeronContainerBacking(allocation_handle);
    vector_c9e5::reserve(keys, EphemeronContainerBacking::kEphemeronCount);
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
            next: BasicMember_BaseWithoutName_a71d::new(),
            next2: BasicMember_BaseWithoutName_a71d::new(),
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
                GarbageCollected_BaseWithoutName::op_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: NameProvider_vtable {
            destroy: |p0| unsafe { GCed::dtor((p0 as *mut u8).sub(16) as *mut GCed) },
            delete: |p0| unsafe {
                GCed::dtor((p0 as *mut u8).sub(16) as *mut GCed);
                GarbageCollected_BaseWithoutName::op_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            GetHumanReadableName: |p0| unsafe { GCed::GetHumanReadableName((p0 as *const u8).sub(16) as *const GCed) },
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
    let range_1: *const deque_HeapEntry =
        crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = deque_HeapEntry::begin_const(range_1);
    let end_1 = deque_HeapEntry::end_const(range_1);
    while !op_eq___deque_iterator_HeapEntry_feb1_ref(begin_1, end_1) {
        let entry: *const HeapEntry = begin_1.op_deref();
        if strcmp(HeapEntry::name(entry), name) == 0 {
            UnifiedHeapSnapshotTest_NoTriggerForStandAloneTracedReference_Test_TestBody_Lambda::call(
                &raw const callback,
                entry,
            );
        }
        __deque_iterator_HeapEntry_feb1::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_2f0c0(
    snapshot: *const HeapSnapshot,
    name: *const i8,
    callback: UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_TestBody_Lambda,
) {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let range_1: *const deque_HeapEntry =
        crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = deque_HeapEntry::begin_const(range_1);
    let end_1 = deque_HeapEntry::end_const(range_1);
    while !op_eq___deque_iterator_HeapEntry_feb1_ref(begin_1, end_1) {
        let entry: *const HeapEntry = begin_1.op_deref();
        if strcmp(HeapEntry::name(entry), name) == 0 {
            UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingAttached_Test_TestBody_Lambda::call(
                &raw const callback,
                entry,
            );
        }
        __deque_iterator_HeapEntry_feb1::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_0d170(
    snapshot: *const HeapSnapshot,
    name: *const i8,
    callback: UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_TestBody_Lambda,
) {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let range_1: *const deque_HeapEntry =
        crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = deque_HeapEntry::begin_const(range_1);
    let end_1 = deque_HeapEntry::end_const(range_1);
    while !op_eq___deque_iterator_HeapEntry_feb1_ref(begin_1, end_1) {
        let entry: *const HeapEntry = begin_1.op_deref();
        if strcmp(HeapEntry::name(entry), name) == 0 {
            UnifiedHeapSnapshotTest_TriggerDetachednessCallbackSettingDetached_Test_TestBody_Lambda::call(
                &raw const callback,
                entry,
            );
        }
        __deque_iterator_HeapEntry_feb1::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_0da99(
    snapshot: *const HeapSnapshot,
    name: *const i8,
    callback: UnifiedHeapSnapshotTest_WrappedContext_Test_TestBody_Lambda,
) {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let range_1: *const deque_HeapEntry =
        crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = deque_HeapEntry::begin_const(range_1);
    let end_1 = deque_HeapEntry::end_const(range_1);
    while !op_eq___deque_iterator_HeapEntry_feb1_ref(begin_1, end_1) {
        let entry: *const HeapEntry = begin_1.op_deref();
        if strcmp(HeapEntry::name(entry), name) == 0 {
            UnifiedHeapSnapshotTest_WrappedContext_Test_TestBody_Lambda::call(&raw const callback, entry);
        }
        __deque_iterator_HeapEntry_feb1::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn local_ForEachEntryWithName_Lambda_HeapSnapshot_ptr_i8_ptr_Lambda_340_1bb3c(
    snapshot: *const HeapSnapshot,
    name: *const i8,
    callback: CheckSize_Lambda,
) {
    let heap_snapshot = snapshot as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let range_1: *const deque_HeapEntry =
        crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries_const(heap_snapshot);
    let mut begin_1 = deque_HeapEntry::begin_const(range_1);
    let end_1 = deque_HeapEntry::end_const(range_1);
    while !op_eq___deque_iterator_HeapEntry_feb1_ref(begin_1, end_1) {
        let entry: *const HeapEntry = begin_1.op_deref();
        if strcmp(HeapEntry::name(entry), name) == 0 {
            CheckSize_Lambda::call(&raw const callback, entry);
        }
        __deque_iterator_HeapEntry_feb1::op_inc(&raw mut begin_1);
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

pub unsafe fn GetCppSize_BaseWithoutName(object: *mut BaseWithoutName) -> usize {
    HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void))
}

pub unsafe fn GetCppSize_GCed(object: *mut GCed) -> usize {
    HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void))
}

pub unsafe fn GetCppSize_GCedWithJSRef(object: *mut GCedWithJSRef) -> usize {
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        367,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_511c);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptySnapshot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    365,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                365,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                365,
            ),
            unique_ptr_511c::release({
                *t_4.p() = make_unique_8c0e();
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
        let mut gced = rt::room!(internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d);
        internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d::ctor(
            &raw mut gced,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(UnifiedHeapTest::allocation_handle(
                this as *mut UnifiedHeapTest,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ceba8.p() }),
        );
        let _gced = rt::guard(&raw mut gced);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        374,
                        string::to_string_view({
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
                rt::temp!(t_6, [string; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_7.add(2), GetExpectedName_GCed(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        377,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d45b);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainedByCppRoot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    370,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                370,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                370,
            ),
            unique_ptr_d45b::release({
                *t_4.p() = make_unique_8a6d();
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
        let mut gced = rt::room!(internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d);
        internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d::ctor(
            &raw mut gced,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(UnifiedHeapTest::allocation_handle(
                this as *mut UnifiedHeapTest,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a5b32.p() }),
        );
        let _gced = rt::guard(&raw mut gced);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        384,
                        string::to_string_view({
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
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        386,
                        string::to_string_view({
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
        let mut ids1 = rt::room!(vector_u32);
        {
            rt::temp!(t_9, string);
            string::ctor_0(t_9.p(), GetExpectedName_GCed(), rt::zeroed!(allocator_i8));
            GetIds(&raw mut ids1, snapshot1, t_9.live());
        }
        let _ids1 = rt::guard(&raw mut ids1);
        let mut ids2 = rt::room!(vector_u32);
        {
            rt::temp!(t_10, string);
            string::ctor_0(t_10.p(), GetExpectedName_GCed(), rt::zeroed!(allocator_i8));
            GetIds(&raw mut ids2, snapshot2, t_10.live());
        }
        let _ids2 = rt::guard(&raw mut ids2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"ids1.size()".as_ptr(),
                c"size_t{1}".as_ptr(),
                &vector_u32::size(&raw const ids1),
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
                &vector_u32::size(&raw const ids2),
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
                vector_u32::op_index(&raw mut ids1, 0),
                vector_u32::op_index(&raw mut ids2, 0),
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
    *UnifiedHeapSnapshotTest_ConsistentId_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5dc7);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConsistentId".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    380,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                380,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                380,
            ),
            unique_ptr_5dc7::release({
                *t_4.p() = make_unique_f33a();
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
    pub base: TestWithPlatform,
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
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }

    #[inline]
    pub unsafe fn GetCustomSpaces(ret: *mut vector_unique_ptr_CustomSpaceBase) {
        *ret = vector_unique_ptr_CustomSpaceBase::new();
        let _custom_spaces = rt::guard(ret);
        vector_unique_ptr_CustomSpaceBase::emplace_back_8ba5(
            ret,
            &mut rt::scoped(__Cr_make_unique_CompactableCustomSpace_0_712_f04c4()).0,
        );
        _custom_spaces.forget();
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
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
        WithUnifiedHeap_89ff::ctor(this as *mut WithUnifiedHeap_89ff);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapWithCustomSpaceSnapshotTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithUnifiedHeap_89ff::dtor(this as *mut WithUnifiedHeap_89ff); }

    #[inline]
    pub unsafe fn TakeHeapSnapshot(
        this: *mut Self,
        stack_state: EmbedderStackState,
        snapshot_mode: HeapProfiler_HeapSnapshotMode,
    ) -> *const HeapSnapshot {
        let heap_profiler =
            Isolate::GetHeapProfiler(WithIsolateMixin_3287::v8_isolate(this as *const WithIsolateMixin_3287));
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
        let mut no_css = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_css,
            crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin_b23e::isolate(
                this as *const WithInternalIsolateMixin_b23e,
            )),
        );
        let _no_css = rt::guard(&raw mut no_css);
        // Allocate an object that will be thrown away by the GC, so that there's
        // somewhere for the compactor to move stuff to.
        let mut trash = rt::room!(BasicPersistent_CompactableGCed_4370);
        BasicPersistent_CompactableGCed_4370::ctor(
            &raw mut trash,
            cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_bd0ca(
                WithUnifiedHeap_89ff::allocation_handle(this as *mut WithUnifiedHeap_89ff),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9173.p() }),
        );
        let _trash = rt::guard(&raw mut trash);
        // Create the object which we'll actually test.
        let mut gced = rt::room!(BasicPersistent_397c);
        BasicPersistent_397c::ctor(
            &raw mut gced,
            MakeGarbageCollected_edf4(
                WithUnifiedHeap_89ff::allocation_handle(this as *mut WithUnifiedHeap_89ff),
                WithUnifiedHeap_89ff::allocation_handle(this as *mut WithUnifiedHeap_89ff),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1fb97.p() }),
        );
        let _gced = rt::guard(&raw mut gced);
        // Release the persistent reference to the other object.
        BasicPersistent_CompactableGCed_4370::Release(&raw mut trash);
        let original_pointer =
            BasicMember_CompactableGCed_056e::Get(&raw const (*BasicPersistent_397c::op_arrow(&raw const gced)).object)
                as *mut rt::c_void;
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        462,
                        string::to_string_view({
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
            EqHelper::Compare_void_ptr_CompactableGCed_ptr(
                &raw mut gtest_ar,
                c"original_pointer".as_ptr(),
                c"gced->object.Get()".as_ptr(),
                &raw const original_pointer,
                &BasicMember_CompactableGCed_056e::Get(
                    &raw const (*BasicPersistent_397c::op_arrow(&raw const gced)).object,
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
            Heap::cpp_heap(crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin_b23e::isolate(
                this as *const WithInternalIsolateMixin_b23e,
            ))),
        ) as *mut HeapBase));
        InvokeMajorGC_GCFlag(
            WithInternalIsolateMixin_b23e::isolate(this as *const WithInternalIsolateMixin_b23e),
            gc_flag::kReduceMemoryFootprint,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_CompactableGCed_ptr(
                &raw mut gtest_ar,
                c"original_pointer".as_ptr(),
                c"gced->object.Get()".as_ptr(),
                &raw const original_pointer,
                &BasicMember_CompactableGCed_056e::Get(
                    &raw const (*BasicPersistent_397c::op_arrow(&raw const gced)).object,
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
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        476,
                        string::to_string_view({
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
        let mut ids1 = rt::room!(vector_u32);
        {
            rt::temp!(t_15, string);
            string::ctor_0(t_15.p(), GetExpectedName_CompactableGCed(), rt::zeroed!(allocator_i8));
            GetIds(&raw mut ids1, snapshot1, t_15.live());
        }
        let _ids1 = rt::guard(&raw mut ids1);
        let mut ids2 = rt::room!(vector_u32);
        {
            rt::temp!(t_16, string);
            string::ctor_0(t_16.p(), GetExpectedName_CompactableGCed(), rt::zeroed!(allocator_i8));
            GetIds(&raw mut ids2, snapshot2, t_16.live());
        }
        let _ids2 = rt::guard(&raw mut ids2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    vector_u32::size(&raw const ids1) == 1 || vector_u32::size(&raw const ids1) == 2,
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        484,
                        string::to_string_view({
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
        sort___wrap_iter_u32_ptr(vector_u32::begin(&raw mut ids1), vector_u32::end(&raw mut ids1));
        sort___wrap_iter_u32_ptr(vector_u32::begin(&raw mut ids2), vector_u32::end(&raw mut ids2));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_vector_u32_vector_u32(
                &raw mut gtest_ar,
                c"ids1".as_ptr(),
                c"ids2".as_ptr(),
                &raw const ids1,
                &raw const ids2,
            );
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b6c);
        string::ctor_0(t_1.p(), c"UnifiedHeapWithCustomSpaceSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConsistentIdAfterCompaction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    439,
                );
                t_2.live()
            },
            GetTypeId_df4b(),
            SuiteApiResolver_a0fc::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                439,
            ),
            SuiteApiResolver_a0fc::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                439,
            ),
            unique_ptr_5b6c::release({
                *t_4.p() = make_unique_e57d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
        let mut gced = rt::room!(BasicCrossThreadPersistent_GCed_74bc);
        BasicCrossThreadPersistent_GCed_74bc::ctor(
            &raw mut gced,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(UnifiedHeapTest::allocation_handle(
                this as *mut UnifiedHeapTest,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b4e77.p() }),
        );
        let _gced = rt::guard(&raw mut gced);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        494,
                        string::to_string_view({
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
                rt::temp!(t_6, [string; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_7.add(1),
                                kExpectedCppCrossThreadRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_7.add(2), GetExpectedName_GCed(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        497,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_15cf);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainedByCppCrossThreadRoot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_15cf::release({
                *t_4.p() = make_unique_816e();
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
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(UnifiedHeapTest::allocation_handle(
                this as *mut UnifiedHeapTest,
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        504,
                        string::to_string_view({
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
                rt::temp!(t_6, [string; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_7.add(1),
                                kExpectedCppStackRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_7.add(2), GetExpectedName_GCed(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        507,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a24a);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainedByStackRoots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    500,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                500,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                500,
            ),
            unique_ptr_a24a::release({
                *t_4.p() = make_unique_aa30();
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
        let container =
            CreateEphemeronContainer(&raw mut keys, UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest));
        let backing = EphemeronContainer::backing(container);
        // Here we want to clear the vector of Persistents to demonstrate the keys are
        // kept alive just from the backing pointer on the stack.
        vector_c9e5::clear(&raw mut keys);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        524,
                        string::to_string_view({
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
        let backing_entry = GetEntryFor_EphemeronContainerBacking(
            WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
            heap_snapshot,
            backing,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        532,
                        string::to_string_view({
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
        for i in 0..EphemeronContainerBacking::kEphemeronCount {
            let key_entry = GetEntryFor_EphemeronKey(
                WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
                heap_snapshot,
                EphemeronContainer::key(container, i),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
            let value_entry = GetEntryFor_EphemeronValue(
                WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
                heap_snapshot,
                EphemeronContainer::value(container, i),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
                CmpHelperNE_mutrtcvoid_033a(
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
                EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_85f4a(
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
            rt::large!(expected_name, stringstream);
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
                                                        (expected_name as *mut u8).add(16) as *mut ostream,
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
                CmpHelperNE_mutrtcvoid_033a(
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
                EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_85f4a(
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
                    rt::temp!(t_33, string);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            string_view::__Cr_new_i8_ptr_1bb49(HeapGraphEdge::name(key_to_value))
                                .ends_with_string_view(string::to_string_view({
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
                        rt::temp!(t_37, string);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size_: 68,
                            },
                            565,
                            string::to_string_view({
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
                CmpHelperNE_mutrtcvoid_033a(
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
                EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_85f4a(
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
                    rt::temp!(t_44, string);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            string_view::__Cr_new_i8_ptr_1bb49(HeapGraphEdge::name(backing_to_value))
                                .ends_with_string_view(string::to_string_view({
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
                        rt::temp!(t_48, string);
                        rt::temp!(t_47, AssertHelper);
                        Message::ctor(t_45.p());
                        let a_46 = t_45.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_47.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size_: 68,
                            },
                            573,
                            string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7945);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EphemeronContainerReachableFromStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                511,
            ),
            unique_ptr_7945::release({
                *t_4.p() = make_unique_f4b2();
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
        let mut container = rt::room!(BasicPersistent_60cd);
        BasicPersistent_60cd::ctor(
            &raw mut container,
            CreateEphemeronContainer(&raw mut keys, UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a2206.p() }),
        );
        let _container = rt::guard(&raw mut container);
        let snapshot = UnifiedHeapSnapshotTest::TakeHeapSnapshot(
            this as *mut UnifiedHeapSnapshotTest,
            embedder_stack_state::kNoHeapPointers,
            heap_profiler_heap_snapshot_mode::kExposeInternals,
        );
        let heap_snapshot = snapshot as *mut crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_HeapEntry(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"GetEntryByName(heap_snapshot, kExpectedCppStackRootsName)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                GetEntryByName(
                    heap_snapshot,
                    kExpectedCppStackRootsName.p() as *const i8,
                    __Cr_optional_Type_c62f1::new_nullopt_t(nullopt),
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
        let backing_entry = GetEntryFor_EphemeronContainerBacking(
            WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
            heap_snapshot,
            EphemeronContainer::backing(BasicPersistent_60cd::op_arrow(&raw const container)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
        for i in 0..EphemeronContainerBacking::kEphemeronCount {
            let key_entry = GetEntryFor_EphemeronKey(
                WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
                heap_snapshot,
                EphemeronContainer::key(BasicPersistent_60cd::op_arrow(&raw const container), i),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
            let value_entry = GetEntryFor_EphemeronValue(
                WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
                heap_snapshot,
                EphemeronContainer::value(BasicPersistent_60cd::op_arrow(&raw const container), i),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
            rt::large!(expected_name, stringstream);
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
                                                        (expected_name as *mut u8).add(16) as *mut ostream,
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
                CmpHelperNE_mutrtcvoid_033a(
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
                EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_85f4a(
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
                    rt::temp!(t_22, string);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            string_view::__Cr_new_i8_ptr_1bb49(HeapGraphEdge::name(key_to_value))
                                .ends_with_string_view(string::to_string_view({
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
                        rt::temp!(t_26, string);
                        rt::temp!(t_25, AssertHelper);
                        Message::ctor(t_23.p());
                        let a_24 = t_23.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_25.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size_: 68,
                            },
                            617,
                            string::to_string_view({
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
                CmpHelperNE_mutrtcvoid_033a(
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
                EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_85f4a(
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
                    rt::temp!(t_33, string);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            string_view::__Cr_new_i8_ptr_1bb49(HeapGraphEdge::name(backing_to_value))
                                .ends_with_string_view(string::to_string_view({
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
                        rt::temp!(t_37, string);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc"
                                    .as_ptr(),
                                __size_: 68,
                            },
                            625,
                            string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_53a7);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EphemeronContainerNotReachableFromStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                577,
            ),
            unique_ptr_53a7::release({
                *t_4.p() = make_unique_74f6();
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
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let mut traced = rt::room!(TracedReference_Object);
        TracedReference_Object::ctor_Object(
            &raw mut traced,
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        639,
                        string::to_string_view({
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
                rt::temp!(t_6, [string; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_7.add(1),
                                kExpectedCppStackTracedHandlesName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_7.add(2), c"Object".as_ptr(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        642,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3040_73040);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainedByCppStackRootTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    629,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                629,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                629,
            ),
            __Cr_unique_ptr_3040_73040::release({
                *t_4.p() = make_unique_aec7();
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
    pub v8_object_: TracedReference_Object,
}

impl GCedWithTracedReference {
    #[inline]
    pub unsafe fn new() -> Self { Self { v8_object_: TracedReference_Object::new() } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_TracedReference_Object(v, &raw const (*this).v8_object_);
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
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let mut gced: *mut GCedWithTracedReference = std::ptr::null_mut::<GCedWithTracedReference>();
        rt::store_volatile(
            &raw mut gced,
            MakeGarbageCollected_GCedWithTracedReference(UnifiedHeapTest::allocation_handle(
                this as *mut UnifiedHeapTest,
            )),
        );
        TracedReference_Object::Reset_Object(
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        668,
                        string::to_string_view({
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
                rt::temp!(t_6, [string; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_7.add(1),
                                kExpectedCppStackTracedHandlesName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_7.add(2), c"Object".as_ptr(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        671,
                        string::to_string_view({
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
                rt::temp!(t_13, [string; 3]);
                rt::temp!(t_12, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_12.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_14 = t_13.p() as *mut string;
                            string::ctor_0(a_14, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(a_14.add(1), c"(Traced handles)".as_ptr(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_14.add(2), c"Object".as_ptr(), rt::zeroed!(allocator_i8));
                            t_13.live()
                        } as *const string,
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
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        673,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e9c);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoWeakTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    657,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                657,
            ),
            unique_ptr_1e9c::release({
                *t_4.p() = make_unique_94e2();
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
        let mut base_without_name = rt::room!(BasicPersistent_BaseWithoutName_a2f0);
        BasicPersistent_BaseWithoutName_a2f0::ctor(
            &raw mut base_without_name,
            MakeGarbageCollected_BaseWithoutName(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b8f10.p() }),
        );
        let _base_without_name = rt::guard(&raw mut base_without_name);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        680,
                        string::to_string_view({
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
                rt::temp!(t_6, [string; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_7.add(2), GetExpectedName_BaseWithoutName(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        683,
                        string::to_string_view({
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
            GetCppSize_BaseWithoutName(BasicPersistent_BaseWithoutName_a2f0::Get(&raw const base_without_name)),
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a41);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainingUnnamedTypeWithInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    676,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                676,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                676,
            ),
            unique_ptr_3a41::release({
                *t_4.p() = make_unique_37ec();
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
        let mut base_without_name = rt::room!(BasicPersistent_BaseWithoutName_a2f0);
        BasicPersistent_BaseWithoutName_a2f0::ctor(
            &raw mut base_without_name,
            MakeGarbageCollected_BaseWithoutName(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eb8eb.p() }),
        );
        let _base_without_name = rt::guard(&raw mut base_without_name);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        695,
                        string::to_string_view({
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
                rt::temp!(t_6, [string; 3]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_7.add(2), GetExpectedName_BaseWithoutName(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        698,
                        string::to_string_view({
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
            GetCppSize_BaseWithoutName(BasicPersistent_BaseWithoutName_a2f0::Get(&raw const base_without_name)),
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f115);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainingUnnamedTypeWithoutInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    689,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                689,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                689,
            ),
            unique_ptr_f115::release({
                *t_4.p() = make_unique_a860();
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
        let mut base_without_name = rt::room!(BasicPersistent_BaseWithoutName_a2f0);
        BasicPersistent_BaseWithoutName_a2f0::ctor(
            &raw mut base_without_name,
            MakeGarbageCollected_BaseWithoutName(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7ae21.p() }),
        );
        let _base_without_name = rt::guard(&raw mut base_without_name);
        let a_1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(UnifiedHeapTest::allocation_handle(
            this as *mut UnifiedHeapTest,
        )) as *mut BaseWithoutName;
        BasicMember_BaseWithoutName_a71d::op_assign_BaseWithoutName_ptr(
            &raw mut (*BasicPersistent_BaseWithoutName_a2f0::op_arrow(&raw const base_without_name)).next,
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
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        712,
                        string::to_string_view({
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
                rt::temp!(t_7, [string; 4]);
                rt::temp!(t_6, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_6.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_8 = t_7.p() as *mut string;
                            string::ctor_0(a_8, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_8.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_8.add(2), GetExpectedName_BaseWithoutName(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_8.add(3), GetExpectedName_GCed(), rt::zeroed!(allocator_i8));
                            t_7.live()
                        } as *const string,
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
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        716,
                        string::to_string_view({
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
            GetCppSize_BaseWithoutName(BasicPersistent_BaseWithoutName_a2f0::Get(&raw const base_without_name)),
        );
        CheckSize(
            snapshot,
            GetExpectedName_GCed(),
            GetCppSize_BaseWithoutName(BasicMember_BaseWithoutName_a71d::Get(
                &raw const (*BasicPersistent_BaseWithoutName_a2f0::op_arrow(&raw const base_without_name)).next,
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a140_fa140);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainingNamedThroughUnnamed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    704,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                704,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                704,
            ),
            __Cr_unique_ptr_a140_fa140::release({
                *t_4.p() = __Cr_make_unique_2492_712_f2492();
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
        let first =
            MakeGarbageCollected_BaseWithoutName(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest));
        let second =
            MakeGarbageCollected_BaseWithoutName(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest));
        BasicMember_BaseWithoutName_a71d::op_assign_BaseWithoutName_ptr(&raw mut (*first).next, second);
        BasicMember_BaseWithoutName_a71d::op_assign_BaseWithoutName_ptr(
            &raw mut (*BasicMember_BaseWithoutName_a71d::op_arrow(&raw const (*first).next)).next,
            first,
        );
        let third = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(UnifiedHeapTest::allocation_handle(
            this as *mut UnifiedHeapTest,
        ));
        BasicMember_BaseWithoutName_a71d::op_assign_BaseWithoutName_ptr(
            &raw mut (*first).next2,
            third as *mut BaseWithoutName,
        );
        let mut holder = rt::room!(BasicPersistent_BaseWithoutName_a2f0);
        BasicPersistent_BaseWithoutName_a2f0::ctor(
            &raw mut holder,
            second,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_848b7.p() }),
        );
        let _holder = rt::guard(&raw mut holder);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        747,
                        string::to_string_view({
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
                rt::large_temp!(t_6, [string; 5]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_7.add(2), GetExpectedName_BaseWithoutName(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_7.add(3), GetExpectedName_BaseWithoutName(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_7.add(4), GetExpectedName_GCed(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        752,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, GetExpectedName<BaseWithoutName>(), GetExpectedName<BaseWithoutName>(), GetExpectedName<GCed>()})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        CheckSize(snapshot, GetExpectedName_BaseWithoutName(), GetCppSize_BaseWithoutName(first));
        CheckSize(snapshot, GetExpectedName_GCed(), GetCppSize_GCed(third));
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_94cd_b94cd);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PendingCallStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    724,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                724,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                724,
            ),
            __Cr_unique_ptr_94cd_b94cd::release({
                *t_4.p() = make_unique_4a60();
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
        let mut hidden_holder = rt::room!(BasicPersistent_BaseWithoutName_a2f0);
        BasicPersistent_BaseWithoutName_a2f0::ctor(
            &raw mut hidden_holder,
            MakeGarbageCollected_BaseWithoutName(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ae9ce.p() }),
        );
        let _hidden_holder = rt::guard(&raw mut hidden_holder);
        let first =
            MakeGarbageCollected_BaseWithoutName(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest));
        let second =
            MakeGarbageCollected_BaseWithoutName(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest));
        BasicMember_BaseWithoutName_a71d::op_assign_BaseWithoutName_ptr(&raw mut (*first).next, second);
        {
            let mut t_1 = rt::room!(BasicMember_BaseWithoutName_a71d);
            BasicMember_BaseWithoutName_a71d::ctor_BaseWithoutName_ref(
                &raw mut t_1,
                BasicPersistent_BaseWithoutName_a2f0::op_deref(&raw const hidden_holder),
            );
            BasicMember_BaseWithoutName_a71d::op_assign_BasicMember_BaseWithoutName_a71d_ref(
                &raw mut (*second).next,
                &raw mut t_1,
            )
        };
        BasicMember_BaseWithoutName_a71d::op_assign_BaseWithoutName_ptr(&raw mut (*second).next2, first);
        BasicMember_BaseWithoutName_a71d::op_assign_BaseWithoutName_ptr(
            &raw mut (*first).next2,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(UnifiedHeapTest::allocation_handle(
                this as *mut UnifiedHeapTest,
            )) as *mut BaseWithoutName,
        );
        let mut holder = rt::room!(BasicPersistent_BaseWithoutName_a2f0);
        BasicPersistent_BaseWithoutName_a2f0::ctor(
            &raw mut holder,
            first,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5410a.p() }),
        );
        let _holder = rt::guard(&raw mut holder);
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
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        787,
                        string::to_string_view({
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
                rt::large_temp!(t_7, [string; 6]);
                rt::temp!(t_6, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_6.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_8 = t_7.p() as *mut string;
                            string::ctor_0(a_8, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_8.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_8.add(2), GetExpectedName_BaseWithoutName(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_8.add(3), GetExpectedName_BaseWithoutName(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_8.add(4), GetExpectedName_BaseWithoutName(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_8.add(5), GetExpectedName_GCed(), rt::zeroed!(allocator_i8));
                            t_7.live()
                        } as *const string,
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
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        792,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a67d_aa67d);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReferenceToFinishedSCC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    758,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                758,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                758,
            ),
            __Cr_unique_ptr_a67d_aa67d::release({
                *t_4.p() = make_unique_58ec();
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
    pub v8_object_: TracedReference_Object,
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
            v8_object_: TracedReference_Object::new(),
            detachedness_: embedder_graph_node_detachedness::kUnknown,
        }
    }
}

pub static GCedWithJSRef_kExpectedName: rt::Const<[i8; 51]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::GCedWithJSRef"));

impl GCedWithJSRef {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_TracedReference_Object(v, &raw const (*this).v8_object_);
    }

    #[inline]
    pub unsafe fn SetV8Object(this: *mut Self, isolate: *mut Isolate, object: Local_Object) {
        TracedReference_Object::Reset_Object(&raw mut (*this).v8_object_, isolate, &raw const object);
    }

    #[inline]
    pub unsafe fn wrapper(this: *mut Self) -> *mut TracedReference_Object { &raw mut (*this).v8_object_ }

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
    pub context_: Local_Context,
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
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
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
    pub unsafe fn context(this: *const Self) -> Local_Context { (*this).context_ }
}

pub unsafe fn SetupWrapperWrappablePair(
    ret: *mut BasicPersistent_GCedWithJSRef_5612,
    testing_scope: *mut JsTestingScope,
    allocation_handle: *mut AllocationHandle,
    name: *const i8,
    detachedness: EmbedderGraph_Node_Detachedness,
) {
    BasicPersistent_GCedWithJSRef_5612::ctor(
        ret,
        MakeGarbageCollected_GCedWithJSRef(allocation_handle),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d0a07.p() }),
    );
    let _gc_w_js_ref = rt::guard(ret);
    let wrapper_object = WrapperHelper::CreateWrapper(
        JsTestingScope::context(testing_scope),
        BasicPersistent_GCedWithJSRef_5612::Get(ret) as *mut rt::c_void,
        name,
    );
    GCedWithJSRef::SetV8Object(
        BasicPersistent_GCedWithJSRef_5612::op_arrow(ret),
        JsTestingScope::isolate(testing_scope),
        wrapper_object,
    );
    GCedWithJSRef::set_detachedness(BasicPersistent_GCedWithJSRef_5612::op_arrow(ret), detachedness);
    _gc_w_js_ref.forget();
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
        let mut testing_scope = rt::room!(JsTestingScope);
        JsTestingScope::ctor(
            &raw mut testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(&raw mut testing_scope);
        let mut gc_w_js_ref = rt::room!(BasicPersistent_GCedWithJSRef_5612);
        SetupWrapperWrappablePair(
            &raw mut gc_w_js_ref,
            &raw mut testing_scope,
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            c"LeafJSObject".as_ptr(),
            embedder_graph_node_detachedness::kUnknown,
        );
        let _gc_w_js_ref = rt::guard(&raw mut gc_w_js_ref);
        // Reset the JS->C++ ref or otherwise the nodes would be merged.
        WrapperHelper::ResetWrappableConnection(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            BasicTracedReference_Object::Get(
                GCedWithJSRef::wrapper(BasicPersistent_GCedWithJSRef_5612::op_arrow(&raw const gc_w_js_ref))
                    as *const BasicTracedReference_Object,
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        871,
                        string::to_string_view({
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
                rt::temp!(t_6, [string; 4]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_7.add(2), GetExpectedName_GCedWithJSRef(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_7.add(3), c"LeafJSObject".as_ptr(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        876,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_950c);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSReferenceForcesVisibleObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    859,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                859,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                859,
            ),
            unique_ptr_950c::release({
                *t_4.p() = make_unique_978a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_JSReferenceForcesVisibleObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}

impl UnifiedHeapSnapshotTest {
    pub unsafe fn TestMergedWrapperNode(this: *mut Self, snapshot_mode: HeapProfiler_HeapSnapshotMode) {
        // Test ensures that the snapshot sets a wrapper node for C++->JS references
        // that have a valid back reference and that object nodes are merged. In
        // practice, the C++ node is merged into the existing JS node.
        let mut testing_scope = rt::room!(JsTestingScope);
        JsTestingScope::ctor(
            &raw mut testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(&raw mut testing_scope);
        let mut gc_w_js_ref = rt::room!(BasicPersistent_GCedWithJSRef_5612);
        SetupWrapperWrappablePair(
            &raw mut gc_w_js_ref,
            &raw mut testing_scope,
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            c"MergedObject".as_ptr(),
            embedder_graph_node_detachedness::kUnknown,
        );
        let _gc_w_js_ref = rt::guard(&raw mut gc_w_js_ref);
        let next_object = WrapperHelper::CreateWrapper(
            JsTestingScope::context(&raw const testing_scope),
            std::ptr::null_mut::<rt::c_void>(),
            c"NextObject".as_ptr(),
        );
        let wrapper_object = BasicTracedReference_Object::Get(
            GCedWithJSRef::wrapper(BasicPersistent_GCedWithJSRef_5612::op_arrow(&raw const gc_w_js_ref))
                as *const BasicTracedReference_Object,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        // Chain another object to `wrapper_object`. Since `wrapper_object` should be
        // merged into `GCedWithJSRef`, the additional object must show up as direct
        // child from `GCedWithJSRef`.
        Maybe_bool::ToChecked(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&raw const wrapper_object),
            JsTestingScope::context(&raw const testing_scope),
            Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                Isolate::GetCurrent(),
                c"link".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            Local_Value::new_Object(next_object),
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        903,
                        string::to_string_view({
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
                rt::temp!(t_6, [string; 4]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_7.add(2), kExpectedName, rt::zeroed!(allocator_i8));
                            string::ctor_0(a_7.add(3), c"NextObject".as_ptr(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        909,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, kExpectedName, \"NextObject\"})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let js_size = HeapObject::Size(
            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const wrapper_object), false)
                .op_arrow()
                .op_arrow()
                .op_arrow() as *const HeapObject,
        ) as usize;
        let cpp_size = GetCppSize_GCedWithJSRef(BasicPersistent_GCedWithJSRef_5612::Get(&raw const gc_w_js_ref));
        CheckSize(snapshot, kExpectedName, cpp_size.wrapping_add(js_size));
    }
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7fb3);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergedWrapperNodeWithInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    915,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                915,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                915,
            ),
            unique_ptr_7fb3::release({
                *t_4.p() = make_unique_2c1f();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6221);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergedWrapperNodeWithoutInternalDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    919,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                919,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                919,
            ),
            unique_ptr_6221::release({
                *t_4.p() = make_unique_5f21();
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
        v8_value: *const Local_Value,
        p3: u16,
        p4: *mut rt::c_void,
    ) -> EmbedderGraph_Node_Detachedness {
        *DetachednessHandler_callback_count.p() = (*DetachednessHandler_callback_count.p()).wrapping_add(1);
        GCedWithJSRef::detachedness(WrapperHelper::UnwrapAs_GCedWithJSRef(isolate, (*v8_value).As_Object()))
    }

    #[inline]
    pub unsafe fn Reset() { *DetachednessHandler_callback_count.p() = 0; }
}

// static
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
        let mut testing_scope = rt::room!(JsTestingScope);
        JsTestingScope::ctor(
            &raw mut testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(&raw mut testing_scope);
        let mut gc_w_js_ref = rt::room!(BasicPersistent_GCedWithJSRef_5612);
        SetupWrapperWrappablePair(
            &raw mut gc_w_js_ref,
            &raw mut testing_scope,
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            c"Obj".as_ptr(),
            embedder_graph_node_detachedness::kDetached,
        );
        let _gc_w_js_ref = rt::guard(&raw mut gc_w_js_ref);
        let _cmp: bool = {
            rt::temp!(t_1, vector_Local_Value);
            HeapProfiler::GetDetachedJSWrapperObjects(t_1.p(), heap_profiler);
            CmpEQImpl_i32_usize(1, vector_Local_Value::size(t_1.live()))
        };
        rt::check!(_cmp, V8_Fatal, c"1 == heap_profiler->GetDetachedJSWrapperObjects().size()");
        let mut gc_w_js_ref_not_detached = rt::room!(BasicPersistent_GCedWithJSRef_5612);
        SetupWrapperWrappablePair(
            &raw mut gc_w_js_ref_not_detached,
            &raw mut testing_scope,
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            c"Obj".as_ptr(),
            embedder_graph_node_detachedness::kAttached,
        );
        let _gc_w_js_ref_not_detached = rt::guard(&raw mut gc_w_js_ref_not_detached);
        let mut gc_w_js_ref_unknown = rt::room!(BasicPersistent_GCedWithJSRef_5612);
        SetupWrapperWrappablePair(
            &raw mut gc_w_js_ref_unknown,
            &raw mut testing_scope,
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            c"Obj".as_ptr(),
            embedder_graph_node_detachedness::kUnknown,
        );
        let _gc_w_js_ref_unknown = rt::guard(&raw mut gc_w_js_ref_unknown);
        let _cmp: bool = {
            rt::temp!(t_2, vector_Local_Value);
            HeapProfiler::GetDetachedJSWrapperObjects(t_2.p(), heap_profiler);
            CmpEQImpl_i32_usize(1, vector_Local_Value::size(t_2.live()))
        };
        rt::check!(_cmp, V8_Fatal, c"1 == heap_profiler->GetDetachedJSWrapperObjects().size()");
        let mut gc_w_js_ref2 = rt::room!(BasicPersistent_GCedWithJSRef_5612);
        SetupWrapperWrappablePair(
            &raw mut gc_w_js_ref2,
            &raw mut testing_scope,
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            c"Obj".as_ptr(),
            embedder_graph_node_detachedness::kDetached,
        );
        let _gc_w_js_ref2 = rt::guard(&raw mut gc_w_js_ref2);
        let mut gc_w_js_ref3 = rt::room!(BasicPersistent_GCedWithJSRef_5612);
        SetupWrapperWrappablePair(
            &raw mut gc_w_js_ref3,
            &raw mut testing_scope,
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            c"Obj".as_ptr(),
            embedder_graph_node_detachedness::kDetached,
        );
        let _gc_w_js_ref3 = rt::guard(&raw mut gc_w_js_ref3);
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_97a1);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DetachedObjectsRetainedByJSReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    952,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                952,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                952,
            ),
            unique_ptr_97a1::release({
                *t_4.p() = make_unique_5f98();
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
        let mut testing_scope = rt::room!(JsTestingScope);
        JsTestingScope::ctor(
            &raw mut testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(&raw mut testing_scope);
        // Marking the object as attached. The check below queries for unknown, making
        // sure that the state is not propagated.
        let mut gc_w_js_ref = rt::room!(BasicPersistent_GCedWithJSRef_5612);
        SetupWrapperWrappablePair(
            &raw mut gc_w_js_ref,
            &raw mut testing_scope,
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            c"MergedObject".as_ptr(),
            embedder_graph_node_detachedness::kAttached,
        );
        let _gc_w_js_ref = rt::guard(&raw mut gc_w_js_ref);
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
            BasicTracedReference_Object::Get(
                GCedWithJSRef::wrapper(BasicPersistent_GCedWithJSRef_5612::op_arrow(&raw const gc_w_js_ref))
                    as *const BasicTracedReference_Object,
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
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1004,
                        string::to_string_view({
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
                rt::temp!(t_9, [string; 3]);
                rt::temp!(t_8, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_8.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_10 = t_9.p() as *mut string;
                            string::ctor_0(a_10, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_10.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_10.add(2), GetExpectedName_GCedWithJSRef(), rt::zeroed!(allocator_i8));
                            t_9.live()
                        } as *const string,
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
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1010,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b017);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoTriggerForStandAloneTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    988,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                988,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                988,
            ),
            unique_ptr_b017::release({
                *t_4.p() = __Cr_make_unique_fb3e_712_8fb3e();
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
        let mut testing_scope = rt::room!(JsTestingScope);
        JsTestingScope::ctor(
            &raw mut testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(&raw mut testing_scope);
        let mut gc_w_js_ref = rt::room!(BasicPersistent_GCedWithJSRef_5612);
        SetupWrapperWrappablePair(
            &raw mut gc_w_js_ref,
            &raw mut testing_scope,
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            c"MergedObject".as_ptr(),
            embedder_graph_node_detachedness::kAttached,
        );
        let _gc_w_js_ref = rt::guard(&raw mut gc_w_js_ref);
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
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1030,
                        string::to_string_view({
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
                rt::temp!(t_9, [string; 3]);
                rt::temp!(t_8, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_8.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_10 = t_9.p() as *mut string;
                            string::ctor_0(a_10, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_10.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_10.add(2), GetExpectedName_GCedWithJSRef(), rt::zeroed!(allocator_i8));
                            t_9.live()
                        } as *const string,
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
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1036,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_46ad);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TriggerDetachednessCallbackSettingAttached".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1017,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1017,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1017,
            ),
            unique_ptr_46ad::release({
                *t_4.p() = make_unique_0e28();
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
        let mut testing_scope = rt::room!(JsTestingScope);
        JsTestingScope::ctor(
            &raw mut testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(&raw mut testing_scope);
        let mut gc_w_js_ref = rt::room!(BasicPersistent_GCedWithJSRef_5612);
        SetupWrapperWrappablePair(
            &raw mut gc_w_js_ref,
            &raw mut testing_scope,
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            c"MergedObject".as_ptr(),
            embedder_graph_node_detachedness::kDetached,
        );
        let _gc_w_js_ref = rt::guard(&raw mut gc_w_js_ref);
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
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1056,
                        string::to_string_view({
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
                rt::temp!(t_9, [string; 3]);
                rt::temp!(t_8, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_8.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_10 = t_9.p() as *mut string;
                            string::ctor_0(a_10, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_10.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_10.add(2), GetExpectedName_GCedWithJSRef(), rt::zeroed!(allocator_i8));
                            t_9.live()
                        } as *const string,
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
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1062,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1398_f9e2ec84a4451398);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TriggerDetachednessCallbackSettingDetached".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1043,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1043,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1043,
            ),
            __Cr_unique_ptr_1398_f9e2ec84a4451398::release({
                *t_4.p() = make_unique_1517();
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
    // This is needed to merge the nodes in the heap snapshot.
    pub object_: TracedReference_Object,
    pub context_: TracedReference_Context,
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
            GarbageCollected_WrappedContext::op_delete(p0 as *mut rt::c_void);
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
    // Cycle:
    // Context -> EmbdderData -> WrappedContext JS object -> WrappedContext cppgc
    // object -> Context
    #[inline]
    pub unsafe fn New(ret: *mut BasicPersistent_WrappedContext_97fb, mut isolate: *mut Isolate) {
        let mut context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut obj =
            WrapperHelper::CreateWrapper(context, std::ptr::null_mut::<rt::c_void>(), c"js WrappedContext".as_ptr());
        Context::SetEmbedderDataV3(
            Local_Context::op_arrow(&raw const context),
            Self::kContextDataIndex,
            Local_Data::new_Object(obj),
        );
        BasicPersistent_WrappedContext_97fb::ctor(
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
            BasicPersistent_WrappedContext_97fb::Get(ret) as *mut rt::c_void,
        );
        _ref.forget();
    }

    #[inline]
    pub unsafe fn GetDetachedness(
        isolate: *mut Isolate,
        v8_value: Local_Value,
        p3: u16,
        p4: *mut rt::c_void,
    ) -> EmbedderGraph_Node_Detachedness {
        Self::detachedness(WrapperHelper::UnwrapAs_WrappedContext(isolate, v8_value.As_Object()))
    }

    pub unsafe fn GetDetachedness_plain(
        p0: *mut Isolate,
        p1: *const Local_Value,
        p2: u16,
        p3: *mut rt::c_void,
    ) -> EmbedderGraph_Node_Detachedness {
        Self::GetDetachedness(p0, *p1, p2, p3)
    }

    #[inline]
    pub unsafe fn GetHumanReadableName(this: *const Self) -> *const i8 { WrappedContext_kExpectedName.p() as *const i8 }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_TracedReference_Object(v, &raw const (*this).object_);
        Visitor::Trace_TracedReference_Context(v, &raw const (*this).context_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, object: Local_Object, context: Local_Context) {
        *(this as *mut NameProvider) = NameProvider::new();
        (*this).base.vptr = &raw const WrappedContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).object_ = TracedReference_Object::new();
        (*this).context_ = TracedReference_Context::new();
        (*this).detachedness_ = embedder_graph_node_detachedness::kUnknown;
        TracedReference_Object::Reset_Object(&raw mut (*this).object_, isolate, &raw const object);
        TracedReference_Context::Reset_Context(&raw mut (*this).context_, isolate, &raw const context);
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
        let mut testing_scope = rt::room!(JsTestingScope);
        JsTestingScope::ctor(
            &raw mut testing_scope,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        let _testing_scope = rt::guard(&raw mut testing_scope);
        HeapProfiler::SetGetDetachednessCallback(
            Isolate::GetHeapProfiler(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
            Some(WrappedContext::GetDetachedness_plain),
            std::ptr::null_mut::<rt::c_void>(),
        );
        let mut wrapped = rt::room!(BasicPersistent_WrappedContext_97fb);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1139,
                        string::to_string_view({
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
                rt::large_temp!(t_6, [string; 6]);
                rt::temp!(t_5, vector_string);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(
                        snapshot,
                        {
                            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                                t_5.p(),
                                initializer_list_string {
                                    __begin_: {
                                        let a_7 = t_6.p() as *mut string;
                                        string::ctor_0(
                                            a_7,
                                            kExpectedGCRootsName.p() as *const i8,
                                            rt::zeroed!(allocator_i8),
                                        );
                                        string::ctor_0(
                                            a_7.add(1),
                                            kExpectedCppRootsName.p() as *const i8,
                                            rt::zeroed!(allocator_i8),
                                        );
                                        string::ctor_0(
                                            a_7.add(2),
                                            WrappedContext::GetHumanReadableName(
                                                BasicPersistent_WrappedContext_97fb::op_arrow(&raw const wrapped),
                                            ),
                                            rt::zeroed!(allocator_i8),
                                        );
                                        string::ctor_0(
                                            a_7.add(3),
                                            c"system / NativeContext".as_ptr(),
                                            rt::zeroed!(allocator_i8),
                                        );
                                        string::ctor_0(
                                            a_7.add(4),
                                            c"system / EmbedderDataArray".as_ptr(),
                                            rt::zeroed!(allocator_i8),
                                        );
                                        string::ctor_0(
                                            a_7.add(5),
                                            WrappedContext::GetHumanReadableName(
                                                BasicPersistent_WrappedContext_97fb::op_arrow(&raw const wrapped),
                                            ),
                                            rt::zeroed!(allocator_i8),
                                        );
                                        t_6.live()
                                    } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1145,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"ContainsRetainingPath( *snapshot, {kExpectedGCRootsName, kExpectedCppRootsName, wrapped->GetHumanReadableName(), \"system / NativeContext\", \"system / EmbedderDataArray\", wrapped->GetHumanReadableName()}, true)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        WrappedContext::set_detachedness(
            BasicPersistent_WrappedContext_97fb::op_arrow(&raw const wrapped),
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
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1150,
                        string::to_string_view({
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
                rt::large_temp!(t_17, [string; 6]);
                rt::temp!(t_16, vector_string);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ContainsRetainingPath(
                        snapshot,
                        {
                            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                                t_16.p(),
                                initializer_list_string {
                                    __begin_: {
                                        let a_18 = t_17.p() as *mut string;
                                        string::ctor_0(
                                            a_18,
                                            kExpectedGCRootsName.p() as *const i8,
                                            rt::zeroed!(allocator_i8),
                                        );
                                        string::ctor_0(
                                            a_18.add(1),
                                            kExpectedCppRootsName.p() as *const i8,
                                            rt::zeroed!(allocator_i8),
                                        );
                                        string::ctor_0(
                                            a_18.add(2),
                                            WrappedContext::GetHumanReadableName(
                                                BasicPersistent_WrappedContext_97fb::op_arrow(&raw const wrapped),
                                            ),
                                            rt::zeroed!(allocator_i8),
                                        );
                                        string::ctor_0(
                                            a_18.add(3),
                                            c"system / NativeContext".as_ptr(),
                                            rt::zeroed!(allocator_i8),
                                        );
                                        string::ctor_0(
                                            a_18.add(4),
                                            c"system / EmbedderDataArray".as_ptr(),
                                            rt::zeroed!(allocator_i8),
                                        );
                                        string::ctor_0(
                                            a_18.add(5),
                                            WrappedContext::GetHumanReadableName(
                                                BasicPersistent_WrappedContext_97fb::op_arrow(&raw const wrapped),
                                            ),
                                            rt::zeroed!(allocator_i8),
                                        );
                                        t_17.live()
                                    } as *const string,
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
                    rt::temp!(t_22, string);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1156,
                        string::to_string_view({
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
            WrappedContext::GetHumanReadableName(BasicPersistent_WrappedContext_97fb::op_arrow(&raw const wrapped)),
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_402a_2402a);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrappedContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1133,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1133,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1133,
            ),
            __Cr_unique_ptr_402a_2402a::release({
                *t_4.p() = make_unique_915a();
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
                GarbageCollected_GCedWithDynamicName::op_delete(p0 as *mut rt::c_void);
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
            let mut name = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut name, c"dynamic name ".as_ptr(), {
                    to_string_i32(t_1.p(), (*this).value_);
                    t_1.live()
                });
            }
            let _name = rt::guard(&raw mut name);
            return HeapProfiler::CopyNameForHeapSnapshot(heap_profiler, string::c_str(&raw const name));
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
        let mut object_zero = rt::room!(BasicPersistent_4efd);
        BasicPersistent_4efd::ctor(
            &raw mut object_zero,
            MakeGarbageCollected_GCedWithDynamicName(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cf86a.p() }),
        );
        let _object_zero = rt::guard(&raw mut object_zero);
        let mut object_one = rt::room!(BasicPersistent_4efd);
        BasicPersistent_4efd::ctor(
            &raw mut object_one,
            MakeGarbageCollected_GCedWithDynamicName(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_107b6.p() }),
        );
        let _object_one = rt::guard(&raw mut object_one);
        GCedWithDynamicName::SetValue(BasicPersistent_4efd::op_arrow(&raw const object_one), 1);
        let mut static_name = rt::room!(string);
        string::ctor_0(
            &raw mut static_name,
            HeapObjectHeader::GetName(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(BasicPersistent_4efd::Get(
                &raw const object_one,
            )
                as *mut rt::c_void))
            .value,
            rt::zeroed!(allocator_i8),
        );
        let _static_name = rt::guard(&raw mut static_name);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, string);
                EqHelper::Compare_string_string(
                    &raw mut gtest_ar,
                    c"static_name".as_ptr(),
                    c"std::string(\"static name\")".as_ptr(),
                    &raw const static_name,
                    {
                        string::ctor_0(t_1.p(), c"static name".as_ptr(), rt::zeroed!(allocator_i8));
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
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1200,
                        string::to_string_view({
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
                rt::temp!(t_10, [string; 3]);
                rt::temp!(t_9, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_9.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_11 = t_10.p() as *mut string;
                            string::ctor_0(a_11, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_11.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_11.add(2), c"dynamic name 0".as_ptr(), rt::zeroed!(allocator_i8));
                            t_10.live()
                        } as *const string,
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
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1203,
                        string::to_string_view({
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
                rt::temp!(t_17, [string; 3]);
                rt::temp!(t_16, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_16.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_18 = t_17.p() as *mut string;
                            string::ctor_0(a_18, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_18.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_18.add(2), c"dynamic name 1".as_ptr(), rt::zeroed!(allocator_i8));
                            t_17.live()
                        } as *const string,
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
                    rt::temp!(t_22, string);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1206,
                        string::to_string_view({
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
                rt::temp!(t_24, [string; 3]);
                rt::temp!(t_23, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_23.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_25 = t_24.p() as *mut string;
                            string::ctor_0(a_25, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_25.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_25.add(2), c"static name".as_ptr(), rt::zeroed!(allocator_i8));
                            t_24.live()
                        } as *const string,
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
                    rt::temp!(t_29, string);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1208,
                        string::to_string_view({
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
    *UnifiedHeapSnapshotTest_DynamicName_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b15a);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DynamicName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1188,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1188,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1188,
            ),
            unique_ptr_b15a::release({
                *t_4.p() = make_unique_d083();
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
    pub wrapper_: TracedReference_Object,
}

impl ExternalDataWithJSRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { wrapper_: TracedReference_Object::new() } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_TracedReference_Object(v, &raw const (*this).wrapper_);
    }

    #[inline]
    pub unsafe fn SetWrapper(this: *mut Self, isolate: *mut Isolate, wrapper: Local_Object) {
        TracedReference_Object::Reset_Object(&raw mut (*this).wrapper_, isolate, &raw const wrapper);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCppHeapExternalJSRef {
    pub v8_cpp_heap_external_: TracedReference_CppHeapExternal,
}

impl GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { v8_cpp_heap_external_: TracedReference_CppHeapExternal::new() } }
}

pub static GCedWithCppHeapExternalJSRef_kExpectedName: rt::Const<[i8; 66]> =
    rt::Const::new(rt::chars(b"v8::internal::(anonymous namespace)::GCedWithCppHeapExternalJSRef"));

impl GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_TracedReference_CppHeapExternal(v, &raw const (*this).v8_cpp_heap_external_);
    }

    #[inline]
    pub unsafe fn SetCppHeapExternal(this: *mut Self, isolate: *mut Isolate, object: Local_CppHeapExternal) {
        TracedReference_CppHeapExternal::Reset_CppHeapExternal(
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
        let cpp_object =
            MakeGarbageCollected_ExternalData(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest));
        let mut cpp_heap_external = Global_CppHeapExternal::new_CppHeapExternal(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            CppHeapExternal::New_ExternalData(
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1262,
                        string::to_string_view({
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
                rt::temp!(t_6, [string; 4]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(a_7.add(1), c"(Global handles)".as_ptr(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_7.add(2), c"system / CppHeapExternal".as_ptr(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_7.add(3), GetExpectedName_ExternalData(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1266,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec6f);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CppHeapExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1253,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1253,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1253,
            ),
            unique_ptr_ec6f::release({
                *t_4.p() = make_unique_6e62();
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
        let cpp_object =
            MakeGarbageCollected_ExternalData(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest));
        let mut wrapper = Global_Object::new_Object(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            WrapperHelper::CreateWrapper(
                TestWithHeapInternalsAndContext::v8_context(this as *const TestWithHeapInternalsAndContext),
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1278,
                        string::to_string_view({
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
                rt::temp!(t_6, [string; 4]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(a_7.add(1), c"(Global handles)".as_ptr(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_7.add(2), c"MyJSApiWrapper".as_ptr(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_7.add(3), GetExpectedName_ExternalData(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1283,
                        string::to_string_view({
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
            Local_Value::new_Object(PersistentBase_Object::Get(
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
            CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
                assertion_result: AssertionResult::new_const_HeapGraphEdge_ptr_0(edge),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, string);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1294,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3201_33201);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSApiWrapperObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1269,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1269,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1269,
            ),
            __Cr_unique_ptr_3201_33201::release({
                *t_4.p() = make_unique_fc5b();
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
        let mut cpp_object = rt::room!(BasicPersistent_9dcb);
        BasicPersistent_9dcb::ctor(
            &raw mut cpp_object,
            MakeGarbageCollected_ExternalDataWithJSRef(UnifiedHeapTest::allocation_handle(
                this as *mut UnifiedHeapTest,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_be909.p() }),
        );
        let _cpp_object = rt::guard(&raw mut cpp_object);
        let mut wrapper = Global_Object::new_Object(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            WrapperHelper::CreateWrapper(
                TestWithHeapInternalsAndContext::v8_context(this as *const TestWithHeapInternalsAndContext),
                BasicPersistent_9dcb::Get(&raw const cpp_object) as *mut rt::c_void,
                c"MergedJSApiWrapper".as_ptr(),
            ),
        );
        let _wrapper = rt::guard(&raw mut wrapper);
        ExternalDataWithJSRef::SetWrapper(
            BasicPersistent_9dcb::op_arrow(&raw const cpp_object),
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            PersistentBase_Object::Get(
                &raw const wrapper.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            ),
        );
        Maybe_bool::ToChecked(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&PersistentBase_Object::Get(
                &raw const wrapper.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            )),
            TestWithHeapInternalsAndContext::v8_context(this as *const TestWithHeapInternalsAndContext),
            Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                c"link".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            Local_Value::new_Object(Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ))),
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1313,
                        string::to_string_view({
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
            Local_Value::new_Object(PersistentBase_Object::Get(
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
            CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1321,
                        string::to_string_view({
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
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1322,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f2be_4f2be);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeNodeDoesNotHaveCppgcObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1298,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1298,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1298,
            ),
            __Cr_unique_ptr_f2be_4f2be::release({
                *t_4.p() = make_unique_b0a3();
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
        let mut cpp_object = rt::room!(BasicPersistent_9dcb);
        BasicPersistent_9dcb::ctor(
            &raw mut cpp_object,
            MakeGarbageCollected_ExternalDataWithJSRef(UnifiedHeapTest::allocation_handle(
                this as *mut UnifiedHeapTest,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_902e7.p() }),
        );
        let _cpp_object = rt::guard(&raw mut cpp_object);
        let mut merged_wrapper = Global_Object::new_Object(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            WrapperHelper::CreateWrapper(
                TestWithHeapInternalsAndContext::v8_context(this as *const TestWithHeapInternalsAndContext),
                BasicPersistent_9dcb::Get(&raw const cpp_object) as *mut rt::c_void,
                c"MergedJSApiWrapper".as_ptr(),
            ),
        );
        let _merged_wrapper = rt::guard(&raw mut merged_wrapper);
        let mut non_merged_wrapper = Global_Object::new_Object(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            WrapperHelper::CreateWrapper(
                TestWithHeapInternalsAndContext::v8_context(this as *const TestWithHeapInternalsAndContext),
                BasicPersistent_9dcb::Get(&raw const cpp_object) as *mut rt::c_void,
                c"NonMergedJSApiWrapper".as_ptr(),
            ),
        );
        let _non_merged_wrapper = rt::guard(&raw mut non_merged_wrapper);
        ExternalDataWithJSRef::SetWrapper(
            BasicPersistent_9dcb::op_arrow(&raw const cpp_object),
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            PersistentBase_Object::Get(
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1338,
                        string::to_string_view({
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
            WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
            heap_snapshot,
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PersistentBase_Object::Get(
                    &raw const merged_wrapper.base,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                )),
                false,
            )
            .op_deref()
            .base,
        );
        let non_merged_wrapper_entry = GetEntryFor_Tagged_HeapObject(
            WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
            heap_snapshot,
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PersistentBase_Object::Get(
                    &raw const non_merged_wrapper.base,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                )),
                false,
            )
            .op_deref()
            .base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
            CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1351,
                        string::to_string_view({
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
            CmpHelperNE_mutrtcvoid_033a(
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
            EqHelper::Compare_8a8a(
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8212);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonMergedWrapperPointsToMergedNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1325,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1325,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1325,
            ),
            unique_ptr_8212::release({
                *t_4.p() = make_unique_4901();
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
            MakeGarbageCollected_ExternalDataWithJSRef(UnifiedHeapTest::allocation_handle(
                this as *mut UnifiedHeapTest,
            )),
        );
        let mut wrapper = Global_Object::new_Object(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            WrapperHelper::CreateWrapper(
                TestWithHeapInternalsAndContext::v8_context(this as *const TestWithHeapInternalsAndContext),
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
            PersistentBase_Object::Get(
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1372,
                        string::to_string_view({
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
            WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
            heap_snapshot,
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PersistentBase_Object::Get(
                    &raw const wrapper.base,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                )),
                false,
            )
            .op_deref()
            .base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1381,
                        string::to_string_view({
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
                assertion_result: AssertionResult::new_bool_0(IsRetainedByCppStackRoot(heap_snapshot, wrapper_entry)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1384,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2819);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergedNodeRetainedByCppStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1362,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1362,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1362,
            ),
            unique_ptr_2819::release({
                *t_4.p() = make_unique_f019();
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
        let mut root = rt::room!(BasicPersistent_0f8f);
        BasicPersistent_0f8f::ctor(
            &raw mut root,
            MakeGarbageCollected_GCedWithCppHeapExternalJSRef(UnifiedHeapTest::allocation_handle(
                this as *mut UnifiedHeapTest,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_391da.p() }),
        );
        let _root = rt::guard(&raw mut root);
        GCedWithCppHeapExternalJSRef::SetCppHeapExternal(
            BasicPersistent_0f8f::op_arrow(&raw const root),
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            CppHeapExternal::New_ExternalData(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                MakeGarbageCollected_ExternalData(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest)),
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1399,
                        string::to_string_view({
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
                rt::large_temp!(t_6, [string; 5]);
                rt::temp!(t_5, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_5.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_7 = t_6.p() as *mut string;
                            string::ctor_0(a_7, kExpectedGCRootsName.p() as *const i8, rt::zeroed!(allocator_i8));
                            string::ctor_0(
                                a_7.add(1),
                                kExpectedCppRootsName.p() as *const i8,
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(
                                a_7.add(2),
                                GetExpectedName_GCedWithCppHeapExternalJSRef(),
                                rt::zeroed!(allocator_i8),
                            );
                            string::ctor_0(a_7.add(3), c"system / CppHeapExternal".as_ptr(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_7.add(4), GetExpectedName_ExternalData(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        } as *const string,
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
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1404,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1829);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CppHeapExternalTracedReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1387,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1387,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1387,
            ),
            unique_ptr_1829::release({
                *t_4.p() = make_unique_da5c();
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
                GarbageCollected_GCedWithWeakMember::op_delete(p0 as *mut rt::c_void);
            },
            GetHumanReadableName: GCedWithWeakMember::GetHumanReadableName,
        },
    },));

impl GCedWithWeakMember {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameProvider::dtor(this as *mut NameProvider); }

    #[inline]
    pub unsafe fn new(allocation_handle: AllocationHandle) -> Self {
        let mut this = Self { base: NameProvider::new(), weak_member: BasicMember_GCed_4522::new() };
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
        let mut holder = rt::room!(BasicPersistent_9d2d);
        BasicPersistent_9d2d::ctor(
            &raw mut holder,
            MakeGarbageCollected_46b8(
                UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
                UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ab51a.p() }),
        );
        let _holder = rt::guard(&raw mut holder);
        let mut target = rt::room!(internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d);
        internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d::ctor(
            &raw mut target,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(UnifiedHeapTest::allocation_handle(
                this as *mut UnifiedHeapTest,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5c94a.p() }),
        );
        let _target = rt::guard(&raw mut target);
        BasicMember_GCed_4522::op_assign(
            &raw mut (*BasicPersistent_9d2d::op_arrow(&raw const holder)).weak_member,
            internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d::Get(&raw const target),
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 68,
                        },
                        1433,
                        string::to_string_view({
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
        let holder_entry = GetEntryFor_GCedWithWeakMember(
            WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
            heap_snapshot,
            BasicPersistent_9d2d::Get(&raw const holder),
        );
        let target_entry = GetEntryFor_GCed(
            WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
            heap_snapshot,
            internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d::Get(&raw const target),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
            CmpHelperNE_mutrtcvoid_const_HeapEntry_ptr(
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
            CmpHelperNE_mutrtcvoid_033a(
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
            EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_85f4a(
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
            EqHelper::Compare_8a8a(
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
    *UnifiedHeapSnapshotTest_WeakMember_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f850);
        string::ctor_0(t_1.p(), c"UnifiedHeapSnapshotTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1423,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapSnapshotTest(),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1423,
            ),
            SuiteApiResolver_UnifiedHeapSnapshotTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-snapshot-unittest.cc".as_ptr(),
                1423,
            ),
            unique_ptr_f850::release({
                *t_4.p() = make_unique_f7ff();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapSnapshotTest_WeakMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapSnapshotTest::dtor(this as *mut UnifiedHeapSnapshotTest); }
}
