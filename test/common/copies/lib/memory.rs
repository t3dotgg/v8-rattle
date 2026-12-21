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

use std::marker::PhantomData;
use std::ptr;
use crate::imports::__get_deleter;
use crate::include::v8_function::Function;
use crate::include::v8_inspector::{StringBuffer, V8InspectorChannel};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_locker::Locker;
use crate::lib::filesystem::path;
use crate::lib::fstream::ofstream;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::hash_table::{
    HashNodeCallReaction, HashNodeInstructionStatisticsEntry, HashNodeTestSuite, __hash_node_destructor,
};
use crate::lib::map::{MapIteratorU32U32, ne};
use crate::lib::memory::{
    AllocationGuardFrontendChannelImpl, AllocationGuardI8Pair, AllocationGuardU16,
    AllocatorDestroyRangeReverseU32PairU32, SharedPtrEmplaceVtable, SharedPtrPointerCardinalityInterface,
    SharedPtrPointerExpectation, SharedPtrPointerVtableCardinalityInterface, SharedPtrPointerVtableExpectation,
    UniquePtrActiveSystemPagesTestAddFullBitsetTest, UniquePtrActiveSystemPagesTestAddTest,
    UniquePtrActiveSystemPagesTestAddUnalignedRangeTest, UniquePtrActiveSystemPagesTestClearTest,
    UniquePtrActiveSystemPagesTestReduceFullBitsetTest, UniquePtrActiveSystemPagesTestReduceTest,
    UniquePtrBasicSlotSetInsertAndLookup1Test, UniquePtrBasicSlotSetInsertAndLookup2Test,
    UniquePtrBasicSlotSetIterateFromHalfwayTest, UniquePtrBasicSlotSetIterateTest,
    UniquePtrBasicSlotSetRemoveRangeTest, UniquePtrBasicSlotSetRemoveTest, UniquePtrBytesAndDurationTestClearTest,
    UniquePtrBytesAndDurationTestEmptyTest, UniquePtrBytesAndDurationTestInitialAsAverageTest,
    UniquePtrBytesAndDurationTestMakeBytesAndDurationTest, UniquePtrBytesAndDurationTestMaxSpeedTest,
    UniquePtrBytesAndDurationTestMinSpeedTest, UniquePtrBytesAndDurationTestRingBufferAverageTest,
    UniquePtrBytesAndDurationTestSelectedDurationTest, UniquePtrExpectation, UniquePtrFn,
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
    UniquePtrWorkListTestMultipleSegmentsStolenTest, UniquePtrWorkListTestPushNewestPopNewestTest,
    UniquePtrWorkListTestPushNewestPublishesOldestTest, UniquePtrWorkListTestSegmentClearTest,
    UniquePtrWorkListTestSegmentCreateTest, UniquePtrWorkListTestSegmentIsEmptyTest,
    UniquePtrWorkListTestSegmentIsFullTest, UniquePtrWorkListTestSegmentPushPopTest,
    UniquePtrWorkListTestSegmentPushTest, UniquePtrWorkListTestSegmentUpdateFalseTest,
    UniquePtrWorkListTestSegmentUpdateTest, UniquePtrWorkListTestShareOldestSegmentTest,
    UniquePtrWorkListTestShareOldestTest, UniquePtrWorkListTestSingleSegmentStealTest, __destruct_n,
    __shared_ptr_emplace, __shared_weak_count, __temporary_buffer_deleter, allocator, allocator_traits,
    construct_at_with_value, default_delete, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
    unique_ptr_2,
};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeDeleterU32U32Pair, TreeNodeContext, TreeNodeDevToolsSession, TreeNodeI32Map, TreeNodeMockObjectState,
    TreeNodeTypeParameterizedTestSuiteInfo, TreeNodeU32I32, TreeNodeU32U32, __tree_node, __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::{
    PairU16Const, __exception_guard_noexceptions, __make_exception_guard, pair, piecewise_construct_t,
};
use crate::lib::vector::vector;
use crate::opaque::ValueTypeModuleU16;
use crate::src::bigint::bigint::{Processor, ProcessorDestroyer};
use crate::src::heap::base::worklist::WorklistSegment;
use crate::src::wasm::wasm_module::WasmModule;
use crate::test_::common::copies::lib::sstream::StringstreamVtable;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::test_::inspector::frontend_channel::{FrontendChannelImpl, SendMessageTask};
use crate::test_::inspector::isolate_data::{
    Inspectable, InspectorIsolateData, IsolateDeleter, SetupGlobalTask, StringBufferImpl,
};
use crate::test_::inspector::task_runner::{TaskRunner, TaskRunnerTask};
use crate::test_::inspector::tasks::{
    AsyncTask, DispatchResponseTask, ExecuteStringTask, ExecuteWrappedStringTask, SendMessageToBackendTask,
    SetTimeoutTask, SyncTask, TaskWrapper,
};
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::CardinalityInterface;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestInfo, TestProperty, TestSuite};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTestFactory, InternalRunDeathTestFlag,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::src::gtest_internal::{
    AbstractSocketWriter, GTestFlagSaver, TraceInfo,
};
use rt::{Place as _, Ptr, Text as _};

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
    unsafe fn destroy(this: *mut AllocationGuardI8Pair) { AllocationGuardI8Pair::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardU16) { AllocationGuardU16::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardFrontendChannelImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardFrontendChannelImpl) {
        AllocationGuardFrontendChannelImpl::destroy(&*this)
    }
}

impl allocator_traits<allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>> {
    #[inline]
    pub unsafe fn construct_u16(
        p1: allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>,
        __p: Ptr<PairU16Const>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<vector<u16, allocator<u16>>>>,
        __args_3: tuple_0,
    ) {
        __construct_at_piecewise_construct_t(__p, __args, __args_2, __args_3);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_string(
    __location: Ptr<HashNodeTestSuite>,
    __hash: usize,
    __na: allocator<HashNodeTestSuite>,
    __args: Ptr<string>,
    __args_2: Ptr<Ptr<TestSuite>>,
) -> Ptr<HashNodeTestSuite> {
    __location.construct_test_suite(__hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_u16(
    __location: Ptr<__tree_node<ValueTypeModuleU16, PairU16Const>>,
    __na: allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<Ptr<vector<u16, allocator<u16>>>>,
    __args_3: tuple_0,
) -> Ptr<__tree_node<ValueTypeModuleU16, PairU16Const>> {
    __location.construct_u16(__na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_ofstream(__location: Ptr<ofstream>, __s: Ptr<i8>, __mode: u32) -> Ptr<ofstream> {
    __location.construct_with_c_str(__s, __mode);
    __location
}

#[inline]
pub unsafe fn construct_at_locker(__location: Ptr<Locker>, isolate: Ptr<Isolate>) -> Ptr<Locker> {
    __location.construct(isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_frontend_channel_impl(
    __location: Ptr<FrontendChannelImpl>,
    task_runner: Ptr<TaskRunner>,
    context_group_id: i32,
    isolate: Ptr<Isolate>,
    function: Local<Function>,
) -> Ptr<FrontendChannelImpl> {
    __location.construct(task_runner, context_group_id, isolate, function);
    __location
}

#[inline]
pub unsafe fn __construct_at_f64(__location: Ptr<f64>) -> Ptr<f64> { construct_at_with_value(__location, 0.0) }

#[inline]
pub unsafe fn __construct_at_i32(
    __location: Ptr<HashNodeTestSuite>,
    __args: i32,
    __args_2: allocator<HashNodeTestSuite>,
    __args_3: Ptr<string>,
    __args_4: Ptr<Ptr<TestSuite>>,
) -> Ptr<HashNodeTestSuite> {
    construct_at_string(__location, __args as usize, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_usize(
    __location: Ptr<HashNodeTestSuite>,
    __args: usize,
    __args_2: allocator<HashNodeTestSuite>,
    __args_3: Ptr<string>,
    __args_4: Ptr<Ptr<TestSuite>>,
) -> Ptr<HashNodeTestSuite> {
    construct_at_string(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_u16(
    __location: Ptr<__tree_node<ValueTypeModuleU16, PairU16Const>>,
    __args: allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<Ptr<vector<u16, allocator<u16>>>>,
    __args_4: tuple_0,
) -> Ptr<__tree_node<ValueTypeModuleU16, PairU16Const>> {
    construct_at_u16(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_path(__location: Ptr<path>, __args: Ptr<path>) -> Ptr<path> {
    construct_at_with_value(__location, path::new_move(__args))
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t(
    __location: Ptr<PairU16Const>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<Ptr<vector<u16, allocator<u16>>>>,
    __args_3: tuple_0,
) -> Ptr<PairU16Const> {
    construct_at_with_value(__location, PairU16Const::with_pc_module(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __construct_at_test_part_result(
    __location: Ptr<TestPartResult>,
    __args: Ptr<TestPartResult>,
) -> Ptr<TestPartResult> {
    construct_at_with_value(__location, TestPartResult::new_move(__args))
}

#[inline]
pub unsafe fn __construct_at_test_property(
    __location: Ptr<TestProperty>,
    __args: Ptr<TestProperty>,
) -> Ptr<TestProperty> {
    construct_at_with_value(__location, TestProperty::new_move(__args))
}

#[inline]
pub unsafe fn __construct_at_trace_info(__location: Ptr<TraceInfo>, __args: Ptr<TraceInfo>) -> Ptr<TraceInfo> {
    construct_at_with_value(__location, TraceInfo::new_copy(__args))
}

#[inline]
pub unsafe fn __construct_at_edit_type(__location: Ptr<EditType>) -> Ptr<EditType> {
    construct_at_with_value(__location, EditType::Match)
}

#[inline]
pub unsafe fn __construct_at_isolate(__location: Ptr<Locker>, __args: Ptr<Isolate>) -> Ptr<Locker> {
    construct_at_locker(__location, __args)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_path(__loc: Ptr<path>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_expectation(__loc: Ptr<Expectation>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_test_part_result(__loc: Ptr<TestPartResult>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_test_property(__loc: Ptr<TestProperty>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_trace_info(__loc: Ptr<TraceInfo>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_frontend_channel_impl(__loc: Ptr<FrontendChannelImpl>) { __loc.dyn_destroy(); }

impl SharedPtrPointerCardinalityInterface {
    #[inline]
    pub unsafe fn new_cardinality_interface(
        __p: Ptr<CardinalityInterface>,
        __d: shared_ptr_shared_ptr_default_delete<CardinalityInterface, CardinalityInterface>,
        __a: allocator<CardinalityInterface>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_CARDINALITY_INTERFACE_VTABLE));
        this
    }
}

impl SharedPtrPointerExpectation {
    #[inline]
    pub unsafe fn new_expectation(
        __p: Ptr<Expectation>,
        __d: shared_ptr_shared_ptr_default_delete<Expectation, Expectation>,
        __a: allocator<Expectation>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_EXPECTATION_VTABLE));
        this
    }
}

unsafe extern "C" fn shared_ptr_pointer_cardinality_interface_vtable_destroy(
    p0: *mut SharedPtrPointerCardinalityInterface,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_cardinality_interface_vtable_delete(
    p0: *mut SharedPtrPointerCardinalityInterface,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_cardinality_interface_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerCardinalityInterface,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_CARDINALITY_INTERFACE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableCardinalityInterface>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableCardinalityInterface {
        destroy: shared_ptr_pointer_cardinality_interface_vtable_destroy,
        delete: shared_ptr_pointer_cardinality_interface_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_cardinality_interface_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_cardinality_interface_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_cardinality_interface_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_expectation_vtable_destroy(p0: *mut SharedPtrPointerExpectation) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_expectation_vtable_delete(p0: *mut SharedPtrPointerExpectation) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_expectation_vtable___on_zero_shared(p0: *mut SharedPtrPointerExpectation) {
    (*p0).__on_zero_shared::<()>()
}
unsafe extern "C" fn shared_ptr_pointer_expectation_vtable___get_deleter(
    p0: *const SharedPtrPointerExpectation,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_expectation_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerExpectation) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_EXPECTATION_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableExpectation>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableExpectation {
            destroy: shared_ptr_pointer_expectation_vtable_destroy,
            delete: shared_ptr_pointer_expectation_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_expectation_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_expectation_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_expectation_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

impl __shared_ptr_emplace<FrontendChannelImpl> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<FrontendChannelImpl>,
        __args: Ptr<TaskRunner>,
        __args_2: i32,
        __args_3: Ptr<Isolate>,
        __args_4: Local<Function>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_VTABLE));
        allocator_traits::<allocator<FrontendChannelImpl>>::construct_with_4_args_allocator_ref::<
            Ptr<TaskRunner>,
            i32,
            Ptr<Isolate>,
            Local<Function>,
            Ptr<TaskRunner>,
            i32,
            Ptr<Isolate>,
            Local<Function>,
        >(
            allocator::<FrontendChannelImpl> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_vtable_destroy(p0: *mut __shared_ptr_emplace<FrontendChannelImpl>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_vtable_delete(p0: *mut __shared_ptr_emplace<FrontendChannelImpl>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<FrontendChannelImpl>) {
    (*p0).__on_zero_shared()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<FrontendChannelImpl>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
        __p: Ptr<FrontendChannelImpl>,
        __cntrl: Ptr<__shared_ptr_emplace<FrontendChannelImpl>>,
    ) -> Self {
        let mut r = Self::new();
        let _r = rt::guard(r.p());
        r.__ptr = __p;
        r.__cntrl = __cntrl.cast();
        r.__enable_weak_this(
            if r.__ptr.is_null() {
                Ptr::null()
            } else {
                r.__ptr.cast::<u8>().add(size_of::<V8InspectorChannel>()).cast()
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
    __args: Ptr<TaskRunner>,
    __args_2: i32,
    __args_3: Ptr<Isolate>,
    __args_4: Local<Function>,
) -> shared_ptr<FrontendChannelImpl> {
    rt::object!(guard = AllocationGuardFrontendChannelImpl::construct_allocator(__alloc, 1));
    guard.__get().construct(__alloc, __args, __args_2, __args_3, __args_4);
    let control_block = guard.__release_ptr();
    <shared_ptr<FrontendChannelImpl>>::__create_with_control_block_frontend_channel_impl(
        control_block.__get_elem(),
        control_block,
    )
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl(
    __alloc: Ptr<allocator<pair<u32, u32>>>,
    __first1: MapIteratorU32U32,
    __last1: MapIteratorU32U32,
    mut __first2: Ptr<pair<u32, u32>>,
) -> Ptr<pair<u32, u32>> {
    let mut destruct_first = __first2;
    rt::local!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseU32PairU32>, mut guard = __make_exception_guard::<AllocatorDestroyRangeReverseU32PairU32, __exception_guard_noexceptions<AllocatorDestroyRangeReverseU32PairU32>>(AllocatorDestroyRangeReverseU32PairU32::new(__alloc, destruct_first.p(), __first2.p())));
    while ne(__first1, __last1) {
        allocator_traits::construct_with_arg_pair(*__alloc, __first2, *__first1.deref());
        __first1.inc();
        __first2 = __first2.add(1);
    }
    guard.__complete();
    __first2
}

impl default_delete<AsyncTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AsyncTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DispatchResponseTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DispatchResponseTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SyncTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SyncTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TaskWrapper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TaskWrapper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CardinalityInterface> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CardinalityInterface>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<stringstream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<stringstream>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<StringstreamVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<Expectation> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Expectation>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DeathTestFactory> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DeathTestFactory>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<GTestFlagSaver> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GTestFlagSaver>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<InternalRunDeathTestFlag> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<InternalRunDeathTestFlag>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<AbstractSocketWriter> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AbstractSocketWriter>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Inspectable> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Inspectable>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StringBufferImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StringBufferImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExecuteStringTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExecuteStringTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExecuteWrappedStringTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExecuteWrappedStringTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SendMessageTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SendMessageTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SetupGlobalTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SetupGlobalTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<InspectorIsolateData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<InspectorIsolateData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SendMessageToBackendTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SendMessageToBackendTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SetTimeoutTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SetTimeoutTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TaskRunnerTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TaskRunnerTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WasmModule> {
    #[inline]
    pub unsafe fn call_wasm_module(self, __ptr: Ptr<WasmModule>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<FuzzerSupport> {
    #[inline]
    pub unsafe fn call_fuzzer_support(self, __ptr: Ptr<FuzzerSupport>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl UniquePtrFn {
    #[inline]
    pub unsafe fn arrow_worklist_segment(self) -> Ptr<WorklistSegment<Ptr<SomeObject>, 64>> { self.__ptr }

    #[inline]
    pub unsafe fn reset_worklist_segment(&self, __p: Ptr<WorklistSegment<Ptr<SomeObject>, 64>>) {
        let tmp = self.__ptr;
        self.m().__ptr = __p;
        if !tmp.is_null() {
            rt::known(self.__deleter)(tmp.raw());
        }
    }
}

impl unique_ptr<Isolate, IsolateDeleter> {
    #[inline]
    pub unsafe fn reset(&self, __p: Ptr<Isolate>) {
        let tmp = self.__ptr;
        self.m().__ptr = __p;
        if !tmp.is_null() {
            IsolateDeleter { _empty: 0 }.call(tmp);
        }
    }
}

impl unique_ptr<Processor, ProcessorDestroyer> {
    #[inline]
    pub unsafe fn reset(&self, __p: Ptr<Processor>) {
        let tmp = self.__ptr;
        self.m().__ptr = __p;
        if !tmp.is_null() {
            self.__ptr.p().cast::<ProcessorDestroyer>().call(tmp);
        }
    }
}

impl rt::Destroy for unique_ptr<AsyncTask, default_delete<AsyncTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AsyncTask, default_delete<AsyncTask>>) {
        unique_ptr::<AsyncTask, default_delete<AsyncTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DispatchResponseTask, default_delete<DispatchResponseTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DispatchResponseTask, default_delete<DispatchResponseTask>>) {
        unique_ptr::<DispatchResponseTask, default_delete<DispatchResponseTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SyncTask, default_delete<SyncTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SyncTask, default_delete<SyncTask>>) {
        unique_ptr::<SyncTask, default_delete<SyncTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TaskWrapper, default_delete<TaskWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TaskWrapper, default_delete<TaskWrapper>>) {
        unique_ptr::<TaskWrapper, default_delete<TaskWrapper>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CardinalityInterface, default_delete<CardinalityInterface>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CardinalityInterface, default_delete<CardinalityInterface>>) {
        unique_ptr::<CardinalityInterface, default_delete<CardinalityInterface>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFn) { UniquePtrFn::destroy(&*this) }
}

rt::leads!(UniquePtrFn => WorklistSegment<Ptr<SomeObject>, 64>, |this| this.arrow_worklist_segment());

impl rt::Destroy for unique_ptr_2<HashNodeTestSuite, __hash_node_destructor<allocator<HashNodeTestSuite>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeTestSuite, __hash_node_destructor<allocator<HashNodeTestSuite>>>,
    ) {
        <unique_ptr_2<HashNodeTestSuite, __hash_node_destructor<allocator<HashNodeTestSuite>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeTestSuite, __hash_node_destructor<allocator<HashNodeTestSuite>>> => HashNodeTestSuite, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeCallReaction, __hash_node_destructor<allocator<HashNodeCallReaction>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeCallReaction, __hash_node_destructor<allocator<HashNodeCallReaction>>>,
    ) {
        <unique_ptr_2<HashNodeCallReaction, __hash_node_destructor<allocator<HashNodeCallReaction>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeCallReaction, __hash_node_destructor<allocator<HashNodeCallReaction>>> => HashNodeCallReaction, |this| this.arrow());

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
        >>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeInstructionStatisticsEntry, __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>> => HashNodeInstructionStatisticsEntry, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeMockObjectState, __tree_node_destructor<allocator<TreeNodeMockObjectState>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeMockObjectState, __tree_node_destructor<allocator<TreeNodeMockObjectState>>>,
    ) {
        <unique_ptr_2<TreeNodeMockObjectState, __tree_node_destructor<allocator<TreeNodeMockObjectState>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeMockObjectState, __tree_node_destructor<allocator<TreeNodeMockObjectState>>> => TreeNodeMockObjectState, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeDevToolsSession, __tree_node_destructor<allocator<TreeNodeDevToolsSession>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeDevToolsSession, __tree_node_destructor<allocator<TreeNodeDevToolsSession>>>,
    ) {
        <unique_ptr_2<TreeNodeDevToolsSession, __tree_node_destructor<allocator<TreeNodeDevToolsSession>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeDevToolsSession, __tree_node_destructor<allocator<TreeNodeDevToolsSession>>> => TreeNodeDevToolsSession, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>>) {
        <unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeContext, __tree_node_destructor<allocator<TreeNodeContext>>> => TreeNodeContext, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<allocator<TreeNodeU32I32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<allocator<TreeNodeU32I32>>>) {
        <unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<allocator<TreeNodeU32I32>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeU32I32, __tree_node_destructor<allocator<TreeNodeU32I32>>> => TreeNodeU32I32, |this| this.arrow());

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
        >>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeTypeParameterizedTestSuiteInfo, __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>> => TreeNodeTypeParameterizedTestSuiteInfo, |this| this.arrow());

impl rt::Destroy for UniquePtrU16ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU16ValueType) { UniquePtrU16ValueType::destroy(&*this) }
}

rt::leads!(UniquePtrU16ValueType => __tree_node<ValueTypeModuleU16, PairU16Const>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair>) {
        <unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32Map, __tree_node_destructor<allocator<TreeNodeI32Map>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeI32Map, __tree_node_destructor<allocator<TreeNodeI32Map>>>) {
        <unique_ptr_2<TreeNodeI32Map, __tree_node_destructor<allocator<TreeNodeI32Map>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32Map, __tree_node_destructor<allocator<TreeNodeI32Map>>> => TreeNodeI32Map, |this| this.arrow());

impl rt::Destroy for UniquePtrExpectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExpectation) { UniquePtrExpectation::destroy(&*this) }
}

rt::leads!(UniquePtrExpectation => __tree_node<Expectation, Expectation>, |this| this.arrow());

impl rt::Destroy for UniquePtrUntypedFunctionMockerBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUntypedFunctionMockerBase) {
        UniquePtrUntypedFunctionMockerBase::destroy_3(&*this)
    }
}

rt::leads!(UniquePtrUntypedFunctionMockerBase => __tree_node<Ptr<UntypedFunctionMockerBase>, Ptr<UntypedFunctionMockerBase>>, |this| this.arrow());

impl rt::Destroy for unique_ptr<string, default_delete<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<string, default_delete<string>>) {
        unique_ptr::<string, default_delete<string>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Expectation, default_delete<Expectation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Expectation, default_delete<Expectation>>) {
        unique_ptr::<Expectation, default_delete<Expectation>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<Ptr<TestInfo>, Ptr<__destruct_n>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<Ptr<TestInfo>, Ptr<__destruct_n>>) {
        <unique_ptr_2<Ptr<TestInfo>, Ptr<__destruct_n>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<Ptr<TestInfo>, __temporary_buffer_deleter<Ptr<TestInfo>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<Ptr<TestInfo>, __temporary_buffer_deleter<Ptr<TestInfo>>>) {
        <unique_ptr_2<Ptr<TestInfo>, __temporary_buffer_deleter<Ptr<TestInfo>>>>::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestAddFullBitsetTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestAddFullBitsetTest) {
        UniquePtrActiveSystemPagesTestAddFullBitsetTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestAddUnalignedRangeTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestAddUnalignedRangeTest) {
        UniquePtrActiveSystemPagesTestAddUnalignedRangeTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestAddTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestAddTest) {
        UniquePtrActiveSystemPagesTestAddTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestClearTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestClearTest) {
        UniquePtrActiveSystemPagesTestClearTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestReduceFullBitsetTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestReduceFullBitsetTest) {
        UniquePtrActiveSystemPagesTestReduceFullBitsetTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPagesTestReduceTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPagesTestReduceTest) {
        UniquePtrActiveSystemPagesTestReduceTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetInsertAndLookup1Test {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetInsertAndLookup1Test) {
        UniquePtrBasicSlotSetInsertAndLookup1Test::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetInsertAndLookup2Test {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetInsertAndLookup2Test) {
        UniquePtrBasicSlotSetInsertAndLookup2Test::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetIterateFromHalfwayTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetIterateFromHalfwayTest) {
        UniquePtrBasicSlotSetIterateFromHalfwayTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetIterateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetIterateTest) {
        UniquePtrBasicSlotSetIterateTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetRemoveRangeTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetRemoveRangeTest) {
        UniquePtrBasicSlotSetRemoveRangeTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBasicSlotSetRemoveTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicSlotSetRemoveTest) {
        UniquePtrBasicSlotSetRemoveTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestClearTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestClearTest) {
        UniquePtrBytesAndDurationTestClearTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestEmptyTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestEmptyTest) {
        UniquePtrBytesAndDurationTestEmptyTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestInitialAsAverageTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestInitialAsAverageTest) {
        UniquePtrBytesAndDurationTestInitialAsAverageTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestMakeBytesAndDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestMakeBytesAndDurationTest) {
        UniquePtrBytesAndDurationTestMakeBytesAndDurationTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestMaxSpeedTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestMaxSpeedTest) {
        UniquePtrBytesAndDurationTestMaxSpeedTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestMinSpeedTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestMinSpeedTest) {
        UniquePtrBytesAndDurationTestMinSpeedTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestRingBufferAverageTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestRingBufferAverageTest) {
        UniquePtrBytesAndDurationTestRingBufferAverageTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBytesAndDurationTestSelectedDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytesAndDurationTestSelectedDurationTest) {
        UniquePtrBytesAndDurationTestSelectedDurationTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest,
    ) {
        UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest) {
        UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest) {
        UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest) {
        UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest) {
        UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest) {
        UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest) {
        UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest) {
        UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for UniquePtrSmoothedBytesAndDurationUpdateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSmoothedBytesAndDurationUpdateTest) {
        UniquePtrSmoothedBytesAndDurationUpdateTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrSmoothedBytesAndDurationZeroDeltaTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSmoothedBytesAndDurationZeroDeltaTest) {
        UniquePtrSmoothedBytesAndDurationZeroDeltaTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestClearTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestClearTest) {
        UniquePtrWorkListTestClearTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestCreateEmptyTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestCreateEmptyTest) {
        UniquePtrWorkListTestCreateEmptyTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestFlushToGlobalPopSegmentTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestFlushToGlobalPopSegmentTest) {
        UniquePtrWorkListTestFlushToGlobalPopSegmentTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestFlushToGlobalPushSegmentTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestFlushToGlobalPushSegmentTest) {
        UniquePtrWorkListTestFlushToGlobalPushSegmentTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestGlobalUpdateNullTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestGlobalUpdateNullTest) {
        UniquePtrWorkListTestGlobalUpdateNullTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestGlobalUpdateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestGlobalUpdateTest) {
        UniquePtrWorkListTestGlobalUpdateTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestLocalClearTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestLocalClearTest) {
        UniquePtrWorkListTestLocalClearTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestLocalPushPopTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestLocalPushPopTest) {
        UniquePtrWorkListTestLocalPushPopTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestLocalPushStaysPrivateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestLocalPushStaysPrivateTest) {
        UniquePtrWorkListTestLocalPushStaysPrivateTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestMergeGlobalPoolTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestMergeGlobalPoolTest) {
        UniquePtrWorkListTestMergeGlobalPoolTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestMultipleSegmentsStolenTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestMultipleSegmentsStolenTest) {
        UniquePtrWorkListTestMultipleSegmentsStolenTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestPushNewestPopNewestTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestPushNewestPopNewestTest) {
        UniquePtrWorkListTestPushNewestPopNewestTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestPushNewestPublishesOldestTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestPushNewestPublishesOldestTest) {
        UniquePtrWorkListTestPushNewestPublishesOldestTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentClearTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentClearTest) {
        UniquePtrWorkListTestSegmentClearTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentCreateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentCreateTest) {
        UniquePtrWorkListTestSegmentCreateTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentIsEmptyTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentIsEmptyTest) {
        UniquePtrWorkListTestSegmentIsEmptyTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentIsFullTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentIsFullTest) {
        UniquePtrWorkListTestSegmentIsFullTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentPushPopTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentPushPopTest) {
        UniquePtrWorkListTestSegmentPushPopTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentPushTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentPushTest) {
        UniquePtrWorkListTestSegmentPushTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentUpdateFalseTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentUpdateFalseTest) {
        UniquePtrWorkListTestSegmentUpdateFalseTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSegmentUpdateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSegmentUpdateTest) {
        UniquePtrWorkListTestSegmentUpdateTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestShareOldestSegmentTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestShareOldestSegmentTest) {
        UniquePtrWorkListTestShareOldestSegmentTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestShareOldestTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestShareOldestTest) {
        UniquePtrWorkListTestShareOldestTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWorkListTestSingleSegmentStealTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkListTestSingleSegmentStealTest) {
        UniquePtrWorkListTestSingleSegmentStealTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Inspectable, default_delete<Inspectable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Inspectable, default_delete<Inspectable>>) {
        unique_ptr::<Inspectable, default_delete<Inspectable>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StringBufferImpl, default_delete<StringBufferImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringBufferImpl, default_delete<StringBufferImpl>>) {
        unique_ptr::<StringBufferImpl, default_delete<StringBufferImpl>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExecuteStringTask, default_delete<ExecuteStringTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExecuteStringTask, default_delete<ExecuteStringTask>>) {
        unique_ptr::<ExecuteStringTask, default_delete<ExecuteStringTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExecuteWrappedStringTask, default_delete<ExecuteWrappedStringTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExecuteWrappedStringTask, default_delete<ExecuteWrappedStringTask>>) {
        unique_ptr::<ExecuteWrappedStringTask, default_delete<ExecuteWrappedStringTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<SendMessageTask, default_delete<SendMessageTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SendMessageTask, default_delete<SendMessageTask>>) {
        unique_ptr::<SendMessageTask, default_delete<SendMessageTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SendMessageToBackendTask, default_delete<SendMessageToBackendTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SendMessageToBackendTask, default_delete<SendMessageToBackendTask>>) {
        unique_ptr::<SendMessageToBackendTask, default_delete<SendMessageToBackendTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<SetTimeoutTask, default_delete<SetTimeoutTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SetTimeoutTask, default_delete<SetTimeoutTask>>) {
        unique_ptr::<SetTimeoutTask, default_delete<SetTimeoutTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>) {
        unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<WasmModule, default_delete<WasmModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmModule, default_delete<WasmModule>>) {
        unique_ptr::<WasmModule, default_delete<WasmModule>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FuzzerSupport, default_delete<FuzzerSupport>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FuzzerSupport, default_delete<FuzzerSupport>>) {
        unique_ptr::<FuzzerSupport, default_delete<FuzzerSupport>>::destroy::<(), (), (), ()>(&*this)
    }
}

#[inline]
pub unsafe fn make_unique_task_wrapper(
    __args: Ptr<function<*const __policy_storage, *mut InspectorIsolateData>>,
    __args_2: Ptr<Ptr<TaskRunner>>,
    __args_3: Ptr<unique_ptr<DispatchResponseTask, default_delete<DispatchResponseTask>>>,
) -> unique_ptr<TaskWrapper, default_delete<TaskWrapper>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<TaskWrapper>()).cast::<TaskWrapper>(),
        TaskWrapper::new(
            Ptr::to(&mut rt::scoped(function::new_move(__args)).0),
            *__args_2,
            unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr(__args_3),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_send_message_task(
    __args: Ptr<shared_ptr<FrontendChannelImpl>>,
    __args_2: Ptr<unique_ptr<StringBuffer, default_delete<StringBuffer>>>,
) -> unique_ptr<SendMessageTask, default_delete<SendMessageTask>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<SendMessageTask>()).cast::<SendMessageTask>(),
        SendMessageTask::new(shared_ptr::new_move(__args), unique_ptr::new_move(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_i32(
    argc: Ptr<i32>,
    argv: Ptr<Ptr<Ptr<i8>>>,
) -> unique_ptr<FuzzerSupport, default_delete<FuzzerSupport>> {
    let p = rt::operator_new(size_of::<FuzzerSupport>()).cast::<FuzzerSupport>();
    p.construct(argc, argv);
    unique_ptr::with_ptr(p)
}
