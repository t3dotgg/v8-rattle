// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::imports::__get_deleter;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_function::Function;
use crate::include::v8_inspector::StringBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::lib::algorithm::{__rewrap_iter, __unwrap_iter, __unwrap_iter_impl, __unwrap_range};
use crate::lib::fstream::ofstream;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::hash_table::{
    HashNodeCallReaction, HashNodeInstructionStatisticsEntry, HashNodeTestSuite, __hash_node_destructor,
};
use crate::lib::map::{MapIteratorU32U32, ne};
use crate::lib::memory::{
    AllocationGuardFrontendChannelImpl, AllocationGuardI8Pair, AllocationGuardU16, AllocatorDestroyRangeReverse,
    AllocatorDestroyRangeReverseU32PairU32, SharedPtrEmplaceVtable, SharedPtrPointerCardinalityInterface,
    SharedPtrPointerExpectation, SharedPtrPointerVtableCardinalityInterface, SharedPtrPointerVtableExpectation,
    UniquePtrActiveSystemPagesTestAddFullBitsetTest, UniquePtrActiveSystemPagesTestAddTest,
    UniquePtrActiveSystemPagesTestAddUnalignedRangeTest, UniquePtrActiveSystemPagesTestClearTest,
    UniquePtrActiveSystemPagesTestReduceFullBitsetTest, UniquePtrActiveSystemPagesTestReduceTest, UniquePtrArray_2,
    UniquePtrBasicSlotSetInsertAndLookup1Test, UniquePtrBasicSlotSetInsertAndLookup2Test,
    UniquePtrBasicSlotSetIterateFromHalfwayTest, UniquePtrBasicSlotSetIterateTest,
    UniquePtrBasicSlotSetRemoveRangeTest, UniquePtrBasicSlotSetRemoveTest, UniquePtrBytesAndDurationTestClearTest,
    UniquePtrBytesAndDurationTestEmptyTest, UniquePtrBytesAndDurationTestInitialAsAverageTest,
    UniquePtrBytesAndDurationTestMakeBytesAndDurationTest, UniquePtrBytesAndDurationTestMaxSpeedTest,
    UniquePtrBytesAndDurationTestMinSpeedTest, UniquePtrBytesAndDurationTestRingBufferAverageTest,
    UniquePtrBytesAndDurationTestSelectedDurationTest, UniquePtrDefaultDelete, UniquePtrExpectation, UniquePtrFn,
    UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest,
    UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest,
    UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest,
    UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest,
    UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest,
    UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest,
    UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest,
    UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest,
    UniquePtrSmoothedBytesAndDurationUpdateTest, UniquePtrSmoothedBytesAndDurationZeroDeltaTest, UniquePtrU16ValueType,
    UniquePtrUntypedFunctionMockerBase, UniquePtrWorkListTestClearTest, UniquePtrWorkListTestCreateEmptyTest,
    UniquePtrWorkListTestFlushToGlobalPopSegmentTest, UniquePtrWorkListTestFlushToGlobalPushSegmentTest,
    UniquePtrWorkListTestGlobalUpdateNullTest, UniquePtrWorkListTestGlobalUpdateTest,
    UniquePtrWorkListTestLocalClearTest, UniquePtrWorkListTestLocalPushPopTest,
    UniquePtrWorkListTestLocalPushStaysPrivateTest, UniquePtrWorkListTestMergeGlobalPoolTest,
    UniquePtrWorkListTestMultipleSegmentsStolenTest, UniquePtrWorkListTestSegmentClearTest,
    UniquePtrWorkListTestSegmentCreateTest, UniquePtrWorkListTestSegmentIsEmptyTest,
    UniquePtrWorkListTestSegmentIsFullTest, UniquePtrWorkListTestSegmentPushPopTest,
    UniquePtrWorkListTestSegmentPushTest, UniquePtrWorkListTestSegmentUpdateFalseTest,
    UniquePtrWorkListTestSegmentUpdateTest, UniquePtrWorkListTestSingleSegmentStealTest, __destruct_n,
    __shared_ptr_emplace, __shared_weak_count, __temporary_buffer_deleter, allocator, allocator_traits, construct_at,
    default_delete, enable_shared_from_this, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
    unique_ptr_2,
};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeDeleterU32U32Pair, TreeNodeContext, TreeNodeDevToolsSession, TreeNodeI32Map, TreeNodeMockObjectState,
    TreeNodeTypeParameterizedTestSuiteInfo, TreeNodeU32I32, TreeNodeU32U32, __tree_node, __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::{
    PairU16Const, __exception_guard_noexceptions, __make_exception_guard, pair, piecewise_construct_t,
};
use crate::lib::vector::vector;
use crate::opaque::ValueTypeModuleU16;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::compiler::node::Node;
use crate::src::heap::base::worklist::WorklistSegment;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::sstream::StringstreamVtable;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::test_::inspector::frontend_channel::{FrontendChannelImpl, SendMessageTask};
use crate::test_::inspector::isolate_data::{Inspectable, InspectorIsolateData, IsolateDeleter, StringBufferImpl};
use crate::test_::inspector::task_runner::{TaskRunner, TaskRunnerTask};
use crate::test_::inspector::tasks::{
    AsyncTask, DispatchResponseTask, ExecuteStringTask, ExecuteWrappedStringTask, SendMessageToBackendTask,
    SetTimeoutTask, SyncTask, TaskWrapper,
};
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::CardinalityInterface;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{CallReaction, Expectation};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;

/// Helper class to allocate memory using an Allocator in an exception safe
/// manner.
///
/// The intended usage of this class is as follows:
///
/// 0
/// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
/// 2     do_some_initialization_that_may_throw(guard.__get());
/// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
/// 4
///
/// If line (2) throws an exception during initialization of the memory, the
/// guard's destructor will be called, and the memory will be released using
/// Allocator deallocation. Otherwise, we release the memory from the guard on
/// line (3) in an operation that can't throw -- after that, the guard is not
/// responsible for the memory anymore.
///
/// This is similar to a unique_ptr, except it's easier to use with a
/// custom allocator.
impl rt::Destroy for AllocationGuardI8Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardI8Pair) { AllocationGuardI8Pair::destroy(this) }
}

impl rt::Destroy for AllocationGuardU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardU16) { AllocationGuardU16::destroy(this) }
}

impl rt::Destroy for AllocationGuardFrontendChannelImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardFrontendChannelImpl) {
        AllocationGuardFrontendChannelImpl::destroy(this)
    }
}

impl allocator_traits<allocator<f64>> {
    #[inline]
    pub unsafe fn construct_f64_ptr(p1: allocator<f64>, __p: *mut f64) { __construct_at_f64(__p); }
}

impl allocator_traits<allocator<HashNodeCallReaction>> {
    #[inline]
    pub unsafe fn construct_usize_hash_value_type_tuple(
        p1: allocator<HashNodeCallReaction>,
        __p: *mut pair<usize, CallReaction>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const usize>,
        __args_3: tuple_0,
    ) {
        __construct_at_usize_tuple(__p, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_usize_hash_value_type_move(
        p1: allocator<HashNodeCallReaction>,
        __p: *mut pair<usize, CallReaction>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut usize>,
        __args_3: tuple_0,
    ) {
        __construct_at_usize_move(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<TreeNodeDevToolsSession>> {
    #[inline]
    pub unsafe fn construct_i32_value_type(
        p1: allocator<TreeNodeDevToolsSession>,
        __p: *mut pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut i32>,
        __args_3: tuple_0,
    ) {
        __construct_at_i32_pair(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>> {
    #[inline]
    pub unsafe fn construct_u16(
        p1: allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>,
        __p: *mut PairU16Const,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const vector<u16, allocator<u16>>>,
        __args_3: tuple_0,
    ) {
        __construct_at_u16_pair(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<EditType>> {
    #[inline]
    pub unsafe fn construct_edit_type(p1: allocator<EditType>, __p: *mut EditType) { __construct_at_edit_type(__p); }
}

// construct_at

#[inline]
pub unsafe fn construct_at_usize_tuple(
    __location: *mut HashNodeCallReaction,
    __hash: usize,
    __na: allocator<HashNodeCallReaction>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const usize>,
    __args_3: tuple_0,
) -> *mut HashNodeCallReaction {
    HashNodeCallReaction::construct_call_reaction_tuple(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_usize_move(
    __location: *mut HashNodeCallReaction,
    __hash: usize,
    __na: allocator<HashNodeCallReaction>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut usize>,
    __args_3: tuple_0,
) -> *mut HashNodeCallReaction {
    HashNodeCallReaction::construct_call_reaction_move(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_i32(
    __location: *mut TreeNodeDevToolsSession,
    __na: allocator<TreeNodeDevToolsSession>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut i32>,
    __args_3: tuple_0,
) -> *mut TreeNodeDevToolsSession {
    TreeNodeDevToolsSession::construct_i32_move(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_u16(
    __location: *mut __tree_node<ValueTypeModuleU16, PairU16Const>,
    __na: allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const vector<u16, allocator<u16>>>,
    __args_3: tuple_0,
) -> *mut __tree_node<ValueTypeModuleU16, PairU16Const> {
    __tree_node::<ValueTypeModuleU16, PairU16Const>::construct_u16(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_ofstream(__location: *mut ofstream, __s: *const i8, __mode: u32) -> *mut ofstream {
    ofstream::construct_with_s(__location, __s, __mode);
    __location
}

#[inline]
pub unsafe fn construct_at_frontend_channel_impl(
    __location: *mut FrontendChannelImpl,
    task_runner: *mut TaskRunner,
    context_group_id: i32,
    isolate: *mut Isolate,
    function: Local<Function>,
) -> *mut FrontendChannelImpl {
    FrontendChannelImpl::construct(__location, task_runner, context_group_id, isolate, function);
    __location
}

#[inline]
pub unsafe fn __construct_at_f64(__location: *mut f64) -> *mut f64 { construct_at::<f64>(__location, 0.0) }

#[inline]
pub unsafe fn __construct_at_i32_value_type(
    __location: *mut TreeNodeDevToolsSession,
    __args: allocator<TreeNodeDevToolsSession>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1_2<*mut i32>,
    __args_4: tuple_0,
) -> *mut TreeNodeDevToolsSession {
    construct_at_i32(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_u16_value_type(
    __location: *mut __tree_node<ValueTypeModuleU16, PairU16Const>,
    __args: allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const vector<u16, allocator<u16>>>,
    __args_4: tuple_0,
) -> *mut __tree_node<ValueTypeModuleU16, PairU16Const> {
    construct_at_u16(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_ofstream(__location: *mut ofstream, __args: *const i8, __args_2: u32) -> *mut ofstream {
    construct_at_ofstream(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_i32_pair(
    __location: *mut pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut i32>,
    __args_3: tuple_0,
) -> *mut pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>> {
    construct_at::<pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>>(
        __location,
        pair::<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>::with_pc_dev_tools_session(
            __args, __args_2, __args_3,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_u16_pair(
    __location: *mut PairU16Const,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const vector<u16, allocator<u16>>>,
    __args_3: tuple_0,
) -> *mut PairU16Const {
    construct_at::<PairU16Const>(__location, PairU16Const::with_pc_module(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __construct_at_usize_tuple(
    __location: *mut pair<usize, CallReaction>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const usize>,
    __args_3: tuple_0,
) -> *mut pair<usize, CallReaction> {
    construct_at::<pair<usize, CallReaction>>(
        __location,
        pair::<usize, CallReaction>::with_pc_call_reaction(__args, __args_2, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_usize_move(
    __location: *mut pair<usize, CallReaction>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut usize>,
    __args_3: tuple_0,
) -> *mut pair<usize, CallReaction> {
    construct_at::<pair<usize, CallReaction>>(
        __location,
        pair::<usize, CallReaction>::with_pc_call_reaction_move(__args, __args_2, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_wasm_value(
    __location: *mut pair<WasmValue, WasmValue>,
    __args: *mut WasmValue,
    __args_2: *mut WasmValue,
) -> *mut pair<WasmValue, WasmValue> {
    construct_at::<pair<WasmValue, WasmValue>>(__location, pair::<WasmValue, WasmValue>::with_u1_6(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_edit_type(__location: *mut EditType) -> *mut EditType {
    construct_at::<EditType>(__location, EditType::Match)
}

impl SharedPtrPointerCardinalityInterface {
    #[inline]
    pub unsafe fn new_cardinality_interface(
        __p: *const CardinalityInterface,
        __d: shared_ptr_shared_ptr_default_delete<CardinalityInterface, CardinalityInterface>,
        __a: allocator<CardinalityInterface>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_CARDINALITY_INTERFACE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        default_delete::<CardinalityInterface> { _empty: 0, _of: std::marker::PhantomData }.call_ptr_3((*this).__ptr);
    }
}

impl SharedPtrPointerExpectation {
    #[inline]
    pub unsafe fn new_expectation(
        __p: *mut Expectation,
        __d: shared_ptr_shared_ptr_default_delete<Expectation, Expectation>,
        __a: allocator<Expectation>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_EXPECTATION_VTABLE);
        this
    }
}

unsafe extern "C" fn shared_ptr_pointer_cardinality_interface_vtable_destroy(
    p0: *mut SharedPtrPointerCardinalityInterface,
) {
    SharedPtrPointerCardinalityInterface::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_cardinality_interface_vtable_delete(
    p0: *mut SharedPtrPointerCardinalityInterface,
) {
    SharedPtrPointerCardinalityInterface::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_cardinality_interface_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerCardinalityInterface,
) {
    SharedPtrPointerCardinalityInterface::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_pointer_cardinality_interface_vtable___get_deleter(
    p0: *const SharedPtrPointerCardinalityInterface,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_cardinality_interface_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerCardinalityInterface,
) {
    SharedPtrPointerCardinalityInterface::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_CARDINALITY_INTERFACE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableCardinalityInterface>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableCardinalityInterface {
        destroy: shared_ptr_pointer_cardinality_interface_vtable_destroy,
        delete: shared_ptr_pointer_cardinality_interface_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_cardinality_interface_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_cardinality_interface_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_cardinality_interface_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_expectation_vtable_destroy(p0: *mut SharedPtrPointerExpectation) {
    SharedPtrPointerExpectation::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_expectation_vtable_delete(p0: *mut SharedPtrPointerExpectation) {
    SharedPtrPointerExpectation::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_expectation_vtable___on_zero_shared(p0: *mut SharedPtrPointerExpectation) {
    SharedPtrPointerExpectation::__on_zero_shared_2::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_expectation_vtable___get_deleter(
    p0: *const SharedPtrPointerExpectation,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_expectation_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerExpectation) {
    SharedPtrPointerExpectation::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_EXPECTATION_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableExpectation>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableExpectation {
            destroy: shared_ptr_pointer_expectation_vtable_destroy,
            delete: shared_ptr_pointer_expectation_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_expectation_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_expectation_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_expectation_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

impl __shared_ptr_emplace<FrontendChannelImpl> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<FrontendChannelImpl>,
        __args: *mut TaskRunner,
        __args_2: i32,
        __args_3: *mut Isolate,
        __args_4: Local<Function>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_VTABLE);
        allocator_traits::<allocator<FrontendChannelImpl>>::construct_0_allocator::<
            *mut TaskRunner,
            i32,
            *mut Isolate,
            Local<Function>,
            *mut TaskRunner,
            i32,
            *mut Isolate,
            Local<Function>,
        >(
            allocator::<FrontendChannelImpl> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_vtable_destroy(p0: *mut __shared_ptr_emplace<FrontendChannelImpl>) {
    __shared_ptr_emplace::<FrontendChannelImpl>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable_delete(p0: *mut __shared_ptr_emplace<FrontendChannelImpl>) {
    __shared_ptr_emplace::<FrontendChannelImpl>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<FrontendChannelImpl>) {
    __shared_ptr_emplace::<FrontendChannelImpl>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<FrontendChannelImpl>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<FrontendChannelImpl>,
) {
    __shared_ptr_emplace::<FrontendChannelImpl>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<FrontendChannelImpl>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<FrontendChannelImpl> {
            destroy: shared_ptr_emplace_vtable_destroy,
            delete: shared_ptr_emplace_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_vtable___on_zero_shared_weak,
        },
    },));

impl shared_ptr<FrontendChannelImpl> {
    #[inline]
    pub unsafe fn __create_with_control_block_frontend_channel_impl(
        __p: *mut FrontendChannelImpl,
        __cntrl: *mut __shared_ptr_emplace<FrontendChannelImpl>,
    ) -> Self {
        let mut r = Self::new();
        let _r = rt::guard(&raw mut r);
        r.__ptr = __p;
        r.__cntrl = __cntrl as *mut __shared_weak_count;
        Self::__enable_weak_this(
            &raw mut r,
            if r.__ptr.is_null() {
                std::ptr::null_mut::<enable_shared_from_this<FrontendChannelImpl>>()
            } else {
                &raw mut (*r.__ptr).base_enable_shared_from_this
            },
            r.__ptr,
        );
        core::mem::forget(_r);
        r
    }
}

//
// std::allocate_shared and std::make_shared

pub unsafe fn __allocate_shared_impl(
    __alloc: allocator<FrontendChannelImpl>,
    __args: *mut TaskRunner,
    __args_2: i32,
    __args_3: *mut Isolate,
    __args_4: Local<Function>,
) -> shared_ptr<FrontendChannelImpl> {
    rt::object!(guard = AllocationGuardFrontendChannelImpl::construct_allocator_2(__alloc, 1));
    __shared_ptr_emplace::<FrontendChannelImpl>::construct(
        AllocationGuardFrontendChannelImpl::__get(guard),
        __alloc,
        __args,
        __args_2,
        __args_3,
        __args_4,
    );
    let control_block = AllocationGuardFrontendChannelImpl::__release_ptr(guard);
    <shared_ptr<FrontendChannelImpl>>::__create_with_control_block_frontend_channel_impl(
        __shared_ptr_emplace::<FrontendChannelImpl>::__get_elem(control_block),
        control_block,
    )
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_u32(
    __alloc: *mut allocator<pair<u32, u32>>,
    mut __first1: MapIteratorU32U32,
    __last1: MapIteratorU32U32,
    mut __first2: *mut pair<u32, u32>,
) -> *mut pair<u32, u32> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseU32PairU32>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseU32PairU32>,
        AllocatorDestroyRangeReverseU32PairU32,
    >(
        &raw mut guard, AllocatorDestroyRangeReverseU32PairU32::new(__alloc, &raw mut destruct_first, &raw mut __first2)
    );
    while ne::<u32, u32, TreeNodeU32U32>(__first1, __last1) {
        allocator_traits::<allocator<pair<u32, u32>>>::construct_pair::<u32>(
            *__alloc,
            __first2,
            *MapIteratorU32U32::deref(&raw const __first1),
        );
        MapIteratorU32U32::inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseU32PairU32>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_string(
    __alloc: *mut allocator<string>,
    mut __first1: *const *const i8,
    __last1: *const *const i8,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>,
        AllocatorDestroyRangeReverse<allocator<string>, *mut string>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<string>, *mut string>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<string>>::construct_string_string(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy(
    __alloc: *mut allocator<string>,
    __first1: *const *const i8,
    __last1: *const *const i8,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range = __unwrap_range::<*const *const i8>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_string(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut string>(__first2),
    );
    __rewrap_iter::<*mut string, *mut string, __unwrap_iter_impl<*mut string>>(__first2, result)
}

impl default_delete<stringstream> {
    #[inline]
    pub unsafe fn call_stringstream(self, __ptr: *mut stringstream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringstreamVtable)).delete)(__ptr);
        }
    }
}

impl UniquePtrFn {
    #[inline]
    pub unsafe fn destroy_worklist_segment(this: *mut Self) {
        Self::reset_worklist_segment(this, std::ptr::null_mut::<WorklistSegment<*mut SomeObject, 64>>());
    }

    #[inline]
    pub unsafe fn arrow_worklist_segment(self) -> *mut WorklistSegment<*mut SomeObject, 64> { self.__ptr }

    #[inline]
    pub unsafe fn reset_worklist_segment(this: *mut Self, __p: *mut WorklistSegment<*mut SomeObject, 64>) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            rt::known((*this).__deleter)(tmp);
        }
    }
}

impl unique_ptr<stringstream, default_delete<stringstream>> {
    #[inline]
    pub unsafe fn destroy_stringstream(this: *mut Self) {
        Self::reset_stringstream(this, std::ptr::null_mut::<stringstream>());
    }

    #[inline]
    pub unsafe fn reset_stringstream(this: *mut Self, __p: *mut stringstream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<stringstream> { _empty: 0, _of: std::marker::PhantomData }.call_stringstream(tmp);
        }
    }
}

impl UniquePtrDefaultDelete<string> {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr.is_null() }
}

impl unique_ptr<Isolate, IsolateDeleter> {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Isolate) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            IsolateDeleter { _empty: 0 }.call(tmp);
        }
    }
}

impl rt::Destroy for unique_ptr<AsyncTask, default_delete<AsyncTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncTask, default_delete<AsyncTask>>) {
        unique_ptr::<AsyncTask, default_delete<AsyncTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DispatchResponseTask, default_delete<DispatchResponseTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DispatchResponseTask, default_delete<DispatchResponseTask>>) {
        unique_ptr::<DispatchResponseTask, default_delete<DispatchResponseTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SyncTask, default_delete<SyncTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SyncTask, default_delete<SyncTask>>) {
        unique_ptr::<SyncTask, default_delete<SyncTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TaskWrapper, default_delete<TaskWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TaskWrapper, default_delete<TaskWrapper>>) {
        unique_ptr::<TaskWrapper, default_delete<TaskWrapper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDefaultDelete<CardinalityInterface> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDefaultDelete<CardinalityInterface>) {
        UniquePtrDefaultDelete::<CardinalityInterface>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFn) { UniquePtrFn::destroy_worklist_segment(this) }
}

impl rt::Destroy for unique_ptr_2<HashNodeTestSuite, __hash_node_destructor<allocator<HashNodeTestSuite>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeTestSuite, __hash_node_destructor<allocator<HashNodeTestSuite>>>,
    ) {
        <unique_ptr_2<HashNodeTestSuite, __hash_node_destructor<allocator<HashNodeTestSuite>>>>::destroy_7(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeCallReaction, __hash_node_destructor<allocator<HashNodeCallReaction>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeCallReaction, __hash_node_destructor<allocator<HashNodeCallReaction>>>,
    ) {
        <unique_ptr_2<HashNodeCallReaction, __hash_node_destructor<allocator<HashNodeCallReaction>>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy
    for unique_ptr_2<
        HashNodeInstructionStatisticsEntry,
        __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeInstructionStatisticsEntry,
            __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
        >,
    ) {
        <unique_ptr_2<
            HashNodeInstructionStatisticsEntry,
            __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
        >>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeMockObjectState, __tree_node_destructor<allocator<TreeNodeMockObjectState>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeMockObjectState, __tree_node_destructor<allocator<TreeNodeMockObjectState>>>,
    ) {
        <unique_ptr_2<TreeNodeMockObjectState, __tree_node_destructor<allocator<TreeNodeMockObjectState>>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeDevToolsSession, __tree_node_destructor<allocator<TreeNodeDevToolsSession>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeDevToolsSession, __tree_node_destructor<allocator<TreeNodeDevToolsSession>>>,
    ) {
        <unique_ptr_2<TreeNodeDevToolsSession, __tree_node_destructor<allocator<TreeNodeDevToolsSession>>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>>) {
        <unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>>>::destroy_9(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<allocator<TreeNodeU32I32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<allocator<TreeNodeU32I32>>>) {
        <unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<allocator<TreeNodeU32I32>>>>::destroy_3(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeTypeParameterizedTestSuiteInfo,
        __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeTypeParameterizedTestSuiteInfo,
            __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeTypeParameterizedTestSuiteInfo,
            __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>,
        >>::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrU16ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU16ValueType) { UniquePtrU16ValueType::destroy_4(this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair>) {
        <unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32Map, __tree_node_destructor<allocator<TreeNodeI32Map>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeI32Map, __tree_node_destructor<allocator<TreeNodeI32Map>>>) {
        <unique_ptr_2<TreeNodeI32Map, __tree_node_destructor<allocator<TreeNodeI32Map>>>>::destroy::<TreeNodeU32I32>(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrExpectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExpectation) { UniquePtrExpectation::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrUntypedFunctionMockerBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUntypedFunctionMockerBase) {
        UniquePtrUntypedFunctionMockerBase::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr<string, default_delete<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<string, default_delete<string>>) {
        unique_ptr::<string, default_delete<string>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Expectation, default_delete<Expectation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Expectation, default_delete<Expectation>>) {
        unique_ptr::<Expectation, default_delete<Expectation>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<*mut TestInfo, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<*mut TestInfo, *mut __destruct_n>) {
        <unique_ptr_2<*mut TestInfo, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<*mut TestInfo, __temporary_buffer_deleter<*mut TestInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<*mut TestInfo, __temporary_buffer_deleter<*mut TestInfo>>) {
        <unique_ptr_2<*mut TestInfo, __temporary_buffer_deleter<*mut TestInfo>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestAddFullBitsetTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestAddFullBitsetTest) {
        UniquePtrActiveSystemPagesTestAddFullBitsetTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestAddUnalignedRangeTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestAddUnalignedRangeTest) {
        UniquePtrActiveSystemPagesTestAddUnalignedRangeTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestAddTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestAddTest) {
        UniquePtrActiveSystemPagesTestAddTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestClearTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestClearTest) {
        UniquePtrActiveSystemPagesTestClearTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestReduceFullBitsetTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestReduceFullBitsetTest) {
        UniquePtrActiveSystemPagesTestReduceFullBitsetTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestReduceTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestReduceTest) {
        UniquePtrActiveSystemPagesTestReduceTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetInsertAndLookup1Test {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetInsertAndLookup1Test) {
        UniquePtrBasicSlotSetInsertAndLookup1Test::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetInsertAndLookup2Test {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetInsertAndLookup2Test) {
        UniquePtrBasicSlotSetInsertAndLookup2Test::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetIterateFromHalfwayTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetIterateFromHalfwayTest) {
        UniquePtrBasicSlotSetIterateFromHalfwayTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetIterateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetIterateTest) {
        UniquePtrBasicSlotSetIterateTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetRemoveRangeTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetRemoveRangeTest) {
        UniquePtrBasicSlotSetRemoveRangeTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetRemoveTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetRemoveTest) {
        UniquePtrBasicSlotSetRemoveTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestClearTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestClearTest) {
        UniquePtrBytesAndDurationTestClearTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestEmptyTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestEmptyTest) {
        UniquePtrBytesAndDurationTestEmptyTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestInitialAsAverageTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestInitialAsAverageTest) {
        UniquePtrBytesAndDurationTestInitialAsAverageTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestMakeBytesAndDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestMakeBytesAndDurationTest) {
        UniquePtrBytesAndDurationTestMakeBytesAndDurationTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestMaxSpeedTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestMaxSpeedTest) {
        UniquePtrBytesAndDurationTestMaxSpeedTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestMinSpeedTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestMinSpeedTest) {
        UniquePtrBytesAndDurationTestMinSpeedTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestRingBufferAverageTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestRingBufferAverageTest) {
        UniquePtrBytesAndDurationTestRingBufferAverageTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestSelectedDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestSelectedDurationTest) {
        UniquePtrBytesAndDurationTestSelectedDurationTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest,
    ) {
        UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest) {
        UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest) {
        UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest) {
        UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest) {
        UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest) {
        UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest) {
        UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest) {
        UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSmoothedBytesAndDurationUpdateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSmoothedBytesAndDurationUpdateTest) {
        UniquePtrSmoothedBytesAndDurationUpdateTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSmoothedBytesAndDurationZeroDeltaTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSmoothedBytesAndDurationZeroDeltaTest) {
        UniquePtrSmoothedBytesAndDurationZeroDeltaTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestClearTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestClearTest) {
        UniquePtrWorkListTestClearTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestCreateEmptyTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestCreateEmptyTest) {
        UniquePtrWorkListTestCreateEmptyTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestFlushToGlobalPopSegmentTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestFlushToGlobalPopSegmentTest) {
        UniquePtrWorkListTestFlushToGlobalPopSegmentTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestFlushToGlobalPushSegmentTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestFlushToGlobalPushSegmentTest) {
        UniquePtrWorkListTestFlushToGlobalPushSegmentTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestGlobalUpdateNullTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestGlobalUpdateNullTest) {
        UniquePtrWorkListTestGlobalUpdateNullTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestGlobalUpdateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestGlobalUpdateTest) {
        UniquePtrWorkListTestGlobalUpdateTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestLocalClearTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestLocalClearTest) {
        UniquePtrWorkListTestLocalClearTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestLocalPushPopTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestLocalPushPopTest) {
        UniquePtrWorkListTestLocalPushPopTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestLocalPushStaysPrivateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestLocalPushStaysPrivateTest) {
        UniquePtrWorkListTestLocalPushStaysPrivateTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestMergeGlobalPoolTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestMergeGlobalPoolTest) {
        UniquePtrWorkListTestMergeGlobalPoolTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestMultipleSegmentsStolenTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestMultipleSegmentsStolenTest) {
        UniquePtrWorkListTestMultipleSegmentsStolenTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentClearTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentClearTest) {
        UniquePtrWorkListTestSegmentClearTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentCreateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentCreateTest) {
        UniquePtrWorkListTestSegmentCreateTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentIsEmptyTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentIsEmptyTest) {
        UniquePtrWorkListTestSegmentIsEmptyTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentIsFullTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentIsFullTest) {
        UniquePtrWorkListTestSegmentIsFullTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentPushPopTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentPushPopTest) {
        UniquePtrWorkListTestSegmentPushPopTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentPushTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentPushTest) {
        UniquePtrWorkListTestSegmentPushTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentUpdateFalseTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentUpdateFalseTest) {
        UniquePtrWorkListTestSegmentUpdateFalseTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentUpdateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentUpdateTest) {
        UniquePtrWorkListTestSegmentUpdateTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSingleSegmentStealTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSingleSegmentStealTest) {
        UniquePtrWorkListTestSingleSegmentStealTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Inspectable, default_delete<Inspectable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Inspectable, default_delete<Inspectable>>) {
        unique_ptr::<Inspectable, default_delete<Inspectable>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StringBufferImpl, default_delete<StringBufferImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringBufferImpl, default_delete<StringBufferImpl>>) {
        unique_ptr::<StringBufferImpl, default_delete<StringBufferImpl>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExecuteStringTask, default_delete<ExecuteStringTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExecuteStringTask, default_delete<ExecuteStringTask>>) {
        unique_ptr::<ExecuteStringTask, default_delete<ExecuteStringTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExecuteWrappedStringTask, default_delete<ExecuteWrappedStringTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExecuteWrappedStringTask, default_delete<ExecuteWrappedStringTask>>) {
        unique_ptr::<ExecuteWrappedStringTask, default_delete<ExecuteWrappedStringTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SendMessageTask, default_delete<SendMessageTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SendMessageTask, default_delete<SendMessageTask>>) {
        unique_ptr::<SendMessageTask, default_delete<SendMessageTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SendMessageToBackendTask, default_delete<SendMessageToBackendTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SendMessageToBackendTask, default_delete<SendMessageToBackendTask>>) {
        unique_ptr::<SendMessageToBackendTask, default_delete<SendMessageToBackendTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SetTimeoutTask, default_delete<SetTimeoutTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SetTimeoutTask, default_delete<SetTimeoutTask>>) {
        unique_ptr::<SetTimeoutTask, default_delete<SetTimeoutTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>) {
        unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<WasmModule, default_delete<WasmModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmModule, default_delete<WasmModule>>) {
        unique_ptr::<WasmModule, default_delete<WasmModule>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<FuzzerSupport, default_delete<FuzzerSupport>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FuzzerSupport, default_delete<FuzzerSupport>>) {
        unique_ptr::<FuzzerSupport, default_delete<FuzzerSupport>>::destroy_2::<()>(this)
    }
}

impl UniquePtrArray_2<[i8; 0], *const i8> {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr.is_null() }
}

impl rt::Destroy for UniquePtrArray_2<[*mut Node; 0], *mut *mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[*mut Node; 0], *mut *mut Node>) {
        UniquePtrArray_2::<[*mut Node; 0], *mut *mut Node>::destroy(this)
    }
}

#[inline]
pub unsafe fn eq_i8(__x: UniquePtrArray_2<[i8; 0], *const i8>, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn eq_string(__x: UniquePtrDefaultDelete<string>, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn make_unique_sync_task(
    __args: *mut Semaphore,
    __args_2: *mut function<*const __policy_storage, *mut InspectorIsolateData>,
) -> unique_ptr<SyncTask, default_delete<SyncTask>> {
    unique_ptr::<SyncTask, default_delete<SyncTask>>::with_p(rt::new_at(
        rt::operator_new(size_of::<SyncTask>()) as *mut SyncTask,
        SyncTask::new(
            __args,
            &mut rt::scoped(function::<*const __policy_storage, *mut InspectorIsolateData>::new_copy(__args_2)).0,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_task_wrapper(
    __args: *mut function<*const __policy_storage, *mut InspectorIsolateData>,
    __args_2: *mut *mut TaskRunner,
    __args_3: *mut unique_ptr<DispatchResponseTask, default_delete<DispatchResponseTask>>,
) -> unique_ptr<TaskWrapper, default_delete<TaskWrapper>> {
    unique_ptr::<TaskWrapper, default_delete<TaskWrapper>>::with_p(rt::new_at(
        rt::operator_new(size_of::<TaskWrapper>()) as *mut TaskWrapper,
        TaskWrapper::new(
            &mut rt::scoped(function::<*const __policy_storage, *mut InspectorIsolateData>::new_move(__args)).0,
            *__args_2,
            unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr::<
                unique_ptr<DispatchResponseTask, default_delete<DispatchResponseTask>>,
                DispatchResponseTask,
            >(__args_3),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_send_message_task(
    __args: *mut shared_ptr<FrontendChannelImpl>,
    __args_2: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
) -> unique_ptr<SendMessageTask, default_delete<SendMessageTask>> {
    unique_ptr::<SendMessageTask, default_delete<SendMessageTask>>::with_p(rt::new_at(
        rt::operator_new(size_of::<SendMessageTask>()) as *mut SendMessageTask,
        SendMessageTask::new(
            <shared_ptr<FrontendChannelImpl>>::new_move(__args),
            unique_ptr::<StringBuffer, default_delete<StringBuffer>>::new_move(__args_2),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_i32(
    argc: *mut i32,
    argv: *mut *mut *mut i8,
) -> unique_ptr<FuzzerSupport, default_delete<FuzzerSupport>> {
    let p = rt::operator_new(size_of::<FuzzerSupport>()) as *mut FuzzerSupport;
    FuzzerSupport::construct(p, argc, argv);
    unique_ptr::with_p(p)
}
